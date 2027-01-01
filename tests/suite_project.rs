// =============================================================================
// EH3D-PROJECT-PASSPORT - tests/suite_project.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The passport of a real project file. The files of `tests/data` were written by the command line of PHOENIX-CAD 0.2.2 from its own example box:
//! `box-r1.eh3d` is the box saved in a project of the suite, and `box-r2.eh3d` is the same file after the program changed two variables and its units
//! and saved again.

use eh3d_project_passport::cli::{run, run_in};
use eh3d_project_passport::config::Config;
use eh3d_project_passport::passport::Passport;
use eh3d_project_passport::suite::from_project;
use eh3d_project_passport::texts::Lang;
use eh3d_project_passport::{Code, PassportError};
use std::path::{Path, PathBuf};

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join(name)
}

/// A folder of a project with the given revision as `box.eh3d`.
fn folder(revision: &str) -> tempfile::TempDir {
    let work = tempfile::tempdir().unwrap();
    put(work.path(), revision);
    work
}

fn put(work: &Path, revision: &str) {
    std::fs::copy(data(revision), work.join("box.eh3d")).unwrap();
}

fn codes(passport: &Passport, base: &Path) -> Vec<(Code, String)> {
    passport
        .verify(base, &Config::default())
        .unwrap()
        .into_iter()
        .map(|f| (f.code, f.subject))
        .collect()
}

