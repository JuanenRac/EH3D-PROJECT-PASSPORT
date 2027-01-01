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
use crate::evidence::{self, Evidence};
use crate::passport::{hash_files, Finding, Passport};
use crate::seal::Status;
use crate::texts::{self, fill, Lang};
use eh3d_cli_kit::args::{refuse_unknown, take_value, Usage};
use eh3d_cli_kit::out::CheckedOut;
use eh3d_cli_kit::text::one_line;
use std::io::Write;
use std::path::Path;

fn print_findings(lang: Lang, findings: &[Finding], out: &mut dyn Write) {
    for f in findings {
        let line = format!(
            "{} [{}]: {}",
            f.code.as_str(),
            f.subject,
            f.message_in(lang)
        );
        let _ = writeln!(out, "{}", one_line(&line));
    }
    let count = findings.len().to_string();
    let _ = writeln!(out, "{}", fill(lang.pick(&texts::SUMMARY), &[&count]));
}

/// The recorded checks that do not say `pass`, told one to a line; whether there is one.
fn say_not_passed(lang: Lang, passport: &Passport, out: &mut dyn Write) -> bool {
    let mut found = false;
    for check in passport.checks.iter().filter(|c| c.verdict != "pass") {
        found = true;
        let line = fill(
            lang.pick(&texts::F_NOT_PASS),
            &[&check.name, &check.verdict],
        );
        let _ = writeln!(out, "{}", one_line(&line));
    }
    found
}

/// Writes the whole text beside the file and then puts it in its place, so that a failure leaves the file that was there.
fn write_whole(path: &Path, text: &str) -> Result<(), PassportError> {
    let mut beside = path.as_os_str().to_owned();
    beside.push(format!(".tmp-{}", std::process::id()));
    let beside = std::path::PathBuf::from(beside);
    std::fs::write(&beside, format!("{text}\n"))
        .and_then(|()| std::fs::rename(&beside, path))
        .map_err(|source| {
            let _ = std::fs::remove_file(&beside);
            PassportError::Io {
                path: path.to_path_buf(),
                source,
            }
        })
}

/// Reads an input file by the rule of the suite (`eh3d-cli-kit`): only a regular file, never more than the limit, UTF-8.
fn read_text(path: &Path, limit: u64) -> Result<String, PassportError> {
    eh3d_cli_kit::text::read_text(path, limit).map_err(|error| {
        let io = |kind, message: &str| PassportError::Io {
            path: path.to_path_buf(),
            source: std::io::Error::new(kind, message.to_string()),
        };
        match error.code {
            eh3d_safepath::SafeCode::TooLarge => PassportError::TooLarge { what: "input file" },
            eh3d_safepath::SafeCode::NotRegularFile => {
                io(std::io::ErrorKind::InvalidInput, "it is not a regular file")
            }
            eh3d_safepath::SafeCode::NotUtf8 => io(
                std::io::ErrorKind::InvalidData,
                "stream did not contain valid UTF-8",
            ),
            _ => PassportError::Io {
                path: path.to_path_buf(),
                source: std::io::Error::other(error.detail),
            },
        }
    })
}

/// Run the command line with the given arguments (without the program name), in English unless `--lang` says another language. Returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    run_in(Lang::En, args, out, err)
}

/// [`run`] in the language `lang` unless `--lang` says another one.
pub fn run_in(lang: Lang, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut args = args.to_vec();
    let lang = match take_value(&mut args, "--lang") {
        Ok(None) => lang,
        Ok(Some(code)) => match Lang::from_code(&code) {
            Some(lang) => lang,
            None => return usage(lang, err),
        },
        Err(wrong) => {
            say_error(lang, &wrong.message(lang), err);
            return 2;
        }
    };
    let mut checked = CheckedOut::new(out);
    let code = run_unchecked(lang, args, &mut checked, err);
    match checked.finish() {
        Ok(()) => code,
        Err(error) => {
            let message = fill(lang.pick(&texts::NOT_WRITTEN), &[&error.to_string()]);
            say_error(lang, &message, err);
            2
        }
    }
}

fn say_error(lang: Lang, message: &str, err: &mut dyn Write) {
    let line = fill(lang.pick(&texts::ERROR), &[message]);
    let _ = writeln!(err, "{}", one_line(&line));
}

fn usage(lang: Lang, err: &mut dyn Write) -> i32 {
    let _ = err.write_all(lang.pick(&texts::USAGE).as_bytes());
    2
}

/// The command line itself; what it prints goes through [`CheckedOut`].
fn run_unchecked(lang: Lang, args: Vec<String>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        let _ = out.write_all(lang.pick(&texts::USAGE).as_bytes());
        return 0;
    }
    match dispatch(lang, args, out) {
        Ok(code) => code,
        Err(Stop::Usage) => usage(lang, err),
        Err(Stop::Wrong(wrong)) => {
            say_error(lang, &wrong.message(lang), err);
            2
        }
        Err(Stop::Failed(error)) => {
            say_error(lang, &error.message(lang), err);
            2
        }
    }
}

