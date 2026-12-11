// =============================================================================
// EH3D-PROJECT-PASSPORT - src/config.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings of the library. Every tuned value is a line of the settings file; a missing line keeps the conservative default.

use crate::error::PassportError;

/// The settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The most bytes a passport file may have.
    pub max_file_bytes: u64,
    /// The most entries one section may hold.
    pub max_entries: usize,
    /// The largest file `verify` and `hashfiles` read, in bytes.
    pub max_hashed_bytes: u64,
    /// Every tool must have a version.
    pub require_tool_versions: bool,
    /// A file to hash that is a symbolic link, or that is reached through a folder of the project that is one, is refused (the link could point outside the folder of the project). Off: links are followed.
    pub reject_symlinks: bool,
    /// The shortest key, in bytes, that `seal` and `verify-seal` accept (a short key is easy to guess).
    pub min_key_bytes: usize,
    /// The longest key, in bytes, that `seal` and `verify-seal` read.
    pub max_key_bytes: usize,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            max_file_bytes: 64 * 1024 * 1024,
            max_entries: 100_000,
            max_hashed_bytes: 4 * 1024 * 1024 * 1024,
            require_tool_versions: true,
            reject_symlinks: true,
            min_key_bytes: 16,
            max_key_bytes: 1024,
        }
    }
}

fn flag(text: &str) -> Option<bool> {
    match text {
        "true" | "on" | "yes" => Some(true),
        "false" | "off" | "no" => Some(false),
        _ => None,
    }
}

impl Config {
    /// Parse a settings file (`key = value` lines, `#` comments).
    pub fn parse(text: &str) -> Result<Config, PassportError> {
        let mut config = Config::default();
        for (index, raw) in text
            .strip_prefix('\u{feff}')
            .unwrap_or(text)
            .lines()
            .enumerate()
        {
            let line = index + 1;
            let raw = raw.trim();
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            let (key, value) = raw
                .split_once('=')
                .ok_or(PassportError::ConfigSyntax { line })?;
            let (key, value) = (key.trim(), value.trim());
            let bad = || PassportError::ConfigBadValue {
                line,
                key: key.to_string(),
            };
            match key {
                "max_file_bytes" => {
                    // a limit of zero bytes would refuse every passport
                    let n: u64 = value.parse().map_err(|_| bad())?;
                    if n == 0 {
                        return Err(bad());
                    }
                    config.max_file_bytes = n;
                }
                "max_hashed_bytes" => config.max_hashed_bytes = value.parse().map_err(|_| bad())?,
                "max_entries" => {
                    let n: usize = value.parse().map_err(|_| bad())?;
                    if n == 0 {
                        return Err(bad());
                    }
                    config.max_entries = n;
                }
                "min_key_bytes" | "max_key_bytes" => {
                    let n: usize = value.parse().map_err(|_| bad())?;
                    // a key of no bytes would seal everything with the same value, and a bound of no bytes would refuse every key
                    if n == 0 {
                        return Err(bad());
                    }
                    if key == "min_key_bytes" {
                        config.min_key_bytes = n;
                    } else {
                        config.max_key_bytes = n;
                    }
                    if config.min_key_bytes > config.max_key_bytes {
                        return Err(bad());
                    }
                }
                "reject_symlinks" => config.reject_symlinks = flag(value).ok_or_else(bad)?,
                "require_tool_versions" => {
                    config.require_tool_versions = flag(value).ok_or_else(bad)?
                }
                _ => {
                    return Err(PassportError::ConfigUnknownKey {
                        line,
                        key: key.to_string(),
                    })
                }
            }
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_conservative() {
        assert!(Config::parse("").unwrap().require_tool_versions);
    }

    #[test]
    fn a_byte_order_mark_and_windows_line_ends_of_a_settings_file_are_read() {
        let c = Config::parse("\u{feff}max_entries = 7\r\nreject_symlinks = off\r\n").unwrap();
        assert_eq!(c.max_entries, 7);
        assert!(!c.reject_symlinks);
        assert_eq!(Config::parse("\u{feff}").unwrap(), Config::default());
        assert!(Config::parse("max_entries = 7\n\u{feff}max_entries = 8\n").is_err());
    }

    #[test]
    fn a_passport_limit_of_zero_bytes_is_refused_and_the_other_numbers_are_read_as_written() {
        assert!(matches!(
            Config::parse("max_file_bytes = 0\n"),
            Err(PassportError::ConfigBadValue { line: 1, .. })
        ));
        assert_eq!(
            Config::parse("max_file_bytes = 1\n")
                .unwrap()
                .max_file_bytes,
            1
        );
        // a limit of zero bytes to hash only lets an empty file through, which is a choice and not a slip
        assert_eq!(
            Config::parse("max_hashed_bytes = 0\n")
                .unwrap()
                .max_hashed_bytes,
            0
        );
        for bad in [
            "max_file_bytes = -1\n",
            "max_file_bytes = 1.5\n",
            "max_file_bytes = 1e3\n",
            "max_file_bytes = 18446744073709551616\n",
            "max_hashed_bytes = \n",
            "max_entries = -3\n",
            "= 1\n",
        ] {
            assert!(Config::parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn lines_change_values_and_bad_lines_are_refused() {
        let c = Config::parse("# c\nrequire_tool_versions = off\nmax_entries = 7\n").unwrap();
        assert!(!c.require_tool_versions);
        assert_eq!(c.max_entries, 7);
        assert!(matches!(
            Config::parse("x\n"),
            Err(PassportError::ConfigSyntax { line: 1 })
        ));
        assert!(matches!(
            Config::parse("a = 1\n"),
            Err(PassportError::ConfigUnknownKey { line: 1, .. })
        ));
        for bad in [
            "max_entries = 0\n",
            "require_tool_versions = maybe\n",
            "reject_symlinks = perhaps\n",
            "max_hashed_bytes = big\n",
        ] {
            assert!(
                matches!(
                    Config::parse(bad),
                    Err(PassportError::ConfigBadValue { line: 1, .. })
                ),
                "{bad:?}"
            );
        }
    }
}