fn call_in(lang: Lang, list: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_in(lang, &args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

fn call(list: &[&str]) -> (i32, String, String) {
    call_in(Lang::En, list)
}

#[test]
fn the_passport_of_a_real_project_records_its_program_and_verifies_until_the_project_changes() {
    let config = Config::default();
    let work = folder("box-r1.eh3d");
    let passport = from_project(work.path(), "box.eh3d", None, &config).unwrap();
    assert_eq!(passport.project, "box-r1");
    assert_eq!(passport.created.as_deref(), Some("2030-01-01T10:00:00Z"));
    assert_eq!(passport.tools.len(), 1);
    assert_eq!(passport.tools[0].name, "cad");
    assert_eq!(passport.tools[0].version, "0.2.2");
    assert_eq!(passport.checks[0].verdict, "pass");
    let suite = passport.suite_project.as_ref().unwrap();
    assert_eq!(suite.branches.len(), 1);
    assert_eq!(suite.branches[0].id, "cad");
    assert!(passport.check(&config).is_empty());
    assert!(codes(&passport, work.path()).is_empty());
    // the same content gives the same passport
    assert_eq!(
        from_project(work.path(), "box.eh3d", None, &config).unwrap(),
        passport
    );
    put(work.path(), "box-r2.eh3d");
    assert_eq!(
        codes(&passport, work.path()),
        vec![(Code::BranchChanged, "cad".to_string())]
    );
    let later = from_project(work.path(), "box.eh3d", None, &config).unwrap();
    assert_eq!(passport.compare(&later), vec!["branch changed: cad"]);
    assert_ne!(passport.hash(), later.hash());
}

#[test]
fn a_branch_too_many_or_too_few_and_another_project_are_told() {
    let config = Config::default();
    let work = folder("box-r1.eh3d");
    let mut passport = from_project(work.path(), "box.eh3d", None, &config).unwrap();
    let suite = passport.suite_project.as_mut().unwrap();
    suite.branches[0].id = "pcb".into();
    suite.id = "other".into();
    assert_eq!(
        codes(&passport, work.path()),
        vec![
            (Code::BranchMissing, "pcb".to_string()),
            (Code::BranchNotRecorded, "cad".to_string()),
            (Code::ProjectIdentity, "box.eh3d".to_string()),
        ]
    );
}

#[test]
fn a_project_that_is_missing_or_broken_is_a_finding_and_an_unsafe_path_is_never_read() {
    let config = Config::default();
    let work = folder("box-r1.eh3d");
    let passport = from_project(work.path(), "box.eh3d", None, &config).unwrap();
    let bytes = std::fs::read(data("box-r1.eh3d")).unwrap();
    std::fs::write(work.path().join("box.eh3d"), &bytes[..bytes.len() / 2]).unwrap();
    let found = passport.verify(work.path(), &config).unwrap();
    assert_eq!(found[0].code, Code::ProjectUnreadable, "{found:?}");
    assert!(found[0].message.contains("EH3D-PKG-"), "{found:?}");
    assert!(matches!(
        from_project(work.path(), "box.eh3d", None, &config),
        Err(PassportError::Project { .. })
    ));
    std::fs::remove_file(work.path().join("box.eh3d")).unwrap();
    assert_eq!(codes(&passport, work.path())[0].0, Code::MissingFile);
    assert!(matches!(
        from_project(work.path(), "../box.eh3d", None, &config),
        Err(PassportError::UnsafePath(_))
    ));
    let mut bad = passport;
    bad.suite_project.as_mut().unwrap().file = "../box.eh3d".into();
    assert_eq!(codes(&bad, work.path())[0].0, Code::UnsafePath);
    assert!(bad
        .check(&config)
        .iter()
        .any(|f| f.code == Code::UnsafePath));
}

#[test]
fn a_passport_of_a_project_is_written_read_and_verified_from_the_command_line() {
    let work = folder("box-r1.eh3d");
    let dir = work.path().to_str().unwrap();
    let (code, text, err) = call(&["from-project", dir, "box.eh3d", "--created", "today"]);
    assert_eq!(code, 0, "{err}");
    assert!(text.contains("\"suite_project\""), "{text}");
    assert!(text.contains("\"today\""), "{text}");
    let file = work.path().join("passport.json");
    std::fs::write(&file, &text).unwrap();
    let file = file.to_str().unwrap();
    assert_eq!(call(&["check", file]).0, 0);
    assert_eq!(call(&["verify", file, dir]).0, 0);
    put(work.path(), "box-r2.eh3d");
    let (code, out, _) = call(&["verify", file, dir]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("PHOENIX-PASS-008 [cad]"), "{out}");
    let (_, spanish, _) = call(&["--lang", "es", "verify", file, dir]);
    assert!(spanish.contains("la rama ya no es"), "{spanish}");
    assert_eq!(call(&["from-project", dir, "none.eh3d"]).0, 2);
    assert_eq!(call(&["check", file, "--created", "x"]).0, 2);
    // a run that fails leaves the passport that was written before
    let kept = std::fs::read_to_string(file).unwrap();
    assert_eq!(
        call(&["from-project", dir, "none.eh3d", "--out", file]).0,
        2
    );
    assert_eq!(std::fs::read_to_string(file).unwrap(), kept);
    assert_eq!(call(&["from-project", dir, "box.eh3d", "--out", file]).0, 0);
    assert_eq!(call(&["verify", file, dir]).0, 0);
}

#[test]
fn the_command_line_speaks_the_eight_languages() {
    let work = folder("box-r1.eh3d");
    let dir = work.path().to_str().unwrap();
    let mut missing = std::collections::BTreeSet::new();
    for lang in Lang::ALL {
        let (code, _, err) = call(&["--lang", lang.code(), "from-project", dir, "none.eh3d"]);
        assert_eq!(code, 2);
        assert_eq!(err.lines().count(), 1, "{err}");
        missing.insert(err);
        let (code, _, usage) = call_in(lang, &["nothing"]);
        assert_eq!(code, 2);
        assert!(usage.contains("from-project"), "{usage}");
    }
    assert_eq!(missing.len(), 8, "{missing:?}");
    assert_eq!(call(&["--lang", "xx", "hash", "x"]).0, 2);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run(&[], &mut out, &mut err), 2);
}

#[test]
fn a_change_of_name_program_or_version_is_told_though_the_content_is_the_same() {
    let config = Config::default();
    let work = folder("box-r1.eh3d");
    let mut passport = from_project(work.path(), "box.eh3d", None, &config).unwrap();
    passport.project = "another name".into();
    passport.suite_project.as_mut().unwrap().branches[0].app_version = "0.0.1".into();
    assert_eq!(
        codes(&passport, work.path()),
        vec![
            (Code::BranchChanged, "cad".to_string()),
            (Code::ProjectIdentity, "box.eh3d".to_string()),
        ]
    );
}

#[test]
fn a_project_over_the_limit_of_the_settings_is_not_read() {
    let work = folder("box-r1.eh3d");
    let tight = Config {
        max_hashed_bytes: 64,
        ..Config::default()
    };
    assert!(matches!(
        from_project(work.path(), "box.eh3d", None, &tight),
        Err(PassportError::Project { .. })
    ));
}
