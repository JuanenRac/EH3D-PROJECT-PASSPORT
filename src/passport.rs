// =============================================================================
// EH3D-PROJECT-PASSPORT - src/passport.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The passport: its sections, the checks, the canonical hash, the comparison with the files of a folder and the comparison of two passports.

use crate::config::Config;
use crate::error::PassportError;
use crate::parts::{ComponentRef, ProfileRef};
use crate::suite::SuiteProject;
use crate::texts::{self, fill, Lang, Text};
use crate::Code;
use eh3d_safepath::is_safe_path;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// A tool and the version that was used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    /// The name of the tool.
    pub name: String,
    /// Its version, as the tool reports it.
    pub version: String,
}

/// A file of the project, by relative path and SHA-256.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileRef {
    /// The path, relative to the folder of the project, with `/` separators.
    pub path: String,
    /// The SHA-256 of the content (64 lower-case hexadecimal digits).
    pub sha256: String,
    /// A free note.
    #[serde(default)]
    pub note: String,
}

/// The result of one check and the hash of its report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckRef {
    /// The name of the check (`rules`, `manufacturing`, ...).
    pub name: String,
    /// What it said (`pass`, `fail`, `inconclusive`), as text.
    pub verdict: String,
    /// The SHA-256 of its report.
    pub report_sha256: String,
}

/// A record of a laboratory test that the passport cites: the data file of the record and the SHA-256 of the record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordRef {
    /// The data file of the record, relative to the folder of the project, with `/` separators.
    pub name: String,
    /// The SHA-256 of the record (64 lower-case hexadecimal digits).
    pub record_sha256: String,
}

/// The passport. Every section is required except `records`, `suite_project`, `profiles` and `components`, which an older passport does not have: an empty section is written as empty, and an empty `records`, `profiles` or `components` or no project file is not written at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Passport {
    /// The name of the project.
    pub project: String,
    /// When the passport was made, as text supplied by the person (this crate does not read the clock).
    #[serde(default)]
    pub created: Option<String>,
    /// The tools and their versions.
    pub tools: Vec<Tool>,
    /// The files the design starts from.
    pub inputs: Vec<FileRef>,
    /// The files and packages the project produced.
    pub outputs: Vec<FileRef>,
    /// The results of the checks.
    pub checks: Vec<CheckRef>,
    /// The records of laboratory tests the passport cites, by their SHA-256. Not written when empty, so a passport without records keeps its bytes and its hash.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub records: Vec<RecordRef>,
    /// The project file of the suite (`.eh3d`) the passport cites, with the content hash of each branch. Not written when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suite_project: Option<SuiteProject>,
    /// The manufacturing profiles the passport cites, by the SHA-256 of their content. Not written when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub profiles: Vec<ProfileRef>,
    /// The components that the project states. Not written when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<ComponentRef>,
    /// The known limitations.
    pub limitations: Vec<String>,
    /// The decisions still pending.
    pub pending: Vec<String>,
}

/// Something wrong in a passport or between a passport and its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The code.
    pub code: Code,
    /// What it is about (a path or a name).
    pub subject: String,
    /// What is wrong, in English.
    pub message: String,
    /// The same sentence as a text of the table of the eight languages.
    text: &'static Text,
    /// What goes in the places of the text.
    values: Vec<String>,
}

impl Finding {
    pub(crate) fn new(
        code: Code,
        subject: &str,
        text: &'static Text,
        values: Vec<String>,
    ) -> Finding {
        let mut finding = Finding {
            code,
            subject: subject.to_string(),
            message: String::new(),
            text,
            values,
        };
        finding.message = finding.message_in(Lang::En);
        finding
    }

    /// What is wrong, in a language. What the reader of a project says about a cause stays in its own words.
    pub fn message_in(&self, lang: Lang) -> String {
        let values: Vec<&str> = self.values.iter().map(String::as_str).collect();
        fill(lang.pick(self.text), &values)
    }
}

/// Whether the text is 64 lower-case hexadecimal digits.
pub fn is_sha256(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The first folder between `base` and the file of the safe path `relative` that is a symbolic link, if any. `base` itself is the choice of the person.
fn linked_folder(base: &Path, relative: &str) -> Option<PathBuf> {
    let (folders, _) = relative.rsplit_once('/')?;
    let mut path = base.to_path_buf();
    for part in folders.split('/') {
        path.push(part);
        if fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) {
            return Some(path);
        }
    }
    None
}

/// The SHA-256 of a file, read in blocks, within the limit of the settings.
pub fn hash_file(path: &Path, config: &Config) -> Result<String, PassportError> {
    let io = |source| PassportError::Io {
        path: path.to_path_buf(),
        source,
    };
    if config.reject_symlinks
        && fs::symlink_metadata(path)
            .map_err(io)?
            .file_type()
            .is_symlink()
    {
        return Err(PassportError::Symlink {
            path: path.to_path_buf(),
        });
    }
    let size = fs::metadata(path).map_err(io)?.len();
    if size > config.max_hashed_bytes {
        return Err(PassportError::TooLarge {
            what: "file to hash",
        });
    }
    let file = fs::File::open(path).map_err(io)?;
    // what is read is bounded too: a file that grows after its size was looked at, or a pipe or a device that says it is empty, stops at the limit
    match hash_reader(file, config.max_hashed_bytes).map_err(io)? {
        Some(hash) => Ok(hash),
        None => Err(PassportError::TooLarge {
            what: "file to hash",
        }),
    }
}

/// The SHA-256 of what a reader gives, read in blocks; `None` as soon as it gives more than `limit` bytes.
fn hash_reader<R: Read>(mut reader: R, limit: u64) -> std::io::Result<Option<String>> {
    let mut hasher = Sha256::new();
    let mut block = vec![0u8; 64 * 1024];
    let mut total: u64 = 0;
    loop {
        let n = reader.read(&mut block)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > limit {
            return Ok(None);
        }
        hasher.update(&block[..n]);
    }
    Ok(Some(hex(&hasher.finalize())))
}

