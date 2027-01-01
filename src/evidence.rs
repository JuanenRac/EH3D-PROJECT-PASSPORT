// =============================================================================
// EH3D-PROJECT-PASSPORT - src/evidence.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the other programs of the suite wrote about a project, recorded in its passport: the history of EH3D-DESIGN-HISTORY and the reports of the checks
//! (the report of EH3D-DESIGN-VERIFIER, the gate of EH3D-VALIDATION-LAB).
//!
//! Each file is recorded by its path and SHA-256, so `verify` says when it changed. The chain of a history is checked before it is recorded. A report says its
//! verdict as `"verdict"` (`pass`, `fail` or `inconclusive`) or as `"passed"` (true or false); when it names the revision it checked and the history is given,
//! a revision that is not the last one of the history is written in the pending section. Nothing is run here and nothing is written to the files.

use crate::config::Config;
use crate::error::PassportError;
use crate::parts::ProfileRef;
use crate::passport::{is_sha256, CheckRef, FileRef, Passport};
use crate::suite::locate;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::Path;

/// The files of the other programs to record. Every path is relative to the folder of the project.
#[derive(Debug, Clone, Default)]
pub struct Evidence {
    /// The history file of EH3D-DESIGN-HISTORY.
    pub history: Option<String>,
    /// The name of each check and the file with its report.
    pub checks: Vec<(String, String)>,
    /// The files with a citation of a manufacturing profile, as `cite` of EH3D-MANUFACTURING-PROFILE writes it.
    pub profiles: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    seq: u64,
    parent: String,
    kind: String,
    object: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    before: Option<String>,
    #[serde(default)]
    after: Option<String>,
    hash: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct History {
    #[serde(default)]
    entries: Vec<Entry>,
    #[allow(dead_code)]
    #[serde(default)]
    states: std::collections::BTreeMap<String, String>,
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn refused(file: &str, why: impl Into<String>) -> PassportError {
    PassportError::Evidence {
        file: file.to_string(),
        why: why.into(),
    }
}

/// A file of the folder, within the limit of the settings: its SHA-256 and its text without a byte order mark.
fn read(base: &Path, file: &str, config: &Config) -> Result<(String, String), PassportError> {
    let path = locate(base, file, config)?;
    let io = |source| PassportError::Io {
        path: path.clone(),
        source,
    };
    if !std::fs::metadata(&path).map_err(io)?.is_file() {
        return Err(refused(file, "it is not a regular file"));
    }
    let mut bytes = Vec::new();
    std::fs::File::open(&path)
        .map_err(io)?
        .take(config.max_file_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(io)?;
    if bytes.len() as u64 > config.max_file_bytes {
        return Err(PassportError::TooLarge { what: "input file" });
    }
    let hash = hex(&bytes);
    let text = String::from_utf8(bytes).map_err(|_| refused(file, "it is not UTF-8 text"))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_string();
    Ok((hash, text))
}

/// The hashes of the operations of a history whose chain holds, oldest first.
fn revisions(file: &str, text: &str) -> Result<Vec<String>, PassportError> {
    if !text.trim_start().starts_with('{') {
        return Err(refused(file, "it is not a history"));
    }
    let history: History = serde_json::from_str(text).map_err(|e| refused(file, e.to_string()))?;
    let mut parent = String::new();
    let mut out = Vec::with_capacity(history.entries.len());
    for (index, e) in history.entries.into_iter().enumerate() {
        let number = index as u64 + 1;
        let content =
            serde_json::json!([e.seq, e.parent, e.kind, e.object, e.summary, e.before, e.after])
                .to_string();
        if e.seq != number || e.parent != parent || e.hash != hex(content.as_bytes()) {
            return Err(refused(
                file,
                format!("operation {number} of the history does not chain"),
            ));
        }
        parent = e.hash.clone();
        out.push(e.hash);
    }
    if out.is_empty() {
        return Err(refused(file, "the history has no operation"));
    }
    Ok(out)
}

fn verdict(report: &Value) -> Option<&'static str> {
    let passed =
        report
            .get("passed")
            .and_then(Value::as_bool)
            .map(|passed| if passed { "pass" } else { "fail" });
    let Some(said) = report.get("verdict") else {
        return passed;
    };
    let said = match said.as_str()? {
        "pass" => "pass",
        "fail" => "fail",
        "inconclusive" => "inconclusive",
        _ => return None,
    };
    // a report that says one thing with `verdict` and another with `passed` is not believed either way
    match passed {
        Some(passed) if passed != said => None,
        _ => Some(said),
    }
}

/// The passport with the files of the evidence recorded in it. A file that cannot be trusted refuses the whole, so a passport never records half of it.
pub fn record(
    mut passport: Passport,
    base: &Path,
    evidence: &Evidence,
    config: &Config,
) -> Result<Passport, PassportError> {
    let mut history = Vec::new();
    if let Some(file) = &evidence.history {
        let (sha256, text) = read(base, file, config)?;
        history = revisions(file, &text)?;
        passport.inputs.push(FileRef {
            path: file.clone(),
            sha256,
            note: format!(
                "history: {} operations, head {}",
                history.len(),
                history.last().map_or("", String::as_str)
            ),
        });
    }
    for (name, file) in &evidence.checks {
        if name.trim().is_empty() || passport.checks.iter().any(|c| &c.name == name) {
            return Err(refused(file, "each check needs its own name"));
        }
        let (sha256, text) = read(base, file, config)?;
        let report: Value =
            serde_json::from_str(&text).map_err(|e| refused(file, e.to_string()))?;
        let said = verdict(&report).ok_or_else(|| {
            refused(
                file,
                "the report does not give one clear `verdict` or `passed`",
            )
        })?;
        passport.checks.push(CheckRef {
            name: name.clone(),
            verdict: said.into(),
            report_sha256: sha256.clone(),
        });
        if !passport.outputs.iter().any(|o| &o.path == file) {
            passport.outputs.push(FileRef {
                path: file.clone(),
                sha256,
                note: format!("check {name}"),
            });
        }
        let revision = report.get("revision").and_then(Value::as_str);
        if let Some(revision) = revision.filter(|_| !history.is_empty()) {
            match history.iter().position(|hash| hash == revision) {
                Some(at) if at + 1 == history.len() => {}
                Some(at) => passport.pending.push(format!(
                    "the check {name} was made on an earlier revision (operation {})",
                    at + 1
                )),
                None => passport.pending.push(format!(
                    "the check {name} was made on a revision that is not in the history"
                )),
            }
        }
    }
    for file in &evidence.profiles {
        let (_, text) = read(base, file, config)?;
        // a JSON array would be read as a list of the fields in order, so only an object is a citation
        if !text.trim_start().starts_with('{') {
            return Err(refused(file, "it is not a citation of a profile"));
        }
        let cited: ProfileRef =
            serde_json::from_str(&text).map_err(|e| refused(file, e.to_string()))?;
        if !is_sha256(&cited.sha256) {
            return Err(refused(
                file,
                "the sha256 is not 64 lower-case hexadecimal digits",
            ));
        }
        if !passport.profiles.contains(&cited) {
            passport.profiles.push(cited);
        }
    }
    // a passport that is written has to be readable with the same settings
    let text = passport.to_json()?;
    Passport::from_json(&text, config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_that_contradicts_itself_has_no_verdict() {
        let said = |text: &str| verdict(&serde_json::from_str(text).unwrap());
        assert_eq!(said(r#"{"verdict":"pass","passed":true}"#), Some("pass"));
        assert_eq!(said(r#"{"passed":false}"#), Some("fail"));
        assert_eq!(said(r#"{"verdict":"pass","passed":false}"#), None);
        assert_eq!(said(r#"{"verdict":"inconclusive","passed":true}"#), None);
        assert_eq!(said(r#"{"verdict":1,"passed":true}"#), None);
    }
}
