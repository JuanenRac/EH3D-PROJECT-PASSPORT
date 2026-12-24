// =============================================================================
// EH3D-PROJECT-PASSPORT - src/error.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The typed errors of the library. Nothing panics on bad input: every refusal is one of these.

use crate::texts::{self, fill, Lang, Text};
use std::path::PathBuf;

/// Everything that can go wrong while reading a passport or a configuration.
#[derive(Debug, thiserror::Error)]
pub enum PassportError {
    /// The configuration has a line that is not `key = value`.
    #[error("configuration line {line}: expected `key = value`")]
    ConfigSyntax {
        /// 1-based line number.
        line: usize,
    },
    /// The configuration names a key this version does not know.
    #[error("configuration line {line}: unknown key `{key}`")]
    ConfigUnknownKey {
        /// 1-based line number.
        line: usize,
        /// The key as written.
        key: String,
    },
    /// The configuration value cannot be used.
    #[error("configuration line {line}: bad value for `{key}`")]
    ConfigBadValue {
        /// 1-based line number.
        line: usize,
        /// The key as written.
        key: String,
    },
    /// The seal or its key cannot be used. The text never holds the key.
    #[error("the seal cannot be used: {0}")]
    Seal(String),
    /// The passport is not valid JSON of the expected shape.
    #[error("the passport cannot be read: {0}")]
    BadJson(String),
    /// The passport names no file, so a verification would have nothing to compare.
    #[error(
        "the passport records no input, no output and no project file, so nothing was verified"
    )]
    NothingToVerify,
    /// A path given to `hashfiles` is not a safe relative path inside the folder.
    #[error("unsafe path: {0}")]
    UnsafePath(String),
    /// A file to hash, or a folder on the way to it, is a symbolic link and the settings refuse links (`reject_symlinks`).
    #[error("{path} is a symbolic link; `reject_symlinks = off` in the settings follows links")]
    Symlink {
        /// The file.
        path: std::path::PathBuf,
    },
    /// A bound of the configuration was exceeded.
    #[error("limit exceeded: {what}")]
    TooLarge {
        /// Which bound.
        what: &'static str,
    },
    /// A file could not be read.
    #[error("cannot read {path}: {source}")]
    Io {
        /// The path that failed (as given by the caller).
        path: PathBuf,
        /// The operating system error.
        #[source]
        source: std::io::Error,
    },
    /// A file of another program of the suite that cannot be recorded.
    #[error("{file} cannot be recorded: {why}")]
    Evidence {
        /// The path, as given by the caller.
        file: String,
        /// Why.
        why: String,
    },
    /// A project file of the suite that cannot be read.
    #[error("{path} is not a project that can be read: {why}")]
    Project {
        /// The path, as given by the caller.
        path: PathBuf,
        /// Why, with the code of the suite when the file was refused.
        why: String,
    },
}

impl PassportError {
    /// What is wrong, in a language. What the system or a reader says about a cause stays in its own words.
    pub fn message(&self, lang: Lang) -> String {
        let say = |text: &Text, values: &[&str]| fill(lang.pick(text), values);
        match self {
            PassportError::ConfigSyntax { line } => {
                say(&texts::E_CONFIG_SYNTAX, &[&line.to_string()])
            }
            PassportError::ConfigUnknownKey { line, key } => {
                say(&texts::E_CONFIG_KEY, &[&line.to_string(), key])
            }
            PassportError::ConfigBadValue { line, key } => {
                say(&texts::E_CONFIG_VALUE, &[&line.to_string(), key])
            }
            PassportError::Seal(why) => say(&texts::E_SEAL, &[why]),
            PassportError::BadJson(why) => say(&texts::E_JSON, &[why]),
            PassportError::NothingToVerify => say(&texts::E_NOTHING, &[]),
            PassportError::UnsafePath(path) => say(&texts::E_UNSAFE, &[path]),
            PassportError::Symlink { path } => {
                say(&texts::E_SYMLINK, &[&path.display().to_string()])
            }
            PassportError::TooLarge { what } => say(&texts::E_TOO_LARGE, &[what]),
            PassportError::Io { path, source } => say(
                &texts::E_IO,
                &[&path.display().to_string(), &source.to_string()],
            ),
            PassportError::Evidence { file, why } => say(&texts::E_EVIDENCE, &[file, why]),
            PassportError::Project { path, why } => {
                say(&texts::E_PROJECT, &[&path.display().to_string(), why])
            }
        }
    }
}
