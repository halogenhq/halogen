//! Checks the guide in `docs/`: every page compiles its samples as doctests of The Forge
//! (`examples/demo/src/docs.rs`), no Rust sample is ignored, and every link between the pages, and
//! from the READMEs and the reference app's coverage map, resolves to a file and a heading. A link
//! that leaves the crate is absolute, so that the pages and the crate's README work from the
//! published crate too.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn docs_dir() -> PathBuf {
    crate_dir().join("docs")
}

fn demo_dir() -> PathBuf {
    crate_dir().join("../../examples/demo")
}

fn pages() -> Vec<PathBuf> {
    let mut pages: Vec<_> = fs::read_dir(docs_dir())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "md"))
        .collect();
    pages.sort();
    pages
}

fn file_name(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

/// The text of `markdown` outside its fenced code blocks and inline code spans, where a link is prose.
fn prose(markdown: &str) -> String {
    let mut text = String::new();
    let mut fenced = false;
    for line in markdown.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if !fenced {
            let mut in_code = false;
            for char in line.chars() {
                if char == '`' {
                    in_code = !in_code;
                } else if !in_code {
                    text.push(char);
                }
            }
            text.push('\n');
        }
    }
    text
}

/// The targets of the inline links `[text](target)` and reference definitions `[id]: target` of
/// `markdown`.
fn links(markdown: &str) -> Vec<String> {
    let text = prose(markdown);
    let mut links: Vec<String> = text
        .match_indices("](")
        .filter_map(|(at, _)| {
            let rest = &text[at + 2..];
            rest.find(')').map(|end| rest[..end].to_owned())
        })
        .collect();
    links.extend(text.lines().filter_map(|line| {
        let line = line.trim_start();
        let (label, target) = line.strip_prefix('[')?.split_once("]: ")?;
        (!label.contains(']')).then(|| target.trim().to_owned())
    }));
    links
}

/// The anchors of `markdown`'s headings, as GitHub derives them: lowercase, with spaces as hyphens
/// and without other punctuation.
fn anchors(markdown: &str) -> BTreeSet<String> {
    let mut fenced = false;
    markdown
        .lines()
        .filter(|line| {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
            }
            !fenced && line.starts_with('#')
        })
        .map(|heading| {
            heading
                .trim_start_matches('#')
                .trim()
                .to_lowercase()
                .chars()
                .filter(|char| char.is_alphanumeric() || matches!(char, ' ' | '-' | '_'))
                .map(|char| if char == ' ' { '-' } else { char })
                .collect()
        })
        .collect()
}

/// Every link of the file at `path` that doesn't resolve, as `path: target`. A relative link must
/// stay inside `root`.
fn broken_links(path: &Path, root: &Path) -> Vec<String> {
    let markdown = fs::read_to_string(path).unwrap();
    let mut broken = Vec::new();
    for target in links(&markdown) {
        if target.starts_with("https://") || target.starts_with("http://") || target.starts_with("mailto:") {
            continue;
        }
        let (file, anchor) = target.split_once('#').unwrap_or((&target, ""));
        let resolved = match file {
            "" => path.to_path_buf(),
            file => path.parent().unwrap().join(file),
        };
        let found = resolved
            .canonicalize()
            .is_ok_and(|resolved| resolved.starts_with(root.canonicalize().unwrap()));
        let anchored =
            anchor.is_empty() || fs::read_to_string(&resolved).is_ok_and(|target| anchors(&target).contains(anchor));
        if !found || !anchored {
            broken.push(format!("{}: {target}", path.display()));
        }
    }
    broken
}

#[test]
fn every_page_compiles_its_samples_in_the_reference_app() {
    let listed = fs::read_to_string(demo_dir().join("src/docs.rs")).unwrap();
    let missing: Vec<_> = pages()
        .iter()
        .map(|page| file_name(page))
        .filter(|page| !listed.contains(&format!("\"crates/halogen/docs/{page}\"")))
        .collect();
    assert!(
        missing.is_empty(),
        "list these pages in examples/demo/src/docs.rs: {missing:?}"
    );
}

#[test]
fn no_rust_sample_is_ignored() {
    let ignored: Vec<_> = pages()
        .iter()
        .flat_map(|page| {
            let markdown = fs::read_to_string(page).unwrap();
            let name = file_name(page);
            markdown
                .lines()
                .enumerate()
                .filter(|(_, line)| {
                    let info = line.trim_start().trim_start_matches("```");
                    line.trim_start().starts_with("```") && info.starts_with("rust") && info.contains("ignore")
                })
                .map(|(number, _)| format!("{name}:{}", number + 1))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(ignored.is_empty(), "every Rust sample compiles: {ignored:?}");
}

/// A sample is written as code in the reader's own crate (`use crate::models::…`), which can't resolve once rustdoc
/// merges the samples into one crate, and that failed merge costs rustc far longer than the samples themselves.
#[test]
fn every_rust_sample_is_its_own_crate() {
    let merged: Vec<_> = pages()
        .iter()
        .flat_map(|page| {
            let markdown = fs::read_to_string(page).unwrap();
            let name = file_name(page);
            markdown
                .lines()
                .enumerate()
                .filter(|(_, line)| {
                    let info = line.trim_start().trim_start_matches("```");
                    line.trim_start().starts_with("```")
                        && info.starts_with("rust")
                        && !info
                            .split(',')
                            .any(|attr| matches!(attr, "standalone_crate" | "test_harness"))
                })
                .map(|(number, _)| format!("{name}:{}", number + 1))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        merged.is_empty(),
        "mark these samples `rust,standalone_crate` (or `rust,no_run,test_harness`): {merged:?}"
    );
}

#[test]
fn the_links_between_the_pages_resolve() {
    let broken: Vec<_> = pages()
        .iter()
        .flat_map(|page| broken_links(page, &crate_dir()))
        .collect();
    assert!(broken.is_empty(), "broken links: {broken:#?}");
}

#[test]
fn the_readmes_and_the_coverage_map_links_resolve() {
    let repository = crate_dir().join("../..");
    let mut broken = broken_links(&crate_dir().join("README.md"), &crate_dir());
    broken.extend(broken_links(&repository.join("README.md"), &repository));
    broken.extend(broken_links(&demo_dir().join("README.md"), &repository));
    assert!(broken.is_empty(), "broken links: {broken:#?}");
}

/// Every feature that the reference app places links the page that documents it. The planned
/// phases' features aren't built, so their pages don't exist yet, and the indexes are the app's own
/// schema, not a feature of the panel.
#[test]
fn each_row_of_the_coverage_map_links_its_page() {
    let readme = fs::read_to_string(demo_dir().join("README.md")).unwrap();
    let map = readme
        .split_once("## Coverage map")
        .and_then(|(_, map)| map.split_once("\n## ").map_or(Some(map), |(map, _)| Some(map)))
        .unwrap();
    let mut section = "";
    let unlinked: Vec<_> = map
        .lines()
        .filter(|line| {
            if let Some(heading) = line.strip_prefix("### ") {
                section = heading;
            }
            section != "Planned phases"
                && !section.starts_with("Indexes")
                && line.starts_with('|')
                && !line.starts_with("|---")
                && !line.starts_with("| Feature |")
                && !line.starts_with("| Helpers |")
        })
        .filter(|line| !line.contains("](../../crates/halogen/docs/"))
        .map(str::to_owned)
        .collect();
    assert!(unlinked.is_empty(), "link each row to its docs page: {unlinked:#?}");
}
