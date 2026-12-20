use sha2::{Digest, Sha256};

pub(crate) fn sha256_hex(contents: impl AsRef<[u8]>) -> String {
    hex::encode(Sha256::digest(contents))
}

// 16 digits, as laravel-rust's asset hashes and the Go implementation's content hashes are.
pub(crate) fn content_hash(contents: impl AsRef<[u8]>) -> String {
    let mut hash = sha256_hex(contents);
    hash.truncate(16);
    hash
}

const STORED_NAME: usize = 255;
const STORED_START: usize = 190;

// The framework's tables keep a name in a `string` column, which holds 255 characters. A longer one keeps its start, by
// which a run or a batch is recognized there, and ends in the hash of the whole.
pub(crate) fn stored_name(name: String) -> String {
    if name.chars().count() <= STORED_NAME {
        return name;
    }
    let start: String = name.chars().take(STORED_START).collect();
    format!("{start}.{}", sha256_hex(&name))
}

// The cache puts its prefix before a key and `:lock` may follow it, so a key of the host's values hashes them.
pub(crate) fn cache_key(name: &str, parts: &[&str]) -> String {
    format!("{name}:{}", sha256_hex(parts.join("\0")))
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[test]
    fn hashes_are_sha256_in_lowercase_hex() {
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn a_content_hash_is_the_first_16_digits() {
        assert_eq!(content_hash("abc"), "ba7816bf8f01cfea");
    }

    #[derive(Deserialize)]
    struct Vectors {
        names: Vec<NameCase>,
        keys: Vec<KeyCase>,
    }

    #[derive(Deserialize)]
    struct NameCase {
        name: String,
        stored: String,
    }

    #[derive(Deserialize)]
    struct KeyCase {
        name: String,
        parts: Vec<String>,
        key: String,
    }

    #[test]
    fn stored_names_and_cache_keys_are_the_vectors() {
        let vectors: Vectors =
            serde_json::from_str(include_str!("../../../conformance/vectors/stored-names.json")).unwrap();
        for case in vectors.names {
            let stored = stored_name(case.name);
            assert_eq!(stored, case.stored);
            assert!(stored.chars().count() <= 255, "{stored}");
        }
        for case in vectors.keys {
            let parts: Vec<&str> = case.parts.iter().map(String::as_str).collect();
            assert_eq!(cache_key(&case.name, &parts), case.key);
        }
    }
}
