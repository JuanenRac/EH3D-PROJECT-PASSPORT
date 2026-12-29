// =============================================================================
// EH3D-PROJECT-PASSPORT - tests/parts.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The profiles a passport cites and the components a project states. Everything here is synthetic: the citations are written by this file and the branch of
//! firmware is added to a copy of the example box.

use eh3d_project::appbranch::{open_or_create, Identity};
use eh3d_project::{BranchUpdate, SaveOptions, Writer};
use eh3d_project_passport::cli::run_in;
use eh3d_project_passport::config::Config;
use eh3d_project_passport::passport::Passport;
use eh3d_project_passport::suite::from_project;
use eh3d_project_passport::texts::Lang;
use std::path::{Path, PathBuf};

fn folder() -> tempfile::TempDir {
    let work = tempfile::tempdir().unwrap();
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/box-r1.eh3d");
    std::fs::copy(data, work.path().join("box.eh3d")).unwrap();
    work
}

fn add_firmware(work: &Path, firmware: &str, inventory: &str) {
    let project = open_or_create(&work.join("box.eh3d"), &Identity::default()).unwrap();
    project
        .save_branch(
            &Writer::for_app("firmware"),
            BranchUpdate::new("firmware", "1.0", "0.1.0")
                .with_entry("firmware.json", firmware.as_bytes())
                .with_entry("inventory.cdx.json", inventory.as_bytes()),
            &SaveOptions::default(),
        )
        .unwrap();
}

const FIRMWARE: &str =
    r#"{"targets":[{"component":{"chip":"SIM-CHIP-1","part_number":"SIM-PN-1"}}]}"#;
const INVENTORY: &str = r#"{"components":[{"name":"sim-lib","version":"1.2.0","purl":"pkg:generic/sim-lib@1.2.0"},{"name":"sim-lib","version":"1.2.0","purl":"pkg:generic/sim-lib@1.2.0"}]}"#;

fn citation(work: &Path, name: &str, profile: &str, hash: char) {
    let hash = hash.to_string().repeat(64);
    std::fs::write(
        work.join(name),
        format!(r#"{{"profile":"{profile}","kind":"machine","version":2,"sha256":"{hash}"}}"#),
    )
    .unwrap();
}

fn call(list: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_in(Lang::En, &args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn the_components_a_project_states_are_listed_once_and_in_order() {
    let config = Config::default();
    let work = folder();
    add_firmware(work.path(), FIRMWARE, INVENTORY);
    let passport = from_project(work.path(), "box.eh3d", None, &config).unwrap();
    let listed: Vec<(&str, &str, &str, &str)> = passport
        .components
        .iter()
        .map(|c| {
            (
                c.branch.as_str(),
                c.name.as_str(),
                c.version.as_str(),
                c.id.as_str(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        vec![
            ("firmware", "SIM-CHIP-1", "", "SIM-PN-1"),
            ("firmware", "sim-lib", "1.2.0", "pkg:generic/sim-lib@1.2.0"),
        ]
    );
    assert!(passport.check(&config).is_empty());
    let text = passport.to_json().unwrap();
    assert_eq!(Passport::from_json(&text, &config).unwrap(), passport);
}

#[test]
fn a_list_of_components_that_cannot_be_read_is_told_and_nothing_is_guessed() {
    let work = folder();
    add_firmware(work.path(), "not json", r#"{"components":[]}"#);
    let passport = from_project(work.path(), "box.eh3d", None, &Config::default()).unwrap();
    assert!(passport.components.is_empty(), "{:?}", passport.components);
    assert!(
        passport
            .limitations
            .iter()
            .any(|l| l == "the components of the branch firmware could not be read"),
        "{:?}",
        passport.limitations
    );
}

#[test]
fn a_project_with_no_list_and_no_citation_writes_neither_section() {
    let work = folder();
    let dir = work.path().to_str().unwrap();
    let (code, text, err) = call(&["from-project", dir, "box.eh3d"]);
    assert_eq!(code, 0, "{err}");
    assert!(!text.contains("\"profiles\""), "{text}");
    assert!(!text.contains("\"components\""), "{text}");
}

#[test]
fn several_citations_are_recorded_from_the_command_line_and_compared() {
    let work = folder();
    let dir = work.path().to_str().unwrap();
    citation(work.path(), "a.json", "sim-mill", 'a');
    citation(work.path(), "b.json", "sim-printer", 'b');
    let (code, first, err) = call(&[
        "from-project",
        dir,
        "box.eh3d",
        "--profile",
        "a.json",
        "--profile",
        "b.json",
        "--profile",
        "a.json",
    ]);
    assert_eq!(code, 0, "{err}");
    let config = Config::default();
    let one = Passport::from_json(&first, &config).unwrap();
    assert_eq!(one.profiles.len(), 2);
    assert!(one.check(&config).is_empty());

    citation(work.path(), "a.json", "sim-mill", 'c');
    let (code, second, err) = call(&["from-project", dir, "box.eh3d", "--profile", "a.json"]);
    assert_eq!(code, 0, "{err}");
    let two = Passport::from_json(&second, &config).unwrap();
    let lines = one.compare(&two);
    assert!(
        lines.iter().any(|l| l.contains("sim-mill (machine)")),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|l| l.contains("sim-printer (machine)")),
        "{lines:?}"
    );
}

#[test]
fn a_citation_that_cannot_be_trusted_refuses_the_whole_passport() {
    let work = folder();
    let dir = work.path().to_str().unwrap();
    for bad in [
        r#"["sim-mill","machine",1,"00"]"#,
        r#"{"profile":"sim-mill","kind":"machine","sha256":"00"}"#,
        r#"{"profile":"sim-mill","kind":"other","sha256":"00"}"#,
    ] {
        std::fs::write(work.path().join("bad.json"), bad).unwrap();
        let (code, out, _) = call(&["from-project", dir, "box.eh3d", "--profile", "bad.json"]);
        assert_eq!(code, 2, "{bad}");
        assert!(out.is_empty(), "{out}");
    }
    assert_eq!(call(&["from-project", dir, "box.eh3d", "--profile"]).0, 2);
}
