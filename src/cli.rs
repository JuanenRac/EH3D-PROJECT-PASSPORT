// =============================================================================
// EH3D-PROJECT-PASSPORT - src/cli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command line. It is a thin layer: parsing the arguments and printing; the checks live in the other modules.
//!
//! Exit codes: 0 everything is as expected, 1 findings or differences, 2 the input or the arguments are unusable.

use crate::config::Config;
use crate::error::PassportError;
use crate::passport::{hash_files, Finding, Passport};
use crate::seal::Status;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

const USAGE: &str = "\
eh3d-project-passport [--config FILE] <command>

  check <passport.json>                    list what is wrong in the passport: bad hashes, unsafe paths, duplicates, tools without a version
  verify <passport.json> <folder>          compare the files of the folder with the passport (the folder is only read)
  hash <passport.json>                     print the SHA-256 of the canonical passport
  compare <a.json> <b.json>                print what differs between two passports
  seal <passport.json> <key-file>          print the optional seal of the passport (an HMAC-SHA256 of its hash made with the key of the file; the key is never printed)
  verify-seal <passport.json> <seal.json> <key-file>
                                           say whether the passport is the one that was sealed with that key (exit 1 when it is not)
  hashfiles <folder> <path>...            print the references (path and SHA-256) of files of the folder, for writing a passport

Exit codes: 0 nothing found or equal, 1 findings or different, 2 unusable input.
";

fn read_text(path: &Path, limit: u64) -> Result<String, PassportError> {
    let io = |source| PassportError::Io {
        path: path.to_path_buf(),
        source,
    };
    let meta = fs::metadata(path).map_err(io)?;
    // a device or a pipe says it has no bytes and then never stops, so only a regular file is read
    if !meta.is_file() {
        return Err(io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "it is not a regular file",
        )));
    }
    if meta.len() > limit {
        return Err(PassportError::TooLarge { what: "input file" });
    }
    // the limit holds also for a file that grows while it is read
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|file| file.take(limit.saturating_add(1)).read_to_end(&mut bytes))
        .map_err(io)?;
    if bytes.len() as u64 > limit {
        return Err(PassportError::TooLarge { what: "input file" });
    }
    String::from_utf8(bytes).map_err(|_| {
        io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        ))
    })
}

fn print_findings(findings: &[Finding], out: &mut dyn Write) {
    for f in findings {
        let line = format!("{} [{}]: {}", f.code.as_str(), f.subject, f.message);
        let _ = writeln!(out, "{}", one_line(&line));
    }
    let _ = writeln!(out, "# {} findings", findings.len());
}

/// A text from an input file, fit to print on one line: control characters and the Unicode line and paragraph separators become spaces.
/// Only what is printed goes through here; what is compared or hashed does not.
fn one_line(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
                ' '
            } else {
                c
            }
        })
        .collect()
}

/// Run the command line with the given arguments (without the program name). Returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut checked = CheckedOut {
        inner: out,
        error: None,
    };
    let code = run_unchecked(args, &mut checked, err);
    match checked.finish() {
        Ok(()) => code,
        Err(error) => {
            let _ = writeln!(err, "error: the result could not be written: {error}");
            2
        }
    }
}

/// The output of the command line. It keeps the first error of a write and the flush at the end is checked, so a result cut short (a full disk, a
/// closed pipe) ends with the exit code 2 and is never taken for a whole one.
struct CheckedOut<'a> {
    inner: &'a mut dyn Write,
    error: Option<std::io::Error>,
}

impl CheckedOut<'_> {
    /// The first error of a write, or the error of the last flush.
    fn finish(mut self) -> std::io::Result<()> {
        match self.error.take() {
            Some(error) => Err(error),
            None => self.inner.flush(),
        }
    }

    fn keep<T>(&mut self, result: std::io::Result<T>) -> std::io::Result<T> {
        result.map_err(|error| {
            let kind = error.kind();
            self.error.get_or_insert(error);
            std::io::Error::from(kind)
        })
    }
}

