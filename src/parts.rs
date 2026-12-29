// =============================================================================
// EH3D-PROJECT-PASSPORT - src/parts.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The manufacturing profiles a passport cites and the components that a project of the suite states.
//!
//! A citation of a profile is what `cite` of EH3D-MANUFACTURING-PROFILE writes; the profile itself is not read, and `check-citation` of that program judges it.
//! The components are only those a project states in a documented place: the software components and the lists of the branches `code` and `firmware` (their
//! records and their CycloneDX inventory `inventory.cdx.json`) and the chip of each target of `firmware`. The parts of a board are not in a form that can be read
//! here, and nothing is guessed from other files.

use eh3d_project::Project;
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

/// The kind of a manufacturing profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProfileKind {
    /// A machine of the workshop.
    Machine,
    /// A maker outside it.
    Supplier,
}

impl ProfileKind {
    /// The word of the passport.
    pub fn word(self) -> &'static str {
        match self {
            ProfileKind::Machine => "machine",
            ProfileKind::Supplier => "supplier",
        }
    }
}

/// A citation of one content of a manufacturing profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileRef {
    /// The name of the profile.
    pub profile: String,
    /// Machine or supplier.
    pub kind: ProfileKind,
    /// The version the profile says it is, when it says one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<NonZeroU32>,
    /// The SHA-256 of the content of the profile.
    pub sha256: String,
}

/// A component that a branch of the project states.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComponentRef {
    /// The branch that states it (`code` or `firmware`).
    pub branch: String,
    /// The name of the component, or the chip of a target of firmware.
    pub name: String,
    /// Its version, when the inventory gives one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub version: String,
    /// Its package URL in the inventory, or the part number of a chip.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
}

#[derive(Deserialize)]
struct CodeIn {
    projects: Vec<CodeProjectIn>,
}

#[derive(Deserialize)]
struct CodeProjectIn {
    #[serde(default)]
    components: Vec<String>,
}

#[derive(Deserialize)]
struct FirmwareIn {
    targets: Vec<TargetIn>,
}

#[derive(Deserialize)]
struct TargetIn {
    component: ChipIn,
}

#[derive(Deserialize)]
struct ChipIn {
    chip: String,
    #[serde(default)]
    part_number: String,
}

#[derive(Deserialize)]
struct InventoryIn {
    #[serde(default)]
    components: Vec<ItemIn>,
}

#[derive(Deserialize)]
struct ItemIn {
    name: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    purl: String,
}

/// The file of a branch read as JSON: `None` when the branch has no such file, `Some(Err)` when it cannot be read.
fn file<T: serde::de::DeserializeOwned>(
    project: &mut Project,
    branch: &str,
    name: &str,
) -> Option<Result<T, ()>> {
    if !project.branch(branch)?.files.contains_key(name) {
        return None;
    }
    let bytes = match project.read_entry(branch, name) {
        Ok(bytes) => bytes,
        Err(_) => return Some(Err(())),
    };
    Some(serde_json::from_slice(&bytes).map_err(|_| ()))
}

/// The components that the project states, sorted and without repeats, and the branches whose lists could not be read. An encrypted branch is not opened.
pub(crate) fn components(project: &mut Project) -> (Vec<ComponentRef>, Vec<String>) {
    let mut out = Vec::new();
    let mut unread = Vec::new();
    for branch in ["code", "firmware"] {
        if project.branch(branch).is_none_or(|b| b.is_encrypted()) {
            continue;
        }
        let mut add = |name: String, version: String, id: String| {
            if !name.trim().is_empty() {
                out.push(ComponentRef {
                    branch: branch.to_string(),
                    name,
                    version,
                    id,
                });
            }
        };
        let mut failed = false;
        if branch == "code" {
            match file::<CodeIn>(project, branch, "code.json") {
                Some(Ok(code)) => {
                    for name in code.projects.into_iter().flat_map(|p| p.components) {
                        add(name, String::new(), String::new());
                    }
                }
                Some(Err(())) => failed = true,
                None => {}
            }
        } else {
            match file::<FirmwareIn>(project, branch, "firmware.json") {
                Some(Ok(firmware)) => {
                    for target in firmware.targets {
                        add(
                            target.component.chip,
                            String::new(),
                            target.component.part_number,
                        );
                    }
                }
                Some(Err(())) => failed = true,
                None => {}
            }
        }
        match file::<InventoryIn>(project, branch, "inventory.cdx.json") {
            Some(Ok(inventory)) => {
                for item in inventory.components {
                    add(item.name, item.version, item.purl);
                }
            }
            Some(Err(())) => failed = true,
            None => {}
        }
        if failed {
            unread.push(branch.to_string());
        }
    }
    out.sort();
    out.dedup();
    (out, unread)
}
