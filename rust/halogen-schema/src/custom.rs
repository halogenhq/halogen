//! The names that a host registers beside Halogen's own, an icon's and a color's, which the schema
//! writes as `custom:<name>` so that they never meet a built-in's.

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

/// What a registered name starts with in the schema.
pub(crate) const PREFIX: &str = "custom:";

/// Whether `name` is kebab-case: lowercase ASCII letters and digits, in words joined by single hyphens.
pub(crate) const fn is_kebab_case(name: &str) -> bool {
    let bytes = name.as_bytes();
    if bytes.is_empty() || bytes[0] == b'-' || bytes[bytes.len() - 1] == b'-' {
        return false;
    }
    let mut at = 0;
    while at < bytes.len() {
        let byte = bytes[at];
        if !(byte.is_ascii_lowercase() || byte.is_ascii_digit() || (byte == b'-' && bytes[at - 1] != b'-')) {
            return false;
        }
        at += 1;
    }
    true
}

/// The registered name that `text` carries after its prefix, kept for the life of the program, as a
/// name read from JSON keeps it: each name is kept once, however often it is read.
pub(crate) fn read(text: &str) -> Option<&'static str> {
    let name = text.strip_prefix(PREFIX).filter(|name| is_kebab_case(name))?;
    static NAMES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let mut names = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(name) = names.get(name) {
        return Some(name);
    }
    let name: &'static str = Box::leak(name.into());
    names.insert(name);
    Some(name)
}