impl Write for CheckedOut<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.error.is_some() {
            return Err(std::io::Error::other("an earlier write failed"));
        }
        let result = self.inner.write(buf);
        self.keep(result)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        let result = self.inner.flush();
        self.keep(result)
    }
}

/// The command line itself; what it prints goes through [`CheckedOut`].
fn run_unchecked(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    match dispatch(args, out) {
        Ok(code) => code,
        Err(None) => {
            let _ = err.write_all(USAGE.as_bytes());
            2
        }
        Err(Some(error)) => {
            let _ = writeln!(err, "error: {}", one_line(&error.to_string()));
            2
        }
    }
}

/// The key of a key file: read within the bounds of the settings, and never printed.
fn read_key(path: &str, config: &Config) -> Result<Vec<u8>, Option<PassportError>> {
    let bound = (config.max_key_bytes as u64).saturating_add(2);
    let text = read_text(Path::new(path), bound).map_err(Some)?;
    crate::seal::key_from_text(text.as_bytes(), config).map_err(Some)
}

fn dispatch(args: &[String], out: &mut dyn Write) -> Result<i32, Option<PassportError>> {
    let mut args = args.to_vec();
    let mut config = Config::default();
    if args.first().map(String::as_str) == Some("--config") {
        if args.len() < 3 {
            return Err(None);
        }
        config = Config::parse(&read_text(Path::new(&args[1]), 1024 * 1024).map_err(Some)?)
            .map_err(Some)?;
        args.drain(..2);
    }
    let load = |path: &String| -> Result<Passport, Option<PassportError>> {
        let text = read_text(Path::new(path), config.max_file_bytes).map_err(Some)?;
        Passport::from_json(&text, &config).map_err(Some)
    };
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["check", _] => {
            let findings = load(&args[1])?.check(&config);
            print_findings(&findings, out);
            Ok(if findings.is_empty() { 0 } else { 1 })
        }
        ["verify", _, folder] => {
            let findings = load(&args[1])?
                .verify(Path::new(folder), &config)
                .map_err(Some)?;
            print_findings(&findings, out);
            Ok(if findings.is_empty() { 0 } else { 1 })
        }
        ["hash", _] => {
            let _ = writeln!(out, "{}", load(&args[1])?.hash());
            Ok(0)
        }
        ["compare", _, _] => {
            let lines = load(&args[1])?.compare(&load(&args[2])?);
            for line in &lines {
                let _ = writeln!(out, "{}", one_line(line));
            }
            Ok(if lines.is_empty() { 0 } else { 1 })
        }
        ["seal", _, key_file] => {
            let passport = load(&args[1])?;
            let key = read_key(key_file, &config)?;
            let sealed = crate::seal::seal(&passport, &key);
            let _ = writeln!(out, "{}", sealed.to_json().map_err(Some)?);
            Ok(0)
        }
        ["verify-seal", _, seal_file, key_file] => {
            let passport = load(&args[1])?;
            let text = read_text(Path::new(seal_file), config.max_file_bytes).map_err(Some)?;
            let sealed = crate::seal::Seal::from_json(&text, &config).map_err(Some)?;
            let key = read_key(key_file, &config)?;
            match sealed.verify(&passport, &key) {
                Status::Valid => {
                    let _ = writeln!(out, "valid: the passport is the one that was sealed");
                    Ok(0)
                }
                Status::Modified => {
                    let _ = writeln!(
                        out,
                        "not valid: the seal covers another passport (it was changed after it was sealed)"
                    );
                    Ok(1)
                }
                Status::WrongKeyOrForged => {
                    let _ = writeln!(
                        out,
                        "not valid: the keyed hash does not match (another key, or a forged seal)"
                    );
                    Ok(1)
                }
            }
        }
        ["hashfiles", folder, paths @ ..] if !paths.is_empty() => {
            let paths: Vec<String> = paths.iter().map(|p| p.to_string()).collect();
            let refs = hash_files(Path::new(folder), &paths, &config).map_err(Some)?;
            let text = serde_json::to_string_pretty(&refs)
                .map_err(|e| Some(PassportError::BadJson(e.to_string())))?;
            let _ = writeln!(out, "{text}");
            Ok(0)
        }
        _ => Err(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn passport_for(hash: &str) -> String {
        format!(
            r#"{{"project":"board","tools":[{{"name":"phoenix","version":"0.1.0"}}],
            "inputs":[{{"path":"a.txt","sha256":"{hash}"}}],"outputs":[],"checks":[],
            "limitations":["never built"],"pending":[]}}"#
        )
    }

    #[test]
    fn hashfiles_then_check_verify_hash_and_compare() {
        let work = tempfile::tempdir().unwrap();
        fs::write(work.path().join("a.txt"), b"1234").unwrap();
        let folder = work.path().to_str().unwrap();
        let (code, text, _) = call(&["hashfiles", folder, "a.txt"]);
        assert_eq!(code, 0);
        assert!(text.contains("03ac674216f3e15c761ee1a5e255f067953623c8b388b4459e13f978d7c846f4"));
        let good = work.path().join("good.json");
        let other = work.path().join("other.json");
        fs::write(
            &good,
            passport_for("03ac674216f3e15c761ee1a5e255f067953623c8b388b4459e13f978d7c846f4"),
        )
        .unwrap();
        fs::write(&other, passport_for(&"0".repeat(64))).unwrap();
        let (good, other) = (good.to_str().unwrap(), other.to_str().unwrap());
        assert_eq!(call(&["check", good]).0, 0);
        assert_eq!(call(&["verify", good, folder]).0, 0);
        let (code, text, _) = call(&["verify", other, folder]);
        assert_eq!(code, 1);
        assert!(text.contains("PHOENIX-PASS-005"), "{text}");
        let (code, hash, _) = call(&["hash", good]);
        assert_eq!((code, hash.trim().len()), (0, 64));
        assert_eq!(call(&["compare", good, good]).0, 0);
        let (code, text, _) = call(&["compare", good, other]);
        assert_eq!(code, 1);
        assert!(text.contains("input changed: a.txt"), "{text}");
    }

    #[test]
    fn a_directory_and_a_file_that_is_not_text_exit_2_with_one_line() {
        let work = tempfile::tempdir().unwrap();
        let binary = work.path().join("binary.json");
        fs::write(&binary, [0xff_u8, 0xfe, 0x00, 0x7b]).unwrap();
        let dir = work.path().to_str().unwrap();
        for list in [
            vec!["check", dir],
            vec!["check", binary.to_str().unwrap()],
            vec!["hash", binary.to_str().unwrap()],
            vec!["compare", dir, dir],
        ] {
            let (code, out, err) = call(&list);
            assert_eq!(code, 2, "{out}");
            assert!(err.starts_with("error: "), "{err}");
            assert_eq!(err.lines().count(), 1, "{err}");
        }
        assert_eq!(call(&["--config", dir, "check", dir]).0, 2);
    }

    #[test]
    fn a_passport_and_a_settings_file_saved_with_a_byte_order_mark_are_read() {
        let work = tempfile::tempdir().unwrap();
        fs::write(work.path().join("a.txt"), b"1234").unwrap();
        let folder = work.path().to_str().unwrap();
        let hash = "03ac674216f3e15c761ee1a5e255f067953623c8b388b4459e13f978d7c846f4";
        let good = work.path().join("good.json");
        let cfg = work.path().join("c.cfg");
        fs::write(&good, format!("\u{feff}{}", passport_for(hash))).unwrap();
        fs::write(&cfg, "\u{feff}require_tool_versions = on\n").unwrap();
        let (good, cfg) = (good.to_str().unwrap(), cfg.to_str().unwrap());
        assert_eq!(call(&["check", good]).0, 0);
        assert_eq!(call(&["--config", cfg, "verify", good, folder]).0, 0);
    }

    #[test]
    fn a_path_that_windows_would_read_as_a_device_is_refused_by_hashfiles_and_by_verify() {
        let work = tempfile::tempdir().unwrap();
        let folder = work.path().to_str().unwrap();
        let (code, out, err) = call(&["hashfiles", folder, "NUL"]);
        assert_eq!(code, 2, "{out}");
        assert!(err.starts_with("error: "), "{err}");
        let bad = work.path().join("bad.json");
        fs::write(
            &bad,
            passport_for(&"a".repeat(64)).replace("a.txt", "com1.txt"),
        )
        .unwrap();
        let (code, out, _) = call(&["verify", bad.to_str().unwrap(), folder]);
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("PHOENIX-PASS-002"), "{out}");
        assert!(!out.contains("PHOENIX-PASS-006"), "{out}");
    }

    #[test]
    fn bad_input_and_bad_arguments_exit_2() {
        let work = tempfile::tempdir().unwrap();
        let broken = work.path().join("broken.json");
        fs::write(&broken, "{").unwrap();
        let (code, _, err) = call(&["check", broken.to_str().unwrap()]);
        assert_eq!(code, 2);
        assert!(err.contains("cannot be read"));
        assert_eq!(call(&[]).0, 2);
        assert_eq!(call(&["verify", "x.json"]).0, 2);
        assert_eq!(call(&["hashfiles", "."]).0, 2);
        assert_eq!(call(&["hashfiles", ".", "../x"]).0, 2);
        assert_eq!(call(&["check", "no-such-file.json"]).0, 2);
        assert_eq!(call(&["--config", "x"]).0, 2);
    }

    #[test]
    fn a_settings_file_changes_the_rule_about_tool_versions() {
        let work = tempfile::tempdir().unwrap();
        let p = work.path().join("p.json");
        let cfg = work.path().join("c.cfg");
        fs::write(
            &p,
            r#"{"project":"b","tools":[{"name":"phoenix","version":""}],"inputs":[],"outputs":[],"checks":[],"limitations":[],"pending":[]}"#,
        )
        .unwrap();
        fs::write(&cfg, "require_tool_versions = off\n").unwrap();
        assert_eq!(call(&["check", p.to_str().unwrap()]).0, 1);
        assert_eq!(
            call(&[
                "--config",
                cfg.to_str().unwrap(),
                "check",
                p.to_str().unwrap()
            ])
            .0,
            0
        );
    }

    #[test]
    fn a_command_that_does_not_exist_prints_the_usage_and_writes_nothing_else() {
        for list in [
            &["sign", "a.json"][..],
            &["check", "a.json", "b.json"][..],
            &["compare", "a.json"][..],
        ] {
            let (code, out, err) = call(list);
            assert_eq!(code, 2, "{list:?}");
            assert!(out.is_empty(), "{list:?}: {out}");
            assert!(err.contains("eh3d-project-passport"), "{list:?}: {err}");
        }
    }

    #[test]
    fn hashfiles_prints_references_that_read_back_in_the_order_of_the_paths() {
        let work = tempfile::tempdir().unwrap();
        fs::write(work.path().join("b.txt"), b"b").unwrap();
        fs::write(work.path().join("a.txt"), b"a").unwrap();
        let (code, text, _) = call(&["hashfiles", work.path().to_str().unwrap(), "b.txt", "a.txt"]);
        assert_eq!(code, 0);
        let refs: Vec<crate::FileRef> = serde_json::from_str(&text).unwrap();
        let paths: Vec<&str> = refs.iter().map(|r| r.path.as_str()).collect();
        assert_eq!(paths, ["a.txt", "b.txt"]);
        assert!(refs.iter().all(|r| crate::passport::is_sha256(&r.sha256)));
    }

    #[test]
    fn names_read_from_the_input_cannot_start_a_line_of_their_own() {
        let work = tempfile::tempdir().unwrap();
        let file = |name: &str, text: &str| {
            let path = work.path().join(name);
            std::fs::write(&path, text).unwrap();
            path.to_string_lossy().into_owned()
        };
        let call = |list: &[&str]| {
            let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let code = run(&args, &mut out, &mut err);
            let out = String::from_utf8(out).unwrap();
            let err = String::from_utf8(err).unwrap();
            for c in out.chars().chain(err.chars()) {
                assert!(
                    c == '\n' || !(c.is_control() || c == '\u{2028}' || c == '\u{2029}'),
                    "{c:?} in {out}{err}"
                );
            }
            (code, out, err)
        };
        let named = file(
            "named.json",
            r#"{"project":"b","tools":[{"name":"t\nforged\u2028","version":""}],"inputs":[],"outputs":[],"checks":[],"limitations":[],"pending":[]}"#,
        );
        let none = file(
            "none.json",
            r#"{"project":"b","tools":[],"inputs":[],"outputs":[],"checks":[],"limitations":[],"pending":[]}"#,
        );
        let (code, out, _) = call(&["check", &named]);
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("forged"), "{out}");
        for line in out.lines() {
            assert!(
                line.starts_with("PHOENIX-") || line.starts_with("# "),
                "{out}"
            );
        }
        let (code, out, _) = call(&["compare", &named, &none]);
        assert_eq!(code, 1, "{out}");
        assert_eq!(out.lines().count(), 1, "{out}");
        let unknown = file("unknown.json", r#"{"x\nforged\u2028":1}"#);
        let (code, _, err) = call(&["check", &unknown]);
        assert_eq!(code, 2, "{err}");
        assert_eq!(err.lines().count(), 1, "{err}");
        assert!(err.contains("forged"), "{err}");
    }
}

