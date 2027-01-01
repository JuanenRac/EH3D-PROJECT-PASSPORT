// =============================================================================
// EH3D-PROJECT-PASSPORT - tests/seal_cli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The optional seal through the command line: a sealed passport verifies, a modified one and a wrong key do not, and nothing ever prints the key.

use eh3d_project_passport::cli::run;
use std::fs;
use std::path::Path;

const PASSPORT: &str = r#"{"project":"board","tools":[{"name":"phoenix","version":"0.1.0"}],
    "inputs":[],"outputs":[],"checks":[],"limitations":["never built"],"pending":[]}"#;
const KEY: &str = "a key that is long enough\n";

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

fn put(dir: &Path, name: &str, text: &str) -> String {
    let path = dir.join(name);
    fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_string()
}

#[test]
fn a_sealed_passport_verifies_and_a_modified_one_does_not() {
    let work = tempfile::tempdir().unwrap();
    let passport = put(work.path(), "p.json", PASSPORT);
    let key = put(work.path(), "key.txt", KEY);
    let (code, sealed, _) = call(&["seal", &passport, &key]);
    assert_eq!(code, 0, "{sealed}");
    let seal = put(work.path(), "p.seal.json", &sealed);
    let (code, text, _) = call(&["verify-seal", &passport, &seal, &key]);
    assert_eq!(code, 0, "{text}");
    assert!(text.starts_with("valid"), "{text}");
    let changed = put(
        work.path(),
        "q.json",
        &PASSPORT.replace("board", "another board"),
    );
    let (code, text, _) = call(&["verify-seal", &changed, &seal, &key]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("changed after it was sealed"), "{text}");
}

#[test]
fn another_key_does_not_verify() {
    let work = tempfile::tempdir().unwrap();
    let passport = put(work.path(), "p.json", PASSPORT);
    let key = put(work.path(), "key.txt", KEY);
    let other = put(work.path(), "other.txt", "another key that is long enough");
    let (_, sealed, _) = call(&["seal", &passport, &key]);
    let seal = put(work.path(), "p.seal.json", &sealed);
    let (code, text, _) = call(&["verify-seal", &passport, &seal, &other]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("another key, or a forged seal"), "{text}");
}

#[test]
fn the_key_is_never_printed_not_even_when_the_input_is_wrong() {
    let work = tempfile::tempdir().unwrap();
    let passport = put(work.path(), "p.json", PASSPORT);
    let short = put(work.path(), "short.txt", "topsecret");
    let key = put(work.path(), "key.txt", KEY);
    let (code, out, err) = call(&["seal", &passport, &short]);
    assert_eq!(code, 2);
    assert!(
        !out.contains("topsecret") && !err.contains("topsecret"),
        "{out}{err}"
    );
    let (_, sealed, _) = call(&["seal", &passport, &key]);
    assert!(!sealed.contains("a key that is long enough"), "{sealed}");
    let broken = put(work.path(), "bad.seal.json", "{");
    let (code, out, err) = call(&["verify-seal", &passport, &broken, &key]);
    assert_eq!(code, 2);
    assert!(!out.contains("long enough") && !err.contains("long enough"));
}

#[test]
fn unusable_input_ends_with_exit_2() {
    let work = tempfile::tempdir().unwrap();
    let passport = put(work.path(), "p.json", PASSPORT);
    let key = put(work.path(), "key.txt", KEY);
    let broken = put(work.path(), "broken.json", "{");
    assert_eq!(call(&["seal", &broken, &key]).0, 2);
    assert_eq!(call(&["seal", &passport, "no-such-key"]).0, 2);
    assert_eq!(call(&["seal", &passport]).0, 2);
    assert_eq!(call(&["verify-seal", &passport, &key]).0, 2);
    assert_eq!(call(&["verify-seal", &passport, "no-such-seal", &key]).0, 2);
}

#[test]
fn the_length_bounds_of_the_key_come_from_the_settings() {
    let work = tempfile::tempdir().unwrap();
    let passport = put(work.path(), "p.json", PASSPORT);
    let short = put(work.path(), "short.txt", "twelve bytes");
    assert_eq!(call(&["seal", &passport, &short]).0, 2);
    let config = put(work.path(), "c.cfg", "min_key_bytes = 8\n");
    assert_eq!(call(&["--config", &config, "seal", &passport, &short]).0, 0);
    let tight = put(work.path(), "t.cfg", "max_key_bytes = 20\n");
    let long = put(work.path(), "long.txt", &"x".repeat(21));
    assert_eq!(call(&["--config", &tight, "seal", &passport, &long]).0, 2);
    let inverted = put(work.path(), "i.cfg", "min_key_bytes = 2000\n");
    assert_eq!(
        call(&["--config", &inverted, "seal", &passport, &long]).0,
        2
    );
}

#[test]
fn a_key_of_any_bytes_is_taken() {
    let work = tempfile::tempdir().unwrap();
    let passport = put(work.path(), "p.json", PASSPORT);
    let key = work.path().join("key.bin");
    fs::write(&key, [0x9f_u8; 32]).unwrap();
    assert_eq!(call(&["seal", &passport, key.to_str().unwrap()]).0, 0);
}