/// The references of the given files of a folder (sorted by path), for writing a passport. The folder is only read.
pub fn hash_files(
    base: &Path,
    paths: &[String],
    config: &Config,
) -> Result<Vec<FileRef>, PassportError> {
    let mut out = Vec::new();
    for path in paths {
        if !is_safe_path(path) {
            return Err(PassportError::UnsafePath(path.clone()));
        }
        if let Some(link) = linked_folder(base, path).filter(|_| config.reject_symlinks) {
            return Err(PassportError::Symlink { path: link });
        }
        out.push(FileRef {
            path: path.clone(),
            sha256: hash_file(&base.join(path), config)?,
            note: String::new(),
        });
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

impl Passport {
    /// Read a passport from JSON, within the bounds of the configuration. A missing section or a field the format does not know is an error.
    pub fn from_json(text: &str, config: &Config) -> Result<Passport, PassportError> {
        if text.len() as u64 > config.max_file_bytes {
            return Err(PassportError::TooLarge {
                what: "passport bytes",
            });
        }
        // the byte order mark that some editors of Windows put at the start of a UTF-8 file is not part of the text
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        // a JSON array would be read as a list of the fields in order, so only an object is a passport
        if !text.trim_start().starts_with('{') {
            return Err(PassportError::BadJson("a JSON object was expected".into()));
        }
        let passport: Passport =
            serde_json::from_str(text).map_err(|e| PassportError::BadJson(e.to_string()))?;
        let biggest = [
            passport.tools.len(),
            passport.inputs.len(),
            passport.outputs.len(),
            passport.checks.len(),
            passport.records.len(),
            passport
                .suite_project
                .as_ref()
                .map_or(0, |s| s.branches.len()),
            passport.profiles.len(),
            passport.components.len(),
            passport.limitations.len(),
            passport.pending.len(),
        ]
        .into_iter()
        .max()
        .unwrap_or(0);
        if biggest > config.max_entries {
            return Err(PassportError::TooLarge { what: "entries" });
        }
        Ok(passport)
    }

    /// The passport with every section sorted: the same content in another order is the same canonical passport.
    pub fn canonical(&self) -> Passport {
        let mut p = self.clone();
        // every field takes part, so two entries with the same name or path do not keep the order they were written in
        let file = |a: &FileRef, b: &FileRef| {
            (&a.path, &a.sha256, &a.note).cmp(&(&b.path, &b.sha256, &b.note))
        };
        p.tools
            .sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
        p.inputs.sort_by(file);
        p.outputs.sort_by(file);
        p.checks.sort_by(|a, b| {
            (&a.name, &a.verdict, &a.report_sha256).cmp(&(&b.name, &b.verdict, &b.report_sha256))
        });
        p.records
            .sort_by(|a, b| (&a.name, &a.record_sha256).cmp(&(&b.name, &b.record_sha256)));
        if let Some(suite) = &mut p.suite_project {
            suite.branches.sort_by(|a, b| {
                (&a.id, &a.app, &a.app_version, &a.format, &a.content_hash).cmp(&(
                    &b.id,
                    &b.app,
                    &b.app_version,
                    &b.format,
                    &b.content_hash,
                ))
            });
        }
        p.profiles.sort_by(|a, b| {
            (&a.profile, a.kind, a.version, &a.sha256)
                .cmp(&(&b.profile, b.kind, b.version, &b.sha256))
        });
        p.components.sort();
        p.limitations.sort();
        p.pending.sort();
        p
    }

    /// The canonical passport as JSON: the same content always gives the same bytes.
    pub fn to_json(&self) -> Result<String, PassportError> {
        serde_json::to_string_pretty(&self.canonical())
            .map_err(|e| PassportError::BadJson(e.to_string()))
    }

    /// The SHA-256 of the canonical content (lower-case hexadecimal).
    pub fn hash(&self) -> String {
        let text = serde_json::to_string(&self.canonical()).unwrap_or_default();
        hex(&Sha256::digest(text.as_bytes()))
    }

    /// What is wrong in the passport itself.
    pub fn check(&self, config: &Config) -> Vec<Finding> {
        let mut out = Vec::new();
        let f =
            |code, subject: &str, text: &'static Text| Finding::new(code, subject, text, vec![]);
        let mut names: BTreeMap<&str, usize> = BTreeMap::new();
        for t in &self.tools {
            *names.entry(t.name.as_str()).or_insert(0) += 1;
            if config.require_tool_versions && t.version.trim().is_empty() {
                out.push(f(Code::MissingToolVersion, &t.name, &texts::F_NO_VERSION));
            }
        }
        for (name, count) in names {
            if count > 1 {
                out.push(f(Code::Duplicate, name, &texts::F_TOOL_TWICE));
            }
        }
        for (section, files) in [("input", &self.inputs), ("output", &self.outputs)] {
            let mut seen = BTreeMap::new();
            for file in files {
                if !is_safe_path(&file.path) {
                    out.push(f(Code::UnsafePath, &file.path, &texts::F_UNSAFE));
                }
                if !is_sha256(&file.sha256) {
                    out.push(f(Code::BadHash, &file.path, &texts::F_HASH));
                }
                if seen.insert(file.path.as_str(), ()).is_some() {
                    out.push(Finding::new(
                        Code::Duplicate,
                        &file.path,
                        &texts::F_FILE_TWICE,
                        vec![section.to_string()],
                    ));
                }
            }
        }
        let mut check_names = BTreeMap::new();
        for c in &self.checks {
            if check_names.insert(c.name.as_str(), ()).is_some() {
                out.push(f(Code::Duplicate, &c.name, &texts::F_CHECK_TWICE));
            }
            if !is_sha256(&c.report_sha256) {
                out.push(f(Code::BadHash, &c.name, &texts::F_REPORT_HASH));
            }
        }
        let mut record_names = BTreeMap::new();
        for r in &self.records {
            if !is_safe_path(&r.name) {
                out.push(f(Code::UnsafePath, &r.name, &texts::F_RECORD_PATH));
            }
            if !is_sha256(&r.record_sha256) {
                out.push(f(Code::BadHash, &r.name, &texts::F_RECORD_HASH));
            }
            if record_names.insert(r.name.as_str(), ()).is_some() {
                out.push(f(Code::Duplicate, &r.name, &texts::F_RECORD_TWICE));
            }
        }
        let mut cited = BTreeMap::new();
        for p in &self.profiles {
            if !is_sha256(&p.sha256) {
                out.push(f(Code::BadHash, &p.profile, &texts::F_PROFILE_HASH));
            }
            if cited
                .insert((p.profile.as_str(), p.kind, p.sha256.as_str()), ())
                .is_some()
            {
                out.push(f(Code::Duplicate, &p.profile, &texts::F_PROFILE_TWICE));
            }
        }
        if let Some(suite) = &self.suite_project {
            if !is_safe_path(&suite.file) {
                out.push(f(Code::UnsafePath, &suite.file, &texts::F_UNSAFE));
            }
            let mut ids = BTreeMap::new();
            for branch in &suite.branches {
                if ids.insert(branch.id.as_str(), ()).is_some() {
                    out.push(f(Code::Duplicate, &branch.id, &texts::F_BRANCH_TWICE));
                }
                if !is_sha256(&branch.content_hash) {
                    out.push(f(Code::BadHash, &branch.id, &texts::F_BRANCH_HASH));
                }
            }
        }
        out.sort_by(|a, b| (a.code, &a.subject).cmp(&(b.code, &b.subject)));
        out
    }

    /// Compare the files of a folder with the passport: a file that is missing or whose content is no longer what was recorded. The folder is only read.
    pub fn verify(&self, base: &Path, config: &Config) -> Result<Vec<Finding>, PassportError> {
        if self.inputs.is_empty() && self.outputs.is_empty() && self.suite_project.is_none() {
            return Err(PassportError::NothingToVerify);
        }
        let mut out = Vec::new();
        for file in self.inputs.iter().chain(&self.outputs) {
            if !is_safe_path(&file.path) {
                out.push(Finding::new(
                    Code::UnsafePath,
                    &file.path,
                    &texts::F_NOT_READ,
                    vec![],
                ));
                continue;
            }
            let path = base.join(&file.path);
            if !path.is_file() {
                out.push(Finding::new(
                    Code::MissingFile,
                    &file.path,
                    &texts::F_MISSING,
                    vec![],
                ));
                continue;
            }
            if let Some(link) = linked_folder(base, &file.path).filter(|_| config.reject_symlinks) {
                return Err(PassportError::Symlink { path: link });
            }
            let actual = hash_file(&path, config)?;
            if actual != file.sha256 {
                out.push(Finding::new(
                    Code::FileMismatch,
                    &file.path,
                    &texts::F_MISMATCH,
                    vec![],
                ));
            }
        }
        if let Some(suite) = &self.suite_project {
            crate::suite::verify(suite, &self.project, base, config, &mut out)?;
        }
        out.sort_by(|a, b| (a.code, &a.subject).cmp(&(b.code, &b.subject)));
        Ok(out)
    }

    /// What differs between two passports, one line each, in a fixed order (in English).
    pub fn compare(&self, other: &Passport) -> Vec<String> {
        self.compare_in(other, Lang::En)
    }

    /// [`Passport::compare`] in a language. Names, paths and hashes are data and are not translated.
    pub fn compare_in(&self, other: &Passport, lang: Lang) -> Vec<String> {
        let (a, b) = (self.canonical(), other.canonical());
        let mut out = Vec::new();
        let say = |how: &'static Text, section: &'static Text, what: &str| {
            fill(lang.pick(how), &[lang.pick(section), what])
        };
        let one = |how: &'static Text, what: &str| fill(lang.pick(how), &[what]);
        let tools = |p: &Passport| -> BTreeMap<String, String> {
            p.tools
                .iter()
                .map(|t| (t.name.clone(), t.version.clone()))
                .collect()
        };
        let (ta, tb) = (tools(&a), tools(&b));
        for (name, va) in &ta {
            match tb.get(name) {
                None => out.push(say(&texts::C_REMOVED, &texts::W_TOOL, name)),
                Some(vb) if vb != va => out.push(say(
                    &texts::C_CHANGED,
                    &texts::W_TOOL,
                    &format!("{name} {va} -> {vb}"),
                )),
                _ => {}
            }
        }
        for name in tb.keys().filter(|n| !ta.contains_key(*n)) {
            out.push(say(&texts::C_ADDED, &texts::W_TOOL, name));
        }
        for (section, fa, fb) in [
            (&texts::W_INPUT, &a.inputs, &b.inputs),
            (&texts::W_OUTPUT, &a.outputs, &b.outputs),
        ] {
            let ma: BTreeMap<&str, &str> = fa
                .iter()
                .map(|f| (f.path.as_str(), f.sha256.as_str()))
                .collect();
            let mb: BTreeMap<&str, &str> = fb
                .iter()
                .map(|f| (f.path.as_str(), f.sha256.as_str()))
                .collect();
            diff_maps(&ma, &mb, section, &say, &mut out);
        }
        let checks = |p: &Passport| -> BTreeMap<String, (String, String)> {
            p.checks
                .iter()
                .map(|c| (c.name.clone(), (c.verdict.clone(), c.report_sha256.clone())))
                .collect()
        };
        let (ca, cb) = (checks(&a), checks(&b));
        for (name, (verdict_a, report_a)) in &ca {
            match cb.get(name) {
                None => out.push(say(&texts::C_REMOVED, &texts::W_CHECK, name)),
                Some((verdict_b, report_b)) => {
                    if verdict_b != verdict_a {
                        out.push(say(
                            &texts::C_CHANGED,
                            &texts::W_CHECK,
                            &format!("{name} {verdict_a} -> {verdict_b}"),
                        ));
                    } else if report_b != report_a {
                        out.push(one(&texts::C_REPORT, name));
                    }
                }
            }
        }
        for name in cb.keys().filter(|n| !ca.contains_key(*n)) {
            out.push(say(&texts::C_ADDED, &texts::W_CHECK, name));
        }
        let records = |p: &Passport| -> BTreeMap<String, String> {
            p.records
                .iter()
                .map(|r| (r.name.clone(), r.record_sha256.clone()))
                .collect()
        };
        let (ra, rb) = (records(&a), records(&b));
        diff_maps(
            &ra.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect(),
            &rb.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect(),
            &texts::W_RECORD,
            &say,
            &mut out,
        );
        match (&a.suite_project, &b.suite_project) {
            (Some(x), None) => out.push(say(&texts::C_REMOVED, &texts::W_PROJECT_FILE, &x.file)),
            (None, Some(y)) => out.push(say(&texts::C_ADDED, &texts::W_PROJECT_FILE, &y.file)),
            (Some(x), Some(y)) => {
                if x.file != y.file || x.id != y.id {
                    out.push(say(&texts::C_CHANGED, &texts::W_PROJECT_FILE, &y.file));
                }
                let hashes = |s: &SuiteProject| -> Vec<(String, String)> {
                    s.branches
                        .iter()
                        .map(|b| (b.id.clone(), b.content_hash.clone()))
                        .collect()
                };
                let (ha, hb) = (hashes(x), hashes(y));
                diff_maps(
                    &ha.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect(),
                    &hb.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect(),
                    &texts::W_BRANCH,
                    &say,
                    &mut out,
                );
            }
            (None, None) => {}
        }
        // a profile is cited by name and kind: other content under the same name is a change
        let profiles = |p: &Passport| -> BTreeMap<String, String> {
            let mut out: BTreeMap<String, String> = BTreeMap::new();
            for r in &p.profiles {
                let hashes = out
                    .entry(format!("{} ({})", r.profile, r.kind.word()))
                    .or_default();
                hashes.push_str(&r.sha256);
                hashes.push(' ');
            }
            out
        };
        let parts = |p: &Passport| -> BTreeMap<String, String> {
            p.components
                .iter()
                .map(|c| {
                    let name = [&c.branch, &c.name, &c.version, &c.id]
                        .into_iter()
                        .filter(|s| !s.is_empty())
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" ");
                    (name, String::new())
                })
                .collect()
        };
        for (section, ma, mb) in [
            (&texts::W_PROFILE, profiles(&a), profiles(&b)),
            (&texts::W_COMPONENT, parts(&a), parts(&b)),
        ] {
            diff_maps(
                &ma.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect(),
                &mb.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect(),
                section,
                &say,
                &mut out,
            );
        }
        for (section, la, lb) in [
            (&texts::W_LIMITATION, &a.limitations, &b.limitations),
            (&texts::W_PENDING, &a.pending, &b.pending),
        ] {
            for text in la.iter().filter(|t| !lb.contains(t)) {
                out.push(say(&texts::C_REMOVED, section, text));
            }
            for text in lb.iter().filter(|t| !la.contains(t)) {
                out.push(say(&texts::C_ADDED, section, text));
            }
        }
        if a.project != b.project {
            out.push(fill(
                lang.pick(&texts::C_PROJECT),
                &[&a.project, &b.project],
            ));
        }
        if a.created != b.created {
            out.push(lang.pick(&texts::C_CREATED).to_string());
        }
        // a safety net: two passports with different content never compare as equal
        if out.is_empty() && a.hash() != b.hash() {
            out.push(lang.pick(&texts::C_OTHER).to_string());
        }
        out
    }
}

/// The lines of two sets of names with a hash: what is gone or differs, in the order of the names, then what is new.
fn diff_maps(
    before: &BTreeMap<&str, &str>,
    after: &BTreeMap<&str, &str>,
    section: &'static Text,
    say: &dyn Fn(&'static Text, &'static Text, &str) -> String,
    out: &mut Vec<String>,
) {
    for (name, hash) in before {
        match after.get(name) {
            None => out.push(say(&texts::C_REMOVED, section, name)),
            Some(found) if found != hash => out.push(say(&texts::C_CHANGED, section, name)),
            _ => {}
        }
    }
    for name in after.keys().filter(|n| !before.contains_key(*n)) {
        out.push(say(&texts::C_ADDED, section, name));
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_reader_that_never_ends_stops_at_the_limit() {
        assert_eq!(
            super::hash_reader(std::io::repeat(0), 1_000_000).unwrap(),
            None
        );
        let abc = super::hash_reader(&b"abc"[..], 3).unwrap().unwrap();
        assert_eq!(
            abc,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(super::hash_reader(&b"abcd"[..], 3).unwrap(), None);
    }

    use super::*;

    fn sha(byte: char) -> String {
        byte.to_string().repeat(64)
    }

    fn sample() -> Passport {
        Passport {
            project: "board".into(),
            created: None,
            tools: vec![
                Tool {
                    name: "phoenix".into(),
                    version: "0.1.0".into(),
                },
                Tool {
                    name: "verifier".into(),
                    version: "0.2.0".into(),
                },
            ],
            inputs: vec![FileRef {
                path: "design/board.phoenixproj".into(),
                sha256: sha('a'),
                note: String::new(),
            }],
            outputs: vec![FileRef {
                path: "out/board.eh3dproj".into(),
                sha256: sha('b'),
                note: String::new(),
            }],
            checks: vec![CheckRef {
                name: "rules".into(),
                verdict: "pass".into(),
                report_sha256: sha('c'),
            }],
            records: vec![],
            suite_project: None,
            profiles: vec![],
            components: vec![],
            limitations: vec!["never built on a machine".into()],
            pending: vec![],
        }
    }

    fn codes(p: &Passport) -> Vec<Code> {
        p.check(&Config::default()).iter().map(|f| f.code).collect()
    }

    #[test]
    fn the_hash_of_a_fixed_passport_is_the_known_one() {
        // a fixed vector: a change of the order of the fields or of the way the content is written changes every hash that was ever quoted
        assert_eq!(
            sample().hash(),
            "1118e75bc3ac4a808d16b55a9edb99d8de12217bb5f79019815a39b83731ea13"
        );
    }

    #[test]
    fn a_clean_passport_has_no_findings() {
        assert!(codes(&sample()).is_empty());
    }

    #[test]
    fn bad_hashes_paths_duplicates_and_missing_versions_are_flagged() {
        let mut p = sample();
        p.inputs.push(FileRef {
            path: "../secret".into(),
            sha256: "xyz".into(),
            note: String::new(),
        });
        p.inputs.push(p.inputs[0].clone());
        p.tools.push(Tool {
            name: "phoenix".into(),
            version: " ".into(),
        });
        p.checks[0].report_sha256 = "ABC".into();
        let c = codes(&p);
        for expected in [
            Code::BadHash,
            Code::UnsafePath,
            Code::Duplicate,
            Code::MissingToolVersion,
        ] {
            assert!(c.contains(&expected), "{expected:?} in {c:?}");
        }
        let lax = Config {
            require_tool_versions: false,
            ..Config::default()
        };
        assert!(!p
            .check(&lax)
            .iter()
            .any(|f| f.code == Code::MissingToolVersion));
        for bad in ["", "/abs", "a\\b", "c:x", "a//b", "a/./b", "a/../b"] {
            assert!(!is_safe_path(bad), "{bad:?}");
        }
        assert!(is_safe_path("a/b.c") && is_sha256(&sha('0')) && !is_sha256(&sha('G')));
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_is_refused_unless_the_settings_follow_links() {
        let work = tempfile::tempdir().unwrap();
        fs::write(work.path().join("real.bin"), b"data").unwrap();
        std::os::unix::fs::symlink(work.path().join("real.bin"), work.path().join("link.bin"))
            .unwrap();
        let config = Config::default();
        assert!(config.reject_symlinks);
        assert!(matches!(
            hash_file(&work.path().join("link.bin"), &config),
            Err(PassportError::Symlink { .. })
        ));
        assert!(hash_file(&work.path().join("real.bin"), &config).is_ok());
        let follow = Config {
            reject_symlinks: false,
            ..Config::default()
        };
        assert_eq!(
            hash_file(&work.path().join("link.bin"), &follow).unwrap(),
            hash_file(&work.path().join("real.bin"), &config).unwrap()
        );
    }

    #[test]
    fn every_section_is_required_and_unknown_fields_are_refused() {
        let config = Config::default();
        let text = sample().to_json().unwrap();
        assert_eq!(
            Passport::from_json(&text, &config).unwrap(),
            sample().canonical()
        );
        let without = text.replace("\"pending\": []", "\"unknown\": []");
        assert!(matches!(
            Passport::from_json(&without, &config),
            Err(PassportError::BadJson(_))
        ));
        let missing =
            r#"{"project":"p","tools":[],"inputs":[],"outputs":[],"checks":[],"limitations":[]}"#;
        assert!(matches!(
            Passport::from_json(missing, &config),
            Err(PassportError::BadJson(_))
        ));
        for bad in ["", "[]"] {
            assert!(matches!(
                Passport::from_json(bad, &config),
                Err(PassportError::BadJson(_))
            ));
        }
    }

    #[test]
    fn the_same_content_in_another_order_has_the_same_hash_and_bytes() {
        let a = sample();
        let mut b = sample();
        b.tools.reverse();
        b.limitations.push("z".into());
        b.limitations.pop();
        assert_eq!(a.hash(), b.hash());
        assert_eq!(a.to_json().unwrap(), b.to_json().unwrap());
        let mut c = sample();
        c.outputs[0].sha256 = sha('d');
        assert_ne!(a.hash(), c.hash());
        assert_eq!(a.hash().len(), 64);
    }

    #[test]
    fn verify_finds_the_files_that_changed_or_are_missing_and_never_writes() {
        let work = tempfile::tempdir().unwrap();
        fs::create_dir_all(work.path().join("design")).unwrap();
        fs::create_dir_all(work.path().join("out")).unwrap();
        fs::write(work.path().join("design/board.phoenixproj"), b"design").unwrap();
        fs::write(work.path().join("out/board.eh3dproj"), b"package").unwrap();
        let config = Config::default();
        let refs = hash_files(
            work.path(),
            &[
                "out/board.eh3dproj".to_string(),
                "design/board.phoenixproj".to_string(),
            ],
            &config,
        )
        .unwrap();
        assert_eq!(refs[0].path, "design/board.phoenixproj");
        let mut p = sample();
        p.inputs = vec![refs[0].clone()];
        p.outputs = vec![refs[1].clone()];
        assert!(p.verify(work.path(), &config).unwrap().is_empty());
        fs::write(work.path().join("out/board.eh3dproj"), b"changed").unwrap();
        fs::remove_file(work.path().join("design/board.phoenixproj")).unwrap();
        let found = p.verify(work.path(), &config).unwrap();
        let codes: Vec<Code> = found.iter().map(|f| f.code).collect();
        assert_eq!(codes, vec![Code::FileMismatch, Code::MissingFile]);
        assert_eq!(
            fs::read(work.path().join("out/board.eh3dproj")).unwrap(),
            b"changed"
        );
        p.inputs.push(FileRef {
            path: "../x".into(),
            sha256: sha('a'),
            note: String::new(),
        });
        assert!(p
            .verify(work.path(), &config)
            .unwrap()
            .iter()
            .any(|f| f.code == Code::UnsafePath));
    }

    #[test]
    fn hashing_files_refuses_unsafe_paths_and_big_files() {
        let work = tempfile::tempdir().unwrap();
        fs::write(work.path().join("a.bin"), b"1234").unwrap();
        let config = Config::default();
        assert!(matches!(
            hash_files(work.path(), &["../a.bin".to_string()], &config),
            Err(PassportError::UnsafePath(_))
        ));
        assert!(matches!(
            hash_files(work.path(), &["missing.bin".to_string()], &config),
            Err(PassportError::Io { .. })
        ));
        let small = Config {
            max_hashed_bytes: 2,
            ..Config::default()
        };
        assert!(matches!(
            hash_files(work.path(), &["a.bin".to_string()], &small),
            Err(PassportError::TooLarge { .. })
        ));
        // the SHA-256 of "1234"
        let refs = hash_files(work.path(), &["a.bin".to_string()], &config).unwrap();
        assert_eq!(
            refs[0].sha256,
            "03ac674216f3e15c761ee1a5e255f067953623c8b388b4459e13f978d7c846f4"
        );
    }

    #[test]
    fn two_passports_are_compared_line_by_line_in_a_fixed_order() {
        let a = sample();
        let mut b = sample();
        b.tools[0].version = "0.2.0".into();
        b.tools.push(Tool {
            name: "thermal".into(),
            version: "1".into(),
        });
        b.inputs[0].sha256 = sha('e');
        b.outputs.push(FileRef {
            path: "out/extra.gbr".into(),
            sha256: sha('f'),
            note: String::new(),
        });
        assert_eq!(
            a.compare(&b),
            vec![
                "tool changed: phoenix 0.1.0 -> 0.2.0",
                "tool added: thermal",
                "input changed: design/board.phoenixproj",
                "output added: out/extra.gbr",
            ]
        );
        assert!(a.compare(&a).is_empty());
    }

    #[test]
    fn checks_limitations_pending_project_and_date_are_compared_too() {
        let a = sample();
        let mut b = sample();
        assert!(a.compare(&b).is_empty());
        b.project = "other".into();
        b.created = Some("later".into());
        b.limitations.push("a new limit".into());
        b.pending.push("a new decision".into());
        b.checks.push(CheckRef {
            name: "extra".into(),
            verdict: "pass".into(),
            report_sha256: sha('1'),
        });
        let lines = a.compare(&b);
        for want in [
            "check added: extra",
            "limitation added: a new limit",
            "pending added: a new decision",
            "created changed",
        ] {
            assert!(lines.iter().any(|l| l == want), "{want}: {lines:?}");
        }
        assert!(
            lines.iter().any(|l| l.starts_with("project changed: ")),
            "{lines:?}"
        );
        // a check that changes its verdict, or only its report
        let c = sample();
        let mut d = c.clone();
        d.checks[0].verdict = "fail".into();
        assert_eq!(c.compare(&d), vec!["check changed: rules pass -> fail"]);
        let mut e = c.clone();
        e.checks[0].report_sha256 = sha('3');
        assert_eq!(c.compare(&e), vec!["check report changed: rules"]);
    }

    #[test]
    fn the_size_limits_apply() {
        let text = sample().to_json().unwrap();
        let small = Config {
            max_file_bytes: 10,
            ..Config::default()
        };
        assert!(matches!(
            Passport::from_json(&text, &small),
            Err(PassportError::TooLarge { .. })
        ));
        let few = Config {
            max_entries: 1,
            ..Config::default()
        };
        assert!(matches!(
            Passport::from_json(&text, &few),
            Err(PassportError::TooLarge { .. })
        ));
    }

    #[test]
    fn only_sixty_four_lower_case_hexadecimal_digits_are_a_sha256() {
        assert!(is_sha256(&sha('a')));
        assert!(is_sha256(&"0123456789abcdef".repeat(4)));
        assert!(!is_sha256(&sha('A')));
        assert!(!is_sha256(&sha('g')));
        assert!(!is_sha256(&"a".repeat(63)));
        assert!(!is_sha256(&"a".repeat(65)));
        assert!(!is_sha256(""));
        // sixty-four bytes that are thirty-two letters of two bytes each
        assert!(!is_sha256(&"\u{e9}".repeat(32)));
    }

    #[test]
    fn a_safe_path_is_relative_with_slashes_and_no_dot_parts() {
        for good in [
            "a",
            "a/b.txt",
            "design/board 1.phoenixproj",
            "a/.hidden",
            "a/b/c/d",
        ] {
            assert!(is_safe_path(good), "{good}");
        }
        for bad in [
            "", "/a", "a//b", "./a", "a/./b", "../a", "a/../b", "a/..", "a\\b", "C:/x", "a/", "a:b",
        ] {
            assert!(!is_safe_path(bad), "{bad}");
        }
    }

    #[test]
    fn making_a_passport_canonical_twice_changes_nothing_and_keeps_the_hash() {
        let mut p = sample();
        p.tools.reverse();
        p.limitations.push("another limit".into());
        p.limitations.reverse();
        let once = p.canonical();
        assert_eq!(once.canonical(), once);
        assert_eq!(p.hash(), once.hash());
    }

    #[test]
    fn a_passport_written_and_read_again_is_its_canonical_form_with_the_same_bytes() {
        let config = Config::default();
        let mut p = sample();
        p.tools.reverse();
        let text = p.to_json().unwrap();
        let again = Passport::from_json(&text, &config).unwrap();
        assert_eq!(again, p.canonical());
        assert_eq!(again.to_json().unwrap(), text);
        assert_eq!(again.hash(), p.hash());
    }

    #[test]
    fn a_text_that_is_not_a_passport_is_an_error_and_never_a_panic() {
        let config = Config::default();
        for text in [
            "",
            " ",
            "null",
            "[]",
            "{",
            "{}",
            "\u{feff}{}",
            "\"text\"",
            "12",
        ] {
            assert!(
                matches!(
                    Passport::from_json(text, &config),
                    Err(PassportError::BadJson(_))
                ),
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_section_of_the_wrong_type_is_refused() {
        let config = Config::default();
        let text = r#"{"project":"p","tools":"none","inputs":[],"outputs":[],"checks":[],"limitations":[],"pending":[]}"#;
        assert!(matches!(
            Passport::from_json(text, &config),
            Err(PassportError::BadJson(_))
        ));
        let text = r#"{"project":"p","tools":[],"inputs":[],"outputs":[],"checks":[],"limitations":[1],"pending":[]}"#;
        assert!(matches!(
            Passport::from_json(text, &config),
            Err(PassportError::BadJson(_))
        ));
    }

    #[test]
    fn a_passport_with_every_section_empty_is_valid_and_has_a_stable_hash() {
        let config = Config::default();
        let text = r#"{"project":"p","tools":[],"inputs":[],"outputs":[],"checks":[],"limitations":[],"pending":[]}"#;
        let p = Passport::from_json(text, &config).unwrap();
        assert_eq!(p.created, None);
        assert_eq!(p.hash(), Passport::from_json(text, &config).unwrap().hash());
        assert_eq!(p.hash().len(), 64);
    }

    #[test]
    fn the_most_entries_of_one_section_is_read_and_one_more_is_not() {
        let mut p = sample();
        p.limitations = (0..3).map(|n| format!("limit {n}")).collect();
        let text = p.to_json().unwrap();
        let exact = Config {
            max_entries: 3,
            ..Config::default()
        };
        assert!(Passport::from_json(&text, &exact).is_ok());
        let fewer = Config {
            max_entries: 2,
            ..Config::default()
        };
        assert!(matches!(
            Passport::from_json(&text, &fewer),
            Err(PassportError::TooLarge { .. })
        ));
    }

    #[test]
    fn a_change_of_the_name_of_the_project_or_of_one_hash_changes_the_hash() {
        let base = sample();
        let mut renamed = sample();
        renamed.project = "other".into();
        let mut flipped = sample();
        flipped.outputs[0].sha256 = sha('d');
        assert_ne!(base.hash(), renamed.hash());
        assert_ne!(base.hash(), flipped.hash());
        assert_ne!(renamed.hash(), flipped.hash());
    }

    #[test]
    fn a_tool_that_is_removed_or_a_check_that_changes_its_verdict_is_said() {
        let a = sample();
        let mut b = sample();
        b.tools.remove(0);
        b.checks[0].verdict = "fail".into();
        assert_eq!(
            a.compare(&b),
            vec!["tool removed: phoenix", "check changed: rules pass -> fail"]
        );
        let mut c = sample();
        c.checks[0].report_sha256 = sha('9');
        assert_eq!(a.compare(&c), vec!["check report changed: rules"]);
    }

    #[test]
    fn comparing_in_one_direction_and_in_the_other_swaps_the_added_and_the_removed() {
        let a = sample();
        let mut b = sample();
        b.pending.push("choose the board house".into());
        assert_eq!(a.compare(&b), vec!["pending added: choose the board house"]);
        assert_eq!(
            b.compare(&a),
            vec!["pending removed: choose the board house"]
        );
    }

    #[test]
    fn the_order_of_the_sections_does_not_make_two_passports_differ() {
        let a = sample();
        let mut b = sample();
        b.tools.reverse();
        b.limitations.reverse();
        assert!(a.compare(&b).is_empty());
        assert!(b.compare(&a).is_empty());
        assert_eq!(a.hash(), b.hash());
    }

    #[test]
    fn a_json_array_is_not_a_passport() {
        let config = Config::default();
        for text in [
            r#"["p",null,[],[],[],[],[],[]]"#,
            r#"  ["p",null,[],[],[],[],[],[]]"#,
        ] {
            assert!(
                matches!(
                    Passport::from_json(text, &config),
                    Err(PassportError::BadJson(_))
                ),
                "{text}"
            );
        }
    }

    #[test]
    fn entries_with_the_same_name_or_path_give_the_same_hash_in_any_order() {
        let mut a = sample();
        a.tools.push(Tool {
            name: "phoenix".into(),
            version: "0.0.9".into(),
        });
        a.inputs.push(FileRef {
            path: a.inputs[0].path.clone(),
            sha256: sha('0'),
            note: "again".into(),
        });
        a.outputs.push(FileRef {
            path: a.outputs[0].path.clone(),
            sha256: a.outputs[0].sha256.clone(),
            note: "other note".into(),
        });
        a.checks.push(CheckRef {
            name: "rules".into(),
            verdict: "fail".into(),
            report_sha256: sha('2'),
        });
        let mut b = a.clone();
        b.tools.reverse();
        b.inputs.reverse();
        b.outputs.reverse();
        b.checks.reverse();
        assert_eq!(a.hash(), b.hash());
        assert_eq!(a.to_json().unwrap(), b.to_json().unwrap());
        assert!(a.compare(&b).is_empty(), "{:?}", a.compare(&b));
    }

    #[test]
    fn seeded_shuffles_never_change_the_hash_the_bytes_or_the_findings() {
        let mut p = sample();
        for n in 0..12u8 {
            p.inputs.push(FileRef {
                path: format!("design/part{}.bin", n % 5),
                sha256: sha(char::from(b'0' + n % 10)),
                note: String::new(),
            });
            p.limitations.push(format!("limit {}", n % 4));
        }
        let config = Config::default();
        let (hash, text, findings) = (p.hash(), p.to_json().unwrap(), p.check(&config));
        let mut rng = crate::sim::SimRng::new(2024);
        for round in 0..50 {
            let mut q = p.clone();
            for i in (1..q.inputs.len()).rev() {
                q.inputs.swap(i, rng.below(i + 1));
            }
            for i in (1..q.limitations.len()).rev() {
                q.limitations.swap(i, rng.below(i + 1));
            }
            assert_eq!(q.hash(), hash, "round {round}");
            assert_eq!(q.to_json().unwrap(), text, "round {round}");
            assert_eq!(q.check(&config).len(), findings.len(), "round {round}");
        }
    }

    #[test]
    fn a_passport_cut_at_any_place_is_an_error_and_never_a_panic() {
        let config = Config::default();
        let mut p = sample();
        p.pending.push("d\u{e9}cision \u{6c7a}".into());
        let text = p.to_json().unwrap();
        for end in (0..text.len()).filter(|i| text.is_char_boundary(*i)) {
            assert!(
                matches!(
                    Passport::from_json(&text[..end], &config),
                    Err(PassportError::BadJson(_))
                ),
                "cut at {end}"
            );
        }
    }

    #[test]
    fn the_most_entries_applies_to_every_section() {
        let one = Config {
            max_entries: 2,
            ..Config::default()
        };
        for section in 0..6 {
            let mut p = sample();
            for _ in 0..3 {
                match section {
                    0 => p.tools.push(p.tools[0].clone()),
                    1 => p.inputs.push(p.inputs[0].clone()),
                    2 => p.outputs.push(p.outputs[0].clone()),
                    3 => p.checks.push(p.checks[0].clone()),
                    4 => p.limitations.push("more".into()),
                    _ => p.pending.push("more".into()),
                }
            }
            let text = p.to_json().unwrap();
            assert!(
                matches!(
                    Passport::from_json(&text, &one),
                    Err(PassportError::TooLarge { what: "entries" })
                ),
                "section {section}"
            );
        }
    }

    #[test]
    fn removed_files_checks_and_notes_of_the_decisions_are_each_one_line() {
        let a = sample();
        let mut b = sample();
        b.inputs.clear();
        b.outputs.clear();
        b.checks.clear();
        b.limitations.clear();
        assert_eq!(
            a.compare(&b),
            vec![
                "input removed: design/board.phoenixproj",
                "output removed: out/board.eh3dproj",
                "check removed: rules",
                "limitation removed: never built on a machine",
            ]
        );
    }

    #[test]
    fn a_change_of_a_note_alone_is_still_said() {
        let a = sample();
        let mut b = sample();
        b.inputs[0].note = "re-exported".into();
        assert_eq!(a.compare(&b), vec!["other content changed"]);
        assert_ne!(a.hash(), b.hash());
    }

    #[test]
    fn a_file_of_exactly_the_limit_and_longer_than_one_block_is_hashed_whole() {
        let work = tempfile::tempdir().unwrap();
        let bytes: Vec<u8> = (0..200_000u32).map(|n| (n % 251) as u8).collect();
        fs::write(work.path().join("big.bin"), &bytes).unwrap();
        let exact = Config {
            max_hashed_bytes: bytes.len() as u64,
            ..Config::default()
        };
        assert_eq!(
            hash_file(&work.path().join("big.bin"), &exact).unwrap(),
            hex(&Sha256::digest(&bytes))
        );
        let less = Config {
            max_hashed_bytes: bytes.len() as u64 - 1,
            ..Config::default()
        };
        assert!(matches!(
            hash_file(&work.path().join("big.bin"), &less),
            Err(PassportError::TooLarge { .. })
        ));
    }

    #[test]
    fn a_folder_in_the_place_of_a_file_cannot_be_hashed() {
        let work = tempfile::tempdir().unwrap();
        fs::create_dir(work.path().join("folder")).unwrap();
        assert!(hash_files(work.path(), &["folder".to_string()], &Config::default()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_is_a_symbolic_link_is_refused_unless_the_settings_follow_links() {
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("secret.bin"), b"data").unwrap();
        let work = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), work.path().join("design")).unwrap();
        let config = Config::default();
        let paths = ["design/secret.bin".to_string()];
        assert!(matches!(
            hash_files(work.path(), &paths, &config),
            Err(PassportError::Symlink { .. })
        ));
        let follow = Config {
            reject_symlinks: false,
            ..Config::default()
        };
        let refs = hash_files(work.path(), &paths, &follow).unwrap();
        let mut p = sample();
        p.inputs = refs;
        p.outputs.clear();
        assert!(matches!(
            p.verify(work.path(), &config),
            Err(PassportError::Symlink { .. })
        ));
        assert!(p.verify(work.path(), &follow).unwrap().is_empty());
    }

    #[test]
    fn a_passport_without_any_file_is_not_verified_as_matching() {
        let text = r#"{"project":"p","tools":[],"inputs":[],"outputs":[],"checks":[],"limitations":[],"pending":[]}"#;
        let config = crate::config::Config::default();
        let passport = crate::passport::Passport::from_json(text, &config).unwrap();
        let result = passport.verify(std::path::Path::new("."), &config);
        assert!(matches!(
            result,
            Err(crate::error::PassportError::NothingToVerify)
        ));
    }

    #[test]
    fn a_check_listed_twice_with_two_verdicts_is_a_duplicate() {
        let text = r#"{"project":"p","tools":[],"inputs":[],"outputs":[],"checks":[
            {"name":"drc","verdict":"fail","report_sha256":"1111111111111111111111111111111111111111111111111111111111111111"},
            {"name":"drc","verdict":"pass","report_sha256":"2222222222222222222222222222222222222222222222222222222222222222"}
            ],"limitations":[],"pending":[]}"#;
        let config = crate::config::Config::default();
        let passport = crate::passport::Passport::from_json(text, &config).unwrap();
        let found = passport.check(&config);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].code, crate::Code::Duplicate);
        assert_eq!(found[0].subject, "drc");
    }

    #[test]
    fn a_name_that_windows_reads_as_a_device_or_as_another_file_is_not_a_safe_path() {
        for bad in [
            "CON",
            "nul",
            "out/Aux",
            "out/prn.txt",
            "out/com1",
            "out/COM9.tar.gz",
            "out/lpt3.log",
            "out/nul .txt",
            "out/com\u{b9}",
            "out/CONIN$",
            "out/CONOUT$",
            "a.",
            "a/b ",
            "a/b...",
            "a/b?.txt",
            "a/b*",
            "a/<b>",
            "a/\"b\"",
            "a/b|c",
            "a/b\nc",
            "a/b\u{7}",
            "a/\u{85}b",
        ] {
            assert!(!is_safe_path(bad), "{bad:?}");
        }
        for good in [
            "console.txt",
            "out/auxiliary.bin",
            "out/nullable",
            "out/com10",
            "out/com",
            "out/lpt0",
            "out/communication.txt",
            "out/.nul",
            "out/a.nul",
            "a/b c.txt",
            "\u{e9}/\u{4e2d}\u{6587}.txt",
        ] {
            assert!(is_safe_path(good), "{good:?}");
        }
    }

    #[test]
    fn a_device_name_in_a_passport_is_reported_and_never_read_or_hashed() {
        let config = Config::default();
        let work = std::env::temp_dir();
        let names = ["NUL".to_string(), "out/com1.txt".to_string()];
        assert!(matches!(
            hash_files(&work, &names, &config),
            Err(PassportError::UnsafePath(_))
        ));
        let mut p = sample();
        p.outputs = names
            .iter()
            .map(|path| FileRef {
                path: path.clone(),
                sha256: sha('d'),
                note: String::new(),
            })
            .collect();
        let found = p.verify(&work, &config).unwrap();
        let unsafe_paths = found.iter().filter(|f| f.code == Code::UnsafePath).count();
        assert_eq!(unsafe_paths, 2, "{found:?}");
        assert!(p.check(&config).iter().any(|f| f.code == Code::UnsafePath));
    }

    #[test]
    fn a_byte_order_mark_at_the_start_of_a_passport_is_skipped() {
        let config = Config::default();
        let text = "\u{feff}{\"project\":\"p\",\"tools\":[],\"inputs\":[],\"outputs\":[],\"checks\":[],\"limitations\":[],\"pending\":[]}";
        assert_eq!(Passport::from_json(text, &config).unwrap().project, "p");
        let twice = format!("\u{feff}{text}");
        assert!(Passport::from_json(&twice, &config).is_err());
        assert!(Passport::from_json("\u{feff}", &config).is_err());
    }

    #[test]
    fn a_text_of_nothing_but_spaces_and_a_text_cut_inside_a_letter_are_errors() {
        let config = Config::default();
        for text in [
            "   ",
            "\n",
            "\t\r\n",
            "{\u{4e2d}",
            "{\"project\":\"\u{4e2d}",
        ] {
            assert!(
                matches!(
                    Passport::from_json(text, &config),
                    Err(PassportError::BadJson(_))
                ),
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_hash_of_a_file_that_is_the_limit_less_one_and_one_more_is_decided_exactly() {
        let work = tempfile::tempdir().unwrap();
        let path = work.path().join("f.bin");
        fs::write(&path, [7u8; 100]).unwrap();
        let at = |limit| Config {
            max_hashed_bytes: limit,
            ..Config::default()
        };
        assert!(hash_file(&path, &at(100)).is_ok());
        assert!(hash_file(&path, &at(101)).is_ok());
        assert!(matches!(
            hash_file(&path, &at(99)),
            Err(PassportError::TooLarge { .. })
        ));
        let empty = work.path().join("empty.bin");
        fs::write(&empty, b"").unwrap();
        assert_eq!(
            hash_file(&empty, &at(0)).unwrap(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    /// The rule that this file had of its own before the shared one, kept to show that the shared one refuses everything it refused.
    mod legacy {
        /// Whether the path is a safe relative path: not empty, not absolute, no drive, no backslash, no empty, `.` or `..` part, and nothing that Windows reads as something
        /// else (a name of a device such as `NUL` or `COM1` with or without an extension, a part that ends in a dot or a space, a character that no name may hold).
        pub fn legacy_is_safe_path(path: &str) -> bool {
            !path.is_empty()
                && !path.starts_with('/')
                && !path.contains('\\')
                && !path.contains(':')
                && path.split('/').all(legacy_is_safe_part)
        }

        fn legacy_is_safe_part(part: &str) -> bool {
            !part.is_empty()
                && part != "."
                && part != ".."
                && !part.ends_with('.')
                && !part.ends_with(' ')
                && !part
                    .chars()
                    .any(|c| c.is_control() || matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
                && !legacy_is_device_name(part)
        }

        /// Whether Windows takes the name of a file for a device: the part before the first dot, without the spaces that end it, is one of the reserved names in any case.
        fn legacy_is_device_name(part: &str) -> bool {
            let stem = part
                .split('.')
                .next()
                .unwrap_or("")
                .trim_end_matches(' ')
                .to_ascii_uppercase();
            if matches!(
                stem.as_str(),
                "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
            ) {
                return true;
            }
            ["COM", "LPT"].iter().any(|prefix| {
                stem.strip_prefix(prefix).is_some_and(|digit| {
                    matches!(
                        digit,
                        "1" | "2"
                            | "3"
                            | "4"
                            | "5"
                            | "6"
                            | "7"
                            | "8"
                            | "9"
                            | "\u{b9}"
                            | "\u{b2}"
                            | "\u{b3}"
                    )
                })
            })
        }
    }

    #[test]
    fn the_shared_rule_refuses_every_path_that_the_old_rule_refused() {
        let mut corpus: Vec<String> = [
            "",
            "/",
            "/a",
            "a",
            "a/b.c",
            "a//b",
            "a/",
            "./a",
            "a/./b",
            "../a",
            "a/..",
            "a\\b",
            "c:x",
            "C:/x",
            "a:b",
            "nul",
            "NUL",
            "nul.txt",
            "a/Nul.tar.gz",
            "a/nul .txt",
            "a/nul  ",
            "CON",
            "con.x",
            "prn",
            "aux.c",
            "CONIN$",
            "conout$.x",
            "com1",
            "COM9.txt",
            "lpt1",
            "LPT9",
            "com\u{b9}",
            "LPT\u{b2}.x",
            "COM\u{b3} .y",
            "com0",
            "com10",
            "lpt0",
            "console",
            "null",
            "nullable",
            "out/.nul",
            "out/a.nul",
            "a/b ",
            "a/b.",
            "a/b...",
            "a/b?",
            "a/b*",
            "a/<b>",
            "a/\"b\"",
            "a/b|c",
            "a/b\nc",
            "a/b\u{7}",
            "a/\u{85}b",
            "a/\u{7f}",
            "a/b c.txt",
            "\u{e9}/\u{4e2}\u{6587}.txt",
            "a/.hidden",
            "design/board 1.phoenixproj",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        // every pair of parts from a list of awkward pieces, joined by `/`, and each piece alone with a suffix
        let pieces = [
            "a",
            "",
            ".",
            "..",
            "nul",
            "NUL.txt",
            "com1",
            "lpt\u{b9}",
            "x ",
            "x.",
            "y?",
            "z|",
            "q:",
            "w\\v",
            "k\u{1}",
            "ok.txt",
            "CONOUT$",
            "aux ",
        ];
        for first in pieces {
            corpus.push(first.to_string());
            for second in pieces {
                corpus.push(format!("{first}/{second}"));
                corpus.push(format!("/{first}/{second}"));
            }
        }
        for path in &corpus {
            if !legacy::legacy_is_safe_path(path) {
                assert!(
                    !is_safe_path(path),
                    "the old rule refused {path:?} and the shared one takes it"
                );
            } else {
                assert!(
                    is_safe_path(path),
                    "the old rule took {path:?} and the shared one refuses it"
                );
            }
        }
    }

    #[test]
    fn the_shared_rule_refuses_what_the_old_rule_did_not_only_by_length() {
        let part = "a".repeat(256);
        assert!(legacy::legacy_is_safe_path(&part) && !is_safe_path(&part));
        let long = vec!["abcdefghij"; 120].join("/");
        assert!(legacy::legacy_is_safe_path(&long) && !is_safe_path(&long));
        assert!(is_safe_path(&"a".repeat(255)));
    }

    fn with_record(name: &str, hash: char) -> Passport {
        let mut p = sample();
        p.records.push(RecordRef {
            name: name.into(),
            record_sha256: sha(hash),
        });
        p
    }

    #[test]
    fn a_passport_cites_the_records_of_laboratory_tests_in_a_section_of_its_own() {
        let p = with_record("lab/sweep.csv", 'd');
        assert!(codes(&p).is_empty());
        let json = p.to_json().unwrap();
        assert!(json.contains("\"records\""));
        let back = Passport::from_json(&json, &Config::default()).unwrap();
        assert_eq!(back.records, p.records);
        assert_eq!(back.hash(), p.hash());
        // a record is part of the content: citing one changes the hash
        assert_ne!(p.hash(), sample().hash());
    }

    #[test]
    fn a_passport_without_records_keeps_its_bytes_and_its_hash_and_an_older_one_is_read() {
        let json = sample().to_json().unwrap();
        assert!(!json.contains("records"));
        let back = Passport::from_json(&json, &Config::default()).unwrap();
        assert!(back.records.is_empty());
        assert_eq!(back.hash(), sample().hash());
    }

    #[test]
    fn the_records_are_sorted_so_that_their_order_does_not_matter() {
        let mut a = with_record("lab/b.csv", 'd');
        a.records.push(RecordRef {
            name: "lab/a.csv".into(),
            record_sha256: sha('e'),
        });
        let mut b = a.clone();
        b.records.reverse();
        assert_eq!(a.hash(), b.hash());
        assert_eq!(a.to_json().unwrap(), b.to_json().unwrap());
        assert!(a.compare(&b).is_empty());
    }

    #[test]
    fn a_bad_record_hash_an_unsafe_name_and_a_record_listed_twice_are_flagged() {
        let mut p = with_record("../secret.csv", 'd');
        p.records[0].record_sha256 = "ABC".into();
        p.records.push(p.records[0].clone());
        let found = codes(&p);
        assert!(found.contains(&Code::UnsafePath));
        assert!(found.contains(&Code::BadHash));
        assert!(found.contains(&Code::Duplicate));
    }

    #[test]
    fn a_record_added_removed_or_changed_is_told_by_name() {
        let a = with_record("lab/sweep.csv", 'd');
        let b = with_record("lab/sweep.csv", 'e');
        assert_eq!(a.compare(&b), vec!["record changed: lab/sweep.csv"]);
        assert_eq!(sample().compare(&a), vec!["record added: lab/sweep.csv"]);
        assert_eq!(a.compare(&sample()), vec!["record removed: lab/sweep.csv"]);
    }

    #[test]
    fn records_that_are_not_a_list_of_name_and_hash_are_refused() {
        let base = sample().to_json().unwrap();
        for records in [
            "\"records\": 1",
            "\"records\": [1]",
            "\"records\": [{\"name\": \"a.csv\"}]",
            "\"records\": [{\"name\": \"a.csv\", \"record_sha256\": \"x\", \"extra\": 1}]",
        ] {
            let text = base.replacen('{', &format!("{{{records},"), 1);
            assert!(
                Passport::from_json(&text, &Config::default()).is_err(),
                "{records}"
            );
        }
    }
}