/// Why a command stops without a result.
enum Stop {
    Usage,
    Wrong(Usage),
    Failed(PassportError),
}

impl From<PassportError> for Stop {
    fn from(error: PassportError) -> Stop {
        Stop::Failed(error)
    }
}

impl From<Usage> for Stop {
    fn from(wrong: Usage) -> Stop {
        Stop::Wrong(wrong)
    }
}

/// The key of a key file: read within the bounds of the settings, and never printed.
fn read_key(path: &str, config: &Config) -> Result<Vec<u8>, PassportError> {
    let bound = (config.max_key_bytes as u64).saturating_add(2);
    let bytes = read_bytes(Path::new(path), bound)?;
    crate::seal::key_from_text(&bytes, config)
}

/// The bytes of a regular file, never more than the limit: a key does not have to be text.
fn read_bytes(path: &Path, limit: u64) -> Result<Vec<u8>, PassportError> {
    use std::io::Read;
    let io = |source| PassportError::Io {
        path: path.to_path_buf(),
        source,
    };
    if !std::fs::metadata(path).map_err(io)?.is_file() {
        return Err(io(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "it is not a regular file",
        )));
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(io)?
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(io)?;
    if bytes.len() as u64 > limit {
        return Err(PassportError::TooLarge { what: "input file" });
    }
    Ok(bytes)
}

/// The `--check NAME=FILE` options, taken out of the arguments in the order they were given.
fn take_checks(args: &mut Vec<String>) -> Result<Vec<(String, String)>, Stop> {
    let mut out = Vec::new();
    while let Some(at) = args.iter().position(|a| a == "--check") {
        let pair = args.get(at + 1).and_then(|v| v.split_once('='));
        let Some((name, file)) = pair.filter(|(n, f)| !n.is_empty() && !f.is_empty()) else {
            return Err(Stop::Usage);
        };
        out.push((name.to_string(), file.to_string()));
        args.drain(at..=at + 1);
    }
    Ok(out)
}

/// The `--profile FILE` options, taken out of the arguments in the order they were given.
fn take_profiles(args: &mut Vec<String>) -> Result<Vec<String>, Stop> {
    let mut out = Vec::new();
    while let Some(at) = args.iter().position(|a| a == "--profile") {
        let Some(file) = args.get(at + 1).filter(|f| !f.starts_with("--")) else {
            return Err(Stop::Usage);
        };
        out.push(file.clone());
        args.drain(at..=at + 1);
    }
    Ok(out)
}

