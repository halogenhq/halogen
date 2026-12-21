use hmac::{Hmac, KeyInit, Mac};
use laravel::crypt::Encrypter;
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

// As `content_hash`, for contents that its reader doesn't see whole: under the application's key, they can't check their
// guesses at the rest. The oldest of its keys, so that a hash which a page holds as they rotate still compares.
pub(crate) fn keyed_hash(encrypter: &Encrypter, contents: impl AsRef<[u8]>) -> String {
    let key = encrypter.keys().last().unwrap_or_else(|| encrypter.key());
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
    mac.update(contents.as_ref());
    let mut hash = hex::encode(mac.finalize().into_bytes());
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
    use laravel::config::app::App;
    use laravel::crypt::Cipher;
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

    #[test]
    fn a_keyed_hash_is_the_applications_own_through_a_keys_rotation() {
        let (one, other) = (
            Encrypter::generate_key(Cipher::Aes256Cbc),
            Encrypter::generate_key(Cipher::Aes256Cbc),
        );
        let hash = |key: &str, previous: &[&str]| {
            let app = App {
                key: Some(key.to_owned()),
                previous_keys: previous.iter().map(|key| (*key).to_owned()).collect(),
                ..App::default()
            };
            keyed_hash(&Encrypter::from_config(&app).unwrap(), "abc")
        };
        assert_eq!(hash(&one, &[]).len(), 16);
        assert_ne!(hash(&one, &[]), hash(&other, &[]));
        assert_eq!(hash(&one, &[]), hash(&other, &[&one]));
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
