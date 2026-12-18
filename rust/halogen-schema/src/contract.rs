//! Halogen's contract, version 1: the JSON Schema 2020-12 files that describe the wire for every
//! language, which this crate embeds from its copy of the repository's `contract/v1`
//! (`contract/README.md`).
//!
//! The files refer to each other by their names, such as `./records.schema.json#/$defs/RecordKey`,
//! so a validator registers each one under [`BASE`] joined with its name, and a definition is
//! referenced as `{BASE}pages.schema.json#/$defs/ResourcesIndexProps`.

/// The URI that the contract's files are registered under, which names them and fetches nothing.
pub const BASE: &str = "https://halogenhq.dev/contract/v1/";

/// Each file of the contract, by its name, with its JSON.
pub const FILES: [(&str, &str); 15] = [
    ("api.schema.json", include_str!("../contract/v1/api.schema.json")),
    (
        "assistant.schema.json",
        include_str!("../contract/v1/assistant.schema.json"),
    ),
    (
        "broadcast.schema.json",
        include_str!("../contract/v1/broadcast.schema.json"),
    ),
    (
        "catalog.schema.json",
        include_str!("../contract/v1/catalog.schema.json"),
    ),
    ("errors.schema.json", include_str!("../contract/v1/errors.schema.json")),
    ("flash.schema.json", include_str!("../contract/v1/flash.schema.json")),
    ("icons.schema.json", include_str!("../contract/v1/icons.schema.json")),
    ("pages.schema.json", include_str!("../contract/v1/pages.schema.json")),
    (
        "paginator.schema.json",
        include_str!("../contract/v1/paginator.schema.json"),
    ),
    ("query.schema.json", include_str!("../contract/v1/query.schema.json")),
    (
        "records.schema.json",
        include_str!("../contract/v1/records.schema.json"),
    ),
    ("schema.schema.json", include_str!("../contract/v1/schema.schema.json")),
    (
        "screens.schema.json",
        include_str!("../contract/v1/screens.schema.json"),
    ),
    ("shared.schema.json", include_str!("../contract/v1/shared.schema.json")),
    (
        "uploads.schema.json",
        include_str!("../contract/v1/uploads.schema.json"),
    ),
];

/// The contract's file `name`, such as `pages.schema.json`.
///
/// # Panics
///
/// Panics when the contract has no such file.
pub fn file(name: &str) -> &'static str {
    FILES
        .iter()
        .find(|(file, _)| *file == name)
        .map(|(_, json)| *json)
        .unwrap_or_else(|| panic!("the contract has no `{name}`"))
}
