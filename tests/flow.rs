// =============================================================================
// EH3D-PROJECT-PASSPORT - tests/flow.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The last step of the example of `docs/SUITE_FLOW.md`: the passport of the second revision of the box records the history of EH3D-DESIGN-HISTORY, the
//! report of EH3D-DESIGN-VERIFIER and the gate of EH3D-VALIDATION-LAB, and says afterwards when any of them changed.

use eh3d_project_passport::cli::run;
use std::path::{Path, PathBuf};

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("data")
        .join(name)
}

/// The folder of the project as the four programs before left it.
fn folder() -> tempfile::TempDir {
    let work = tempfile::tempdir().unwrap();
    std::fs::copy(data("box-r2.eh3d"), work.path().join("box.eh3d")).unwrap();
    for name in ["history.json", "report-r2.json", "gate.json"] {
        std::fs::copy(data("flow").join(name), work.path().join(name)).unwrap();
    }
    work
}

fn call(list: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

fn make(dir: &str) -> (i32, String, String) {
    call(&[
        "from-project",
        dir,
        "box.eh3d",
        "--history",
        "history.json",
        "--check",
        "design-verifier=report-r2.json",
        "--check",
        "validation-lab=gate.json",
    ])
}

fn write(work: &Path, name: &str, text: &str) {
    std::fs::write(work.join(name), text).unwrap();
}

#[test]
fn the_passport_records_what_the_other_programs_wrote_and_tells_what_changed_later() {
    let work = folder();
    let dir = work.path().to_str().unwrap();
    let (code, passport, err) = make(dir);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        passport,
        std::fs::read_to_string(data("flow").join("passport.json")).unwrap()
    );
    write(work.path(), "passport.json", &passport);
    let file = work.path().join("passport.json");
    let file = file.to_str().unwrap();
    assert_eq!(call(&["check", file]).0, 0);
    let (code, out, _) = call(&["verify", file, dir]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("see verify-seal"), "{out}");
    write(work.path(), "gate.json", "{\"passed\": false}");
    let (code, out, _) = call(&["verify", file, dir]);
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("PHOENIX-PASS-005 [gate.json]"), "{out}");
}

#[test]
fn a_report_of_an_earlier_revision_is_pending_and_an_edited_history_is_refused() {
    let work = folder();
    let dir = work.path().to_str().unwrap();
    let history = std::fs::read_to_string(work.path().join("history.json")).unwrap();
    let report = std::fs::read_to_string(work.path().join("report-r2.json")).unwrap();
    let start = report.find("\"revision\": \"").unwrap() + "\"revision\": \"".len();
    let head = &report[start..start + 64];
    write(
        work.path(),
        "report-r2.json",
        &report.replace(head, &"0".repeat(64)),
    );
    let (code, passport, err) = make(dir);
    assert_eq!(code, 0, "{err}");
    assert!(
        passport.contains("on a revision that is not in the history"),
        "{passport}"
    );
    write(
        work.path(),
        "history.json",
        &history.replace("added branch cad", "added branch pcb"),
    );
    let (code, out, err) = make(dir);
    assert_eq!((code, out.as_str()), (2, ""));
    assert!(err.contains("history.json cannot be recorded"), "{err}");
    write(work.path(), "history.json", &history);
    write(work.path(), "gate.json", "{}");
    assert_eq!(make(dir).0, 2);
    assert_eq!(
        call(&["from-project", dir, "box.eh3d", "--check", "x"]).0,
        2
    );
    assert_eq!(
        call(&["from-project", dir, "box.eh3d", "--check", "a=../x.json"]).0,
        2
    );
    assert_eq!(call(&["check", "x.json", "--history", "history.json"]).0, 2);
}
