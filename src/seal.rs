// =============================================================================
// EH3D-PROJECT-PASSPORT - src/seal.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The optional seal of a passport: a keyed hash (HMAC-SHA256) of the SHA-256 of the canonical passport.
//!
//! A sealed passport verifies and a modified one does not. This is a shared secret, not a public-key signature: whoever has the key can seal and whoever has the
//! key can verify, so the seal shows that the passport was not changed since somebody who holds the key sealed it, and it shows nothing to anybody else. The key
//! policy of the suite (who holds a key, how it is kept, a public-key signature) has not been decided; until it is, nothing here asks for a seal and a passport
//! without one is as valid as before.
//!
//! The key is never printed, never put in an error message and never stored in the passport or in the seal. The comparison of the two values is made in
//! constant time.

use crate::config::Config;
use crate::error::PassportError;
use crate::passport::{is_sha256, Passport};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The only algorithm of a seal.
pub const ALGORITHM: &str = "hmac-sha256";

/// What the keyed hash covers besides the hash of the passport, so a seal made for another purpose cannot be taken for this one.
const DOMAIN: &str = "eh3d-project-passport-seal-v1\n";

/// The seal: the algorithm, the hash of the passport it covers and the keyed hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seal {
    /// The algorithm, always `hmac-sha256`.
    pub algorithm: String,
    /// The SHA-256 of the canonical passport that was sealed (64 lower-case hexadecimal digits).
    pub passport_sha256: String,
    /// The HMAC-SHA256 of the domain text and `passport_sha256` (64 lower-case hexadecimal digits).
    pub mac: String,
}

/// The result of verifying a seal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// The passport is the one that was sealed and the key is the one that sealed it.
    Valid,
    /// The seal is well formed but covers another passport: the passport changed after it was sealed (or this is the seal of another passport).
    Modified,
    /// The passport matches what the seal says, but the keyed hash does not: the key is not the one that sealed it, or the seal was forged.
    WrongKeyOrForged,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// HMAC-SHA256 (RFC 2104) of the message with the key.
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        block[..32].copy_from_slice(Sha256::digest(key).as_slice());
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let mut inner = Sha256::new();
    inner.update(block.map(|b| b ^ 0x36));
    inner.update(message);
    let inner_hash = inner.finalize();
    let mut outer = Sha256::new();
    outer.update(block.map(|b| b ^ 0x5c));
    outer.update(inner_hash);
    let mut out = [0u8; 32];
    out.copy_from_slice(outer.finalize().as_slice());
    out
}

/// Whether two byte strings are equal, taking the same time whatever the place where they first differ.
fn same_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// The key from the text of a key file: the bytes of the text without the line end at its end, within the length bounds of the settings. The error never holds the key.
pub fn key_from_text(text: &[u8], config: &Config) -> Result<Vec<u8>, PassportError> {
    let mut end = text.len();
    while end > 0 && (text[end - 1] == b'\n' || text[end - 1] == b'\r') {
        end -= 1;
    }
    let key = &text[..end];
    if key.len() < config.min_key_bytes {
        return Err(PassportError::Seal(format!(
            "the key is shorter than the {} bytes that the settings ask for",
            config.min_key_bytes
        )));
    }
    if key.len() > config.max_key_bytes {
        return Err(PassportError::Seal(format!(
            "the key is longer than the {} bytes that the settings allow",
            config.max_key_bytes
        )));
    }
    Ok(key.to_vec())
}

fn mac_of(passport_sha256: &str, key: &[u8]) -> String {
    let message = format!("{DOMAIN}{passport_sha256}");
    hex(&hmac_sha256(key, message.as_bytes()))
}

/// Seal a passport with a key.
pub fn seal(passport: &Passport, key: &[u8]) -> Seal {
    let passport_sha256 = passport.hash();
    Seal {
        algorithm: ALGORITHM.to_string(),
        mac: mac_of(&passport_sha256, key),
        passport_sha256,
    }
}

impl Seal {
    /// Read a seal from JSON. A field that is not known, another algorithm, or a hash or a keyed hash that is not 64 lower-case hexadecimal digits is an error.
    pub fn from_json(text: &str, config: &Config) -> Result<Seal, PassportError> {
        let bad = |message: &str| PassportError::Seal(message.to_string());
        if text.len() as u64 > config.max_file_bytes {
            return Err(PassportError::TooLarge { what: "seal bytes" });
        }
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if !text.trim_start().starts_with('{') {
            return Err(bad("a JSON object was expected"));
        }
        let seal: Seal = serde_json::from_str(text)
            .map_err(|e| PassportError::Seal(format!("it is not a seal: {e}")))?;
        if seal.algorithm != ALGORITHM {
            return Err(bad("the algorithm is not hmac-sha256"));
        }
        if !is_sha256(&seal.passport_sha256) || !is_sha256(&seal.mac) {
            return Err(bad(
                "the hash and the keyed hash are 64 lower-case hexadecimal digits",
            ));
        }
        Ok(seal)
    }

    /// The seal as JSON.
    pub fn to_json(&self) -> Result<String, PassportError> {
        serde_json::to_string_pretty(self).map_err(|e| PassportError::Seal(e.to_string()))
    }