fn dispatch(lang: Lang, mut args: Vec<String>, out: &mut dyn Write) -> Result<i32, Stop> {
    let mut config = Config::default();
    if let Some(path) = take_value(&mut args, "--config")? {
        config = Config::parse(&read_text(Path::new(&path), 1024 * 1024)?)?;
    }
    let created = take_value(&mut args, "--created")?;
    let history = take_value(&mut args, "--history")?;
    let checks = take_checks(&mut args)?;
    let profiles = take_profiles(&mut args)?;
    let target = take_value(&mut args, "--out")?;
    let require_pass = match args.iter().position(|a| a == "--require-pass") {
        Some(at) => {
            args.remove(at);
            true
        }
        None => false,
    };
    refuse_unknown(&args)?;
    let command = args.first().map(String::as_str);
    if (target.is_some() && command != Some("from-project"))
        || (require_pass && !matches!(command, Some("check" | "verify")))
    {
        return Err(Stop::Usage);
    }
    let records =
        created.is_some() || history.is_some() || !checks.is_empty() || !profiles.is_empty();
    if records && args.first().map(String::as_str) != Some("from-project") {
        return Err(Stop::Usage);
    }
    let load = |path: &str| -> Result<Passport, PassportError> {
        let text = read_text(Path::new(path), config.max_file_bytes)?;
        Passport::from_json(&text, &config)
    };
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        ["check", file] => {
            let passport = load(file)?;
            let findings = passport.check(&config);
            print_findings(lang, &findings, out);
            let failed = require_pass && say_not_passed(lang, &passport, out);
            Ok(if findings.is_empty() && !failed { 0 } else { 1 })
        }
        ["verify", file, folder] => {
            let passport = load(file)?;
            let mut findings = passport.verify(Path::new(folder), &config)?;
            // what is wrong in the passport itself counts too, once for each code and subject
            for found in passport.check(&config) {
                if !findings
                    .iter()
                    .any(|f| (f.code, &f.subject) == (found.code, &found.subject))
                {
                    findings.push(found);
                }
            }
            print_findings(lang, &findings, out);
            let _ = writeln!(out, "{}", lang.pick(&texts::W_NOT_SEALED));
            let failed = require_pass && say_not_passed(lang, &passport, out);
            Ok(if findings.is_empty() && !failed { 0 } else { 1 })
        }
        ["from-project", folder, project] => {
            let base = Path::new(folder);
            let mut passport = crate::suite::from_project(base, project, created.clone(), &config)?;
            let evidence = Evidence {
                history: history.clone(),
                checks: checks.clone(),
                profiles: profiles.clone(),
            };
            if evidence.history.is_some()
                || !evidence.checks.is_empty()
                || !evidence.profiles.is_empty()
            {
                passport = evidence::record(passport, base, &evidence, &config)?;
            }
            let text = passport.to_json()?;
            match &target {
                Some(file) => write_whole(Path::new(file), &text)?,
                None => {
                    let _ = writeln!(out, "{text}");
                }
            }
            Ok(0)
        }
        ["hash", file] => {
            let _ = writeln!(out, "{}", load(file)?.hash());
            Ok(0)
        }
        ["compare", a, b] => {
            let lines = load(a)?.compare_in(&load(b)?, lang);
            for line in &lines {
                let _ = writeln!(out, "{}", one_line(line));
            }
            Ok(if lines.is_empty() { 0 } else { 1 })
        }
        ["seal", file, key_file] => {
            let passport = load(file)?;
            let key = read_key(key_file, &config)?;
            let sealed = crate::seal::seal(&passport, &key);
            let _ = writeln!(out, "{}", sealed.to_json()?);
            Ok(0)
        }
        ["verify-seal", file, seal_file, key_file] => {
            let passport = load(file)?;
            let text = read_text(Path::new(seal_file), config.max_file_bytes)?;
            let sealed = crate::seal::Seal::from_json(&text, &config)?;
            let key = read_key(key_file, &config)?;
            let (text, code) = match sealed.verify(&passport, &key) {
                Status::Valid => (&texts::SEAL_VALID, 0),
                Status::Modified => (&texts::SEAL_MODIFIED, 1),
                Status::WrongKeyOrForged => (&texts::SEAL_WRONG, 1),
            };
            let _ = writeln!(out, "{}", lang.pick(text));
            Ok(code)
        }
        ["hashfiles", folder, paths @ ..] if !paths.is_empty() => {
            let paths: Vec<String> = paths.iter().map(|p| p.to_string()).collect();
            let refs = hash_files(Path::new(folder), &paths, &config)?;
            let text = serde_json::to_string_pretty(&refs)
                .map_err(|e| PassportError::BadJson(e.to_string()))?;
            let _ = writeln!(out, "{text}");
            Ok(0)
        }
        _ => Err(Stop::Usage),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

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
    fn require_pass_fails_a_passport_that_records_a_failed_check() {
        let work = tempfile::tempdir().unwrap();
        let file = work.path().join("p.json");
        let check = format!(
            r#""checks":[{{"name":"drc","verdict":"fail","report_sha256":"{}"}}]"#,
            "1".repeat(64)
        );
        fs::write(
            &file,
            passport_for(&"0".repeat(64)).replace(r#""checks":[]"#, &check),
        )
        .unwrap();
        let file = file.to_str().unwrap();
        assert_eq!(call(&["check", file]).0, 0);
        let (code, text, _) = call(&["check", file, "--require-pass"]);
        assert_eq!(code, 1);
        assert!(
            text.contains("the check drc does not say pass: fail"),
            "{text}"
        );
        assert_eq!(call(&["hash", file, "--require-pass"]).0, 2);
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
        let mut out = CheckedOut::new(&mut sink);
        assert!(writeln!(out, "first").is_err());
        assert!(writeln!(out, "second").is_err());
        let error = out.finish().unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }

    #[test]
    fn the_flush_at_the_end_is_checked() {
        let mut sink = FailsOnFlush(Vec::new());
        let mut out = CheckedOut::new(&mut sink);
        writeln!(out, "all of it").unwrap();
        assert!(out.finish().is_err());
        let mut fine = Vec::new();
        let mut out = CheckedOut::new(&mut fine);
        writeln!(out, "all of it").unwrap();
        out.finish().unwrap();
        assert_eq!(fine, b"all of it\n");
    }

    #[test]
    fn a_result_that_cannot_be_written_ends_with_the_exit_code_2() {
        // --help and -h are not a wrong use: the usage goes to the normal output
        for flag in ["--help", "-h"] {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            assert_eq!(run(&[flag.to_string()], &mut out, &mut err), 0, "{flag}");
            assert!(!out.is_empty() && err.is_empty(), "{flag}");
        }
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
