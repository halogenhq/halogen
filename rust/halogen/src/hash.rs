use sha2::{Digest, Sha256};

pub(crate) fn sha256_hex(contents: impl AsRef<[u8]>) -> String {
    hex::encode(Sha256::digest(contents))
}

// 16 digits, as laravel-rust's asset hashes and the Go edition's content hashes are.
pub(crate) fn content_hash(contents: impl AsRef<[u8]>) -> String {
    let mut hash = sha256_hex(contents);
    hash.truncate(16);
    hash
}

#[cfg(test)]
mod tests {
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
}
