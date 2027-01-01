// =============================================================================
// EH3D-PROJECT-PASSPORT - src/suite.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The project file of the suite (`.eh3d`) in a passport: making the passport of a project and comparing a project with what the passport recorded.
//!
//! The project is read with the shared crate `eh3d-project`: every entry is checked against the integrity record of the file and what that crate finds
//! wrong (a record that does not agree, a derived branch that is out of date) is passed on with its `EH3D-PKG` code. A branch is recorded by its content
//! hash, so a file saved again with the same content is the same project. An encrypted branch is recorded by the hash of its stored bytes and is never
//! opened. Nothing here writes the project.

use crate::config::Config;
use crate::error::PassportError;
use crate::parts::ComponentRef;
use crate::passport::{CheckRef, Finding, Passport, Tool};
use crate::texts;
use crate::Code;
use eh3d_project::{Checks, OpenOptions, Project};
use eh3d_safepath::is_safe_path;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// One branch of a project file, as it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BranchRef {
    /// The name of the branch (`pcb`, `cad`, `docs/cad`...).
    pub id: String,
    /// The program that wrote it (empty when the branch has no record).
    pub app: String,
    /// The version of that program.
    pub app_version: String,
    /// The format of the branch.
    pub format: String,
    /// The content hash of the branch.
    pub content_hash: String,
}

/// The project file of the suite a passport cites.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuiteProject {
    /// The path of the file, relative to the folder of the project.
    pub file: String,
    /// The identity of the project, which survives renames of the file.
    pub id: String,
    /// The branches.
    pub branches: Vec<BranchRef>,
}

/// What a project file holds now.
struct State {
    id: String,
    name: String,
    created: Option<String>,
    branches: Vec<BranchRef>,
    /// What the reader of the project finds wrong: the code of the suite, what, and the branch.
    findings: Vec<(String, String, bool)>,
    encrypted: Vec<String>,
    stale: Vec<String>,
    /// The components the project states, and the branches whose lists could not be read.
    components: Vec<ComponentRef>,
    unread: Vec<String>,
}

/// The file of the project in the folder, after the rules of paths and links.
pub(crate) fn locate(
    base: &Path,
    file: &str,
    config: &Config,
) -> Result<std::path::PathBuf, PassportError> {
    if !is_safe_path(file) {
        return Err(PassportError::UnsafePath(file.to_string()));
    }
    let path = base.join(file);
    if config.reject_symlinks {
        let mut at = base.to_path_buf();
        for part in file.split('/') {
            at.push(part);
            if fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(PassportError::Symlink { path: at });
            }
        }
    }
    Ok(path)
}

fn read(path: &Path, config: &Config) -> Result<State, PassportError> {
    let refused = |why: String| PassportError::Project {
        path: path.to_path_buf(),
        why,
    };
    if !fs::metadata(path).is_ok_and(|m| m.is_file()) {
        return Err(refused("it is not a regular file".into()));
    }
    if fs::metadata(path).is_ok_and(|m| m.len() > config.max_hashed_bytes) {
        return Err(refused(format!(
            "it is larger than the {} bytes that the settings allow",
            config.max_hashed_bytes
        )));
    }
    let mut project =
        Project::open(path, &OpenOptions::default()).map_err(|e| refused(e.to_string()))?;
    let findings = project
        .diagnose(&Checks::default())
        .into_iter()
        .map(|f| {
            let detail = match &f.branch {
                Some(branch) => format!("{} {branch}: {}", f.code.code(), f.detail),
                None => format!("{} {}", f.code.code(), f.detail),
            };
            (f.branch.unwrap_or_default(), detail, f.code.is_warning())
        })
        .collect();
    let branches = project
        .branches()
        .map(|b| {
            let (app, app_version, format) = b.record.as_ref().map_or_else(Default::default, |r| {
                (r.app.clone(), r.app_version.clone(), r.format.clone())
            });
            BranchRef {
                id: b.id.clone(),
                app,
                app_version,
                format,
                content_hash: b.hash.clone(),
            }
        })
        .collect();
    let encrypted = project
        .branches()
        .filter(|b| b.is_encrypted())
        .map(|b| b.id.clone())
        .collect();
    let stale = project.stale_refs().into_iter().map(|s| s.branch).collect();
    let (components, unread) = crate::parts::components(&mut project);
    let record = project.record();
    Ok(State {
        components,
        unread,
        id: record.id.clone(),
        name: record.name.clone(),
        created: record.created.clone(),
        branches,
        findings,
        encrypted,
        stale,
    })
}

/// The tools of a project: one entry for each program and version. A program that wrote branches with two versions is listed once for each branch.
fn tools(branches: &[BranchRef]) -> Vec<Tool> {
    let mut versions: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for b in branches.iter().filter(|b| !b.app.is_empty()) {
        versions
            .entry(b.app.as_str())
            .or_default()
            .insert(b.app_version.as_str());
    }
    let mut out = Vec::new();
    for (app, found) in &versions {
        if found.len() == 1 {
            out.extend(found.iter().map(|v| Tool {
                name: (*app).to_string(),
                version: (*v).to_string(),
            }));
        } else {
            out.extend(branches.iter().filter(|b| b.app == *app).map(|b| Tool {
                name: format!("{app} ({})", b.id),
                version: b.app_version.clone(),
            }));
        }
    }
    out
}