    /// Whether the seal covers this passport and was made with this key. The two checks are made one after the other, so the answer says which one failed.
    pub fn verify(&self, passport: &Passport, key: &[u8]) -> Status {
        // the hash of the passport is not secret, so it is compared as it is
        if self.passport_sha256 != passport.hash() {
            return Status::Modified;
        }
        let expected = mac_of(&self.passport_sha256, key);
        if same_bytes(expected.as_bytes(), self.mac.as_bytes()) {
            Status::Valid
        } else {
            Status::WrongKeyOrForged
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &[u8] = b"a key of sixteen bytes or more";

    fn passport(project: &str) -> Passport {
        let text = format!(
            r#"{{"project":"{project}","tools":[{{"name":"phoenix","version":"0.1.0"}}],"inputs":[],"outputs":[],"checks":[],"limitations":["never built"],"pending":[]}}"#
        );
        Passport::from_json(&text, &Config::default()).unwrap()
    }

    #[test]
    fn hmac_matches_the_published_test_vectors() {
        // RFC 4231, cases 1, 2 and 6 (a key longer than the block is hashed first)
        let cases: [(Vec<u8>, &str, &str); 3] = [
            (
                vec![0x0b; 20],
                "Hi There",
                "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7",
            ),
            (
                b"Jefe".to_vec(),
                "what do ya want for nothing?",
                "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843",
            ),
            (
                vec![0xaa; 131],
                "Test Using Larger Than Block-Size Key - Hash Key First",
                "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54",
            ),
        ];
        for (key, message, expected) in cases {
            assert_eq!(hex(&hmac_sha256(&key, message.as_bytes())), expected);
        }
    }

    #[test]
    fn the_seal_has_the_hash_of_the_canonical_passport_and_a_fixed_keyed_hash() {
        let p = passport("board");
        let s = seal(&p, b"kkkkkkkkkkkkkkkk");
        assert_eq!(s.algorithm, "hmac-sha256");
        assert_eq!(s.passport_sha256, p.hash());
        assert_eq!(s.mac, mac_of(&p.hash(), b"kkkkkkkkkkkkkkkk"));
        assert_eq!(s.mac.len(), 64);
        // the same passport and key always give the same seal
        assert_eq!(s, seal(&p, b"kkkkkkkkkkkkkkkk"));
    }

    #[test]
    fn the_keyed_hash_of_a_known_passport_hash_is_fixed() {
        // an independent HMAC of the domain text and 64 letters a, with the key of sixteen letters k
        let a64 = "a".repeat(64);
        assert_eq!(
            mac_of(&a64, &[b'k'; 16]),
            "1df9b4d3647479ea664a8d416dd7e2fe5a4a7b0393ab7819add1828f5b9b8434"
        );
    }

    #[test]
    fn a_sealed_passport_verifies() {
        let p = passport("board");
        let s = seal(&p, KEY);
        assert_eq!(s.verify(&p, KEY), Status::Valid);
    }

    #[test]
    fn a_modified_passport_does_not_verify() {
        let s = seal(&passport("board"), KEY);
        assert_eq!(s.verify(&passport("board 2"), KEY), Status::Modified);
    }

    #[test]
    fn the_order_of_the_sections_does_not_break_the_seal() {
        let one = Passport::from_json(
            r#"{"project":"b","tools":[{"name":"a","version":"1"},{"name":"b","version":"2"}],"inputs":[],"outputs":[],"checks":[],"limitations":["x","y"],"pending":[]}"#,
            &Config::default(),
        )
        .unwrap();
        let other = Passport::from_json(
            r#"{"pending":[],"limitations":["y","x"],"checks":[],"outputs":[],"inputs":[],"tools":[{"name":"b","version":"2"},{"name":"a","version":"1"}],"project":"b"}"#,
            &Config::default(),
        )
        .unwrap();
        assert_eq!(seal(&one, KEY).verify(&other, KEY), Status::Valid);
    }

    #[test]
    fn another_key_or_a_forged_keyed_hash_does_not_verify() {
        let p = passport("board");
        let s = seal(&p, KEY);
        assert_eq!(
            s.verify(&p, b"another key of sixteen bytes"),
            Status::WrongKeyOrForged
        );
        // a forger who changes the passport and also its hash still lacks the key
        let mut forged = seal(&passport("board 2"), b"the key of the forger");
        assert_eq!(
            forged.verify(&passport("board 2"), KEY),
            Status::WrongKeyOrForged
        );
        forged.passport_sha256 = p.hash();
        assert_eq!(forged.verify(&p, KEY), Status::WrongKeyOrForged);
    }

    #[test]
    fn changing_any_one_character_of_the_keyed_hash_or_of_the_key_breaks_the_seal() {
        let p = passport("board");
        let s = seal(&p, KEY);
        for i in 0..64 {
            let mut chars: Vec<char> = s.mac.chars().collect();
            chars[i] = if chars[i] == '0' { '1' } else { '0' };
            let changed = Seal {
                mac: chars.into_iter().collect(),
                ..s.clone()
            };
            assert_eq!(changed.verify(&p, KEY), Status::WrongKeyOrForged, "{i}");
        }
        for i in 0..KEY.len() {
            let mut key = KEY.to_vec();
            key[i] ^= 1;
            assert_eq!(s.verify(&p, &key), Status::WrongKeyOrForged, "{i}");
        }
    }

    #[test]
    fn a_seal_made_for_the_same_hash_with_another_domain_does_not_verify() {
        // a plain HMAC of the hash, without the domain text, is not a seal
        let p = passport("board");
        let plain = hex(&hmac_sha256(KEY, p.hash().as_bytes()));
        let s = Seal {
            algorithm: ALGORITHM.to_string(),
            passport_sha256: p.hash(),
            mac: plain,
        };
        assert_eq!(s.verify(&p, KEY), Status::WrongKeyOrForged);
    }

    #[test]
    fn the_key_is_the_text_without_the_line_end_and_within_the_bounds() {
        let config = Config::default();
        assert_eq!(
            key_from_text(b"0123456789abcdef\n", &config).unwrap().len(),
            16
        );
        assert_eq!(
            key_from_text(b"0123456789abcdef\r\n\r\n", &config)
                .unwrap()
                .len(),
            16
        );
        // a line end inside the key stays
        assert_eq!(
            key_from_text(b"01234567\n89abcdef", &config).unwrap().len(),
            17
        );
        assert!(key_from_text(b"short\n", &config).is_err());
        assert!(key_from_text(b"", &config).is_err());
        assert!(key_from_text(b"\n\n", &config).is_err());
        let long = vec![b'x'; config.max_key_bytes + 1];
        assert!(key_from_text(&long, &config).is_err());
        let longest = vec![b'x'; config.max_key_bytes];
        assert!(key_from_text(&longest, &config).is_ok());
    }

    #[test]
    fn the_error_about_a_key_never_holds_the_key() {
        let secret = b"secret-1";
        let error = key_from_text(secret, &Config::default()).unwrap_err();
        assert!(!error.to_string().contains("secret-1"), "{error}");
    }

    #[test]
    fn a_seal_file_is_read_strictly() {
        let config = Config::default();
        let good = seal(&passport("board"), KEY);
        let json = good.to_json().unwrap();
        assert_eq!(Seal::from_json(&json, &config).unwrap(), good);
        assert!(Seal::from_json(&format!("\u{feff}{json}"), &config).is_ok());
        let h = "a".repeat(64);
        let upper = "A".repeat(64);
        let cases = [
            format!(r#"{{"algorithm":"md5","passport_sha256":"{h}","mac":"{h}"}}"#),
            format!(r#"{{"algorithm":"hmac-sha256","passport_sha256":"{upper}","mac":"{h}"}}"#),
            format!(r#"{{"algorithm":"hmac-sha256","passport_sha256":"{h}","mac":"abc"}}"#),
            format!(
                r#"{{"algorithm":"hmac-sha256","passport_sha256":"{h}","mac":"{h}","key":"x"}}"#
            ),
            format!(r#"{{"algorithm":"hmac-sha256","passport_sha256":"{h}"}}"#),
            "[]".to_string(),
            "".to_string(),
            "{".to_string(),
        ];
        for text in cases {
            assert!(Seal::from_json(&text, &config).is_err(), "{text}");
        }
        let small = Config {
            max_file_bytes: 10,
            ..Config::default()
        };
        assert!(matches!(
            Seal::from_json(&json, &small),
            Err(PassportError::TooLarge { .. })
        ));
    }

    #[test]
    fn same_bytes_compares_every_byte_and_the_length() {
        assert!(same_bytes(b"", b""));
        assert!(same_bytes(b"abc", b"abc"));
        assert!(!same_bytes(b"abc", b"abd"));
        assert!(!same_bytes(b"abc", b"ab"));
        assert!(!same_bytes(b"xbc", b"abc"));
    }

    #[test]
    fn a_random_campaign_never_verifies_a_seal_with_another_key_or_passport() {
        // fixed seed: a failure can be repeated
        let mut state = 0x0DDB_1A5E_5BAD_5EEDu64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for round in 0..200 {
            let name_a = format!("p{}", next() % 50);
            let name_b = format!("p{}", next() % 50);
            let key_a: Vec<u8> = (0..16 + next() % 40)
                .map(|_| (next() % 256) as u8)
                .collect();
            let key_b: Vec<u8> = (0..16 + next() % 40)
                .map(|_| (next() % 256) as u8)
                .collect();
            let s = seal(&passport(&name_a), &key_a);
            assert_eq!(
                s.verify(&passport(&name_a), &key_a),
                Status::Valid,
                "{round}"
            );
            if name_a != name_b {
                assert_eq!(
                    s.verify(&passport(&name_b), &key_a),
                    Status::Modified,
                    "{round}"
                );
            }
            if key_a != key_b {
                assert_ne!(
                    s.verify(&passport(&name_a), &key_b),
                    Status::Valid,
                    "{round}"
                );
            }
        }
    }
}