#[cfg(test)]
mod output_and_input_tests {
    use super::*;

    /// A writer whose writes fail, as a full disk or a closed pipe.
    struct Broken;

    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "closed",
            ))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// A writer that takes every byte and fails only when it is flushed.
    struct FailsOnFlush(Vec<u8>);

    impl Write for FailsOnFlush {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::other("no room"))
        }
    }

    #[test]
    fn a_write_that_fails_is_kept_and_the_later_ones_fail_too() {
        let mut sink = Broken;
        let mut out = CheckedOut {
            inner: &mut sink,
            error: None,
        };
        assert!(writeln!(out, "first").is_err());
        assert!(writeln!(out, "second").is_err());
        let error = out.finish().unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn the_flush_at_the_end_is_checked() {
        let mut sink = FailsOnFlush(Vec::new());
        let mut out = CheckedOut {
            inner: &mut sink,
            error: None,
        };
        writeln!(out, "all of it").unwrap();
        assert!(out.finish().is_err());
        let mut fine = Vec::new();
        let mut out = CheckedOut {
            inner: &mut fine,
            error: None,
        };
        writeln!(out, "all of it").unwrap();
        out.finish().unwrap();
        assert_eq!(fine, b"all of it\n");
    }

    #[test]
    fn a_result_that_cannot_be_written_ends_with_the_exit_code_2() {
        // whatever the command prints, nothing of it can be written: the exit is never 0 or 1 with a result cut short
        let mut err = Vec::new();
        let code = run(
            &["--help".to_string()],
            &mut FailsOnFlush(Vec::new()),
            &mut err,
        );
        assert_eq!(code, 2);
    }

    #[test]
    fn only_a_regular_file_is_read_and_never_more_than_the_limit() {
        let dir = std::env::temp_dir().join(format!("cli-read-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // a folder is not a regular file
        assert!(read_text(&dir, 1024).is_err());
        let file = dir.join("input.json");
        std::fs::write(&file, "x".repeat(100)).unwrap();
        assert!(read_text(&file, 99).is_err());
        assert_eq!(read_text(&file, 100).unwrap().len(), 100);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