/// The passport of the project file `file` of the folder `base`. `created` is the date the person gives; without it, the one the project states. The check
/// `eh3d-project` says `fail` when the reader of the project finds an error, `inconclusive` when a branch is encrypted and was not read, `pass` otherwise.
pub fn from_project(
    base: &Path,
    file: &str,
    created: Option<String>,
    config: &Config,
) -> Result<Passport, PassportError> {
    let state = read(&locate(base, file, config)?, config)?;
    let report: String = state
        .findings
        .iter()
        .map(|(_, detail, _)| format!("{detail}\n"))
        .collect();
    let verdict = if state.findings.iter().any(|(_, _, warning)| !warning) {
        "fail"
    } else if !state.encrypted.is_empty() {
        "inconclusive"
    } else {
        "pass"
    };
    let passport = Passport {
        project: state.name,
        created: created.or(state.created),
        tools: tools(&state.branches),
        inputs: vec![],
        outputs: vec![],
        checks: vec![CheckRef {
            name: "eh3d-project".into(),
            verdict: verdict.into(),
            report_sha256: Sha256::digest(report.as_bytes())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect(),
        }],
        records: vec![],
        suite_project: Some(SuiteProject {
            file: file.to_string(),
            id: state.id,
            branches: state.branches,
        }),
        profiles: vec![],
        components: state.components,
        limitations: state
            .encrypted
            .iter()
            .map(|b| format!("the branch {b} is encrypted and its content was not read"))
            .chain(
                state
                    .unread
                    .iter()
                    .map(|b| format!("the components of the branch {b} could not be read")),
            )
            .collect(),
        pending: state
            .stale
            .iter()
            .map(|b| format!("the branch {b} is out of date with the branch it was derived from"))
            .collect(),
    };
    // a passport that is written has to be readable with the same settings
    let text = passport.to_json()?;
    Passport::from_json(&text, config)
}

/// Compare the project file of a folder with what the passport recorded. A file that cannot be opened is a finding, not a failure of the whole check.
pub(crate) fn verify(
    recorded: &SuiteProject,
    name: &str,
    base: &Path,
    config: &Config,
    out: &mut Vec<Finding>,
) -> Result<(), PassportError> {
    let file = recorded.file.as_str();
    if !is_safe_path(file) {
        out.push(Finding::new(
            Code::UnsafePath,
            file,
            &texts::F_NOT_READ,
            vec![],
        ));
        return Ok(());
    }
    let path = locate(base, file, config)?;
    if !path.is_file() {
        out.push(Finding::new(
            Code::MissingFile,
            file,
            &texts::F_MISSING,
            vec![],
        ));
        return Ok(());
    }
    let state = match read(&path, config) {
        Ok(state) => state,
        Err(PassportError::Project { why, .. }) => {
            out.push(Finding::new(
                Code::ProjectUnreadable,
                file,
                &texts::F_PROJECT_UNREADABLE,
                vec![why],
            ));
            return Ok(());
        }
        Err(error) => return Err(error),
    };
    if state.id != recorded.id {
        out.push(Finding::new(
            Code::ProjectIdentity,
            file,
            &texts::F_PROJECT_OTHER,
            vec![state.id.clone()],
        ));
    } else if state.name != name {
        out.push(Finding::new(
            Code::ProjectIdentity,
            file,
            &texts::F_PROJECT_RENAMED,
            vec![state.name.clone()],
        ));
    }
    // the program, its version and the format are not part of the content hash of a branch
    for branch in &state.branches {
        let differs = recorded.branches.iter().any(|old| {
            old.id == branch.id
                && (&old.app, &old.app_version, &old.format)
                    != (&branch.app, &branch.app_version, &branch.format)
        });
        if differs {
            out.push(Finding::new(
                Code::BranchChanged,
                &branch.id,
                &texts::F_BRANCH_DATA,
                vec![
                    branch.app.clone(),
                    branch.app_version.clone(),
                    branch.format.clone(),
                ],
            ));
        }
    }
    let now: BTreeMap<&str, &str> = state
        .branches
        .iter()
        .map(|b| (b.id.as_str(), b.content_hash.as_str()))
        .collect();
    let then: BTreeMap<&str, &str> = recorded
        .branches
        .iter()
        .map(|b| (b.id.as_str(), b.content_hash.as_str()))
        .collect();
    for (id, hash) in &then {
        match now.get(id) {
            None => out.push(Finding::new(
                Code::BranchMissing,
                id,
                &texts::F_BRANCH_MISSING,
                vec![],
            )),
            Some(found) if found != hash => out.push(Finding::new(
                Code::BranchChanged,
                id,
                &texts::F_BRANCH_CHANGED,
                vec![],
            )),
            Some(_) => {}
        }
    }
    for id in now.keys().filter(|id| !then.contains_key(*id)) {
        out.push(Finding::new(
            Code::BranchNotRecorded,
            id,
            &texts::F_BRANCH_NEW,
            vec![],
        ));
    }
    for (branch, detail, _) in &state.findings {
        let subject = if branch.is_empty() { file } else { branch };
        out.push(Finding::new(
            Code::ProjectFinding,
            subject,
            &texts::F_PROJECT_FINDING,
            vec![detail.clone()],
        ));
    }
    Ok(())
}
