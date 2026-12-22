//! The regions that `resources_related` compares, which `resources` leaves to it.

const SECTIONS: [&str; 7] = [
    "resources/exporting/",
    "resources/exports/",
    "resources/lenses/",
    "resources/managing-relationships/",
    "resources/record-pages/",
    "resources/record-stores/",
    "resources/relation-managers/",
];

pub fn owns(region: &str) -> bool {
    SECTIONS.iter().any(|section| region.starts_with(section))
}
