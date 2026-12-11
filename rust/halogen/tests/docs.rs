//! Checks Halogen's documentation in `docs/` at the repository's root against the rules of the
//! `writing-halogen-docs` skill. The docs are three sets: the Rust edition (`docs/rust/`), the Go edition
//! (`docs/go/`) and the pages both share (`docs/shared/`). The skill's outline names every page of the Rust
//! edition and of the shared set, and each folder's `meta.json` lists its pages in the
//! outline's order; every page's front matter is whole, its relative links and anchors resolve, its Rust
//! samples compile as doctests of Shop (`rust/examples/shop/src/docs/`) unless they wait on a phase that
//! isn't done, each sample's live preview has its scene, and its prose holds none of the skill's rejected
//! words. The Go edition mirrors the Rust one: the same slugs, sidebar order and H2 and H3 anchors, with
//! every Rust page it lacks in `docs/go/known-missing.json` unless the outline marks the page as the Rust
//! edition's alone; its samples are regions of Go Shop (`go/examples/shop`) that it includes under the IDs
//! of its Rust page's samples. Shared pages hold no Rust or Go.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn repository() -> PathBuf {
    crate_dir().join("../..").canonicalize().unwrap()
}

fn docs_dir() -> PathBuf {
    repository().join("docs")
}

/// The Rust edition's pages, `docs/rust/`.
fn rust_dir() -> PathBuf {
    docs_dir().join("rust")
}

/// The Go edition's pages, `docs/go/`: the Rust pages whose Go counterpart is written.
fn go_dir() -> PathBuf {
    docs_dir().join("go")
}

/// The pages both editions share, `docs/shared/`.
fn shared_dir() -> PathBuf {
    docs_dir().join("shared")
}

/// Go Shop, `go/examples/shop`, whose files hold the Go edition's samples.
fn go_shop_dir() -> PathBuf {
    repository().join("go/examples/shop")
}

fn skill_dir() -> PathBuf {
    repository().join(".agents/skills/writing-halogen-docs")
}

fn relative(path: &Path) -> String {
    path.strip_prefix(repository()).unwrap_or(path).display().to_string()
}

/// The folders of the three sets, their roots included, and the Markdown pages in them, each sorted.
fn tree() -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut folders, mut pages) = (vec![rust_dir(), go_dir(), shared_dir()], Vec::new());
    let mut index = 0;
    while index < folders.len() {
        for entry in fs::read_dir(&folders[index]).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "md") {
                pages.push(path);
            }
        }
        index += 1;
    }
    folders.sort();
    pages.sort();
    (folders, pages)
}

fn pages() -> Vec<PathBuf> {
    tree().1
}

/// The pages under `dir`, by their path in it without `.md`, as `forms/text-input`.
fn pages_in(dir: &Path) -> BTreeMap<String, PathBuf> {
    pages()
        .into_iter()
        .filter_map(|page| {
            let name = page.strip_prefix(dir).ok()?.with_extension("");
            Some((name.to_string_lossy().replace('\\', "/"), page))
        })
        .collect()
}

/// A fenced code block: the line its fence opens on, from 1, and its info string.
struct Fence {
    line: usize,
    info: String,
}

/// The lines of `markdown` outside its fenced code blocks, with their numbers, and its fences. A fence
/// closes on a line of at least as many of its backticks or tildes, so a block can show another block.
fn split_fences(markdown: &str) -> (Vec<(usize, &str)>, Vec<Fence>) {
    let (mut text, mut fences) = (Vec::new(), Vec::new());
    let mut open: Option<(char, usize)> = None;
    for (number, line) in markdown.lines().enumerate() {
        let trimmed = line.trim_start();
        let marker = trimmed.chars().next().filter(|char| matches!(char, '`' | '~'));
        let run = marker.map_or(0, |marker| trimmed.chars().take_while(|char| *char == marker).count());
        match open {
            Some((char, length)) => {
                if marker == Some(char) && run >= length && trimmed.trim_end().len() == run {
                    open = None;
                }
            }
            None if run >= 3 => {
                let marker = marker.unwrap();
                open = Some((marker, run));
                fences.push(Fence {
                    line: number + 1,
                    info: trimmed[run..].trim().to_owned(),
                });
            }
            None => text.push((number + 1, line)),
        }
    }
    (text, fences)
}

/// `line` without its inline code spans, where a link or a word is code, not prose.
fn without_code_spans(line: &str) -> String {
    let mut text = String::new();
    let mut in_code = false;
    for char in line.chars() {
        if char == '`' {
            in_code = !in_code;
        } else if !in_code {
            text.push(char);
        }
    }
    text
}

/// The text of `markdown` outside its fenced code blocks and inline code spans, where a link is prose.
fn prose(markdown: &str) -> String {
    split_fences(markdown)
        .0
        .into_iter()
        .map(|(_, line)| without_code_spans(line) + "\n")
        .collect()
}

/// A link of the prose: its target and whether it is an image's.
struct Link {
    target: String,
    image: bool,
}

/// The inline links `[text](target)`, images `![alt](target)` and reference definitions `[id]: target`
/// of `markdown`.
fn links(markdown: &str) -> Vec<Link> {
    let text = prose(markdown);
    let mut links: Vec<Link> = text
        .match_indices("](")
        .filter_map(|(at, _)| {
            let rest = &text[at + 2..];
            let target = rest.find(')').map(|end| rest[..end].trim().to_owned())?;
            let image = text[..at]
                .rfind('[')
                .is_some_and(|open| open > 0 && text.as_bytes()[open - 1] == b'!');
            Some(Link { target, image })
        })
        .collect();
    links.extend(text.lines().filter_map(|line| {
        let line = line.trim_start();
        let (label, target) = line.strip_prefix('[')?.split_once("]: ")?;
        (!label.contains(']')).then(|| Link {
            target: target.trim().to_owned(),
            image: false,
        })
    }));
    links
}

/// The anchor GitHub derives from a heading's text: lowercase, without punctuation, spaces as hyphens.
fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter(|char| char.is_alphanumeric() || matches!(char, ' ' | '-' | '_'))
        .map(|char| if char == ' ' { '-' } else { char })
        .collect()
}

/// `markdown`'s headings in order, each as its level and its anchor: a custom ID written as
/// `## Heading [#id]`, or the heading's slug, with `-1`, `-2`… after a repeat.
fn headings(markdown: &str) -> Vec<(usize, String)> {
    let mut seen = BTreeMap::<String, usize>::new();
    let mut headings = Vec::new();
    for (_, line) in split_fences(markdown).0 {
        if !line.starts_with('#') {
            continue;
        }
        let level = line.chars().take_while(|char| *char == '#').count();
        let heading = line.trim_start_matches('#').trim();
        if let Some((_, id)) = heading.strip_suffix(']').and_then(|heading| heading.rsplit_once(" [#")) {
            headings.push((level, id.to_owned()));
            continue;
        }
        let base = slug(heading);
        let count = seen.entry(base.clone()).or_default();
        let anchor = match *count {
            0 => base.clone(),
            count => format!("{base}-{count}"),
        };
        headings.push((level, anchor));
        *count += 1;
    }
    headings
}

/// The anchors of `markdown`'s headings.
fn anchors(markdown: &str) -> BTreeSet<String> {
    headings(markdown).into_iter().map(|(_, anchor)| anchor).collect()
}

/// Every link of the file at `path` that doesn't resolve, as `path: target`. A relative link must stay
/// inside `root`, and a link to an absolute path is refused when `relative_only`.
fn broken_links(path: &Path, root: &Path, relative_only: bool) -> Vec<String> {
    let markdown = fs::read_to_string(path).unwrap();
    let mut broken = Vec::new();
    for Link { target, image } in links(&markdown) {
        if (image && relative_only)
            || ["https://", "http://", "mailto:"]
                .iter()
                .any(|scheme| target.starts_with(scheme))
        {
            continue;
        }
        let (file, anchor) = target.split_once('#').unwrap_or((&target, ""));
        if relative_only && file.starts_with('/') {
            broken.push(format!(
                "{}: {target} (link to the page's file, relatively)",
                relative(path)
            ));
            continue;
        }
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
            broken.push(format!("{}: {target}", relative(path)));
        }
    }
    broken
}

/// A page's front matter, as its keys and their one-line values, and the page's body after it.
fn front_matter(markdown: &str) -> Option<(BTreeMap<String, String>, &str)> {
    let rest = markdown.strip_prefix("---\n")?;
    let end = rest
        .find("\n---\n")
        .map(|end| (end, end + 5))
        .or_else(|| rest.strip_suffix("\n---").map(|matter| (matter.len(), rest.len())))?;
    let keys = rest[..end.0]
        .lines()
        .filter(|line| !line.starts_with([' ', '-', '#']))
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| (key.trim().to_owned(), value.trim().trim_matches('"').to_owned()))
        .collect();
    Some((keys, &rest[end.1..]))
}

/// A page's front-matter lists, `related` and `prerequisites`, each with its entries.
fn front_matter_lists(markdown: &str) -> BTreeMap<String, Vec<String>> {
    let mut lists = BTreeMap::<String, Vec<String>>::new();
    let matter = markdown
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---"))
        .map_or("", |(matter, _)| matter);
    let mut key = None;
    for line in matter.lines() {
        if let Some(entry) = line.trim_start().strip_prefix("- ") {
            if let Some(key) = &key {
                lists
                    .entry(String::clone(key))
                    .or_default()
                    .push(entry.trim().to_owned());
            }
        } else if !line.starts_with(' ') {
            key = line.split_once(':').map(|(key, _)| key.trim().to_owned());
        }
    }
    lists
}

fn read_page(page: &Path) -> (BTreeMap<String, String>, String) {
    let markdown = fs::read_to_string(page).unwrap();
    let (keys, body) = front_matter(&markdown).unwrap_or_else(|| panic!("{}: no front matter", relative(page)));
    (keys, body.to_owned())
}

/// The phases of `roadmap/README.md`'s Phases table, each with whether its status is `done`. A phase is linked
/// to its spec, `[P55](…)`, or named alone, `P70`, until its spec is written.
fn phases() -> BTreeMap<String, bool> {
    let roadmap = fs::read_to_string(repository().join("roadmap/README.md")).unwrap();
    let table = roadmap.split_once("\n## Phases\n").unwrap().1;
    let table = table.split_once("\n## ").map_or(table, |(table, _)| table);
    table
        .lines()
        .filter_map(|row| {
            let cell = row.strip_prefix("| ")?.split_once(" |")?.0;
            let id = cell
                .strip_prefix('[')
                .map_or(Some(cell), |linked| Some(linked.split_once(']')?.0))?;
            if !id.starts_with('P') || !id[1..].chars().all(|char| char.is_ascii_digit()) {
                return None;
            }
            let status = row.trim_end().trim_end_matches('|').rsplit('|').next()?.trim();
            Some((id.to_owned(), status == "done"))
        })
        .collect()
}

/// The phase IDs of a `roadmap: [P55, P59]` value.
fn roadmap_ids(value: &str) -> Vec<String> {
    value
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|id| id.trim().to_owned())
        .filter(|id| !id.is_empty())
        .collect()
}

/// The types of page, by what the reader comes for.
const PAGE_TYPES: &[&str] = &["tutorial", "how-to", "explanation", "reference"];

/// Whether a `related` or `prerequisites` entry names a page: `shared/glossary` a shared page, and any other
/// entry, as `forms/validation` or the section `forms`, a page of the Rust edition, which holds every page a
/// Go page may name.
fn names_a_page(entry: &str) -> bool {
    let (dir, entry) = match entry.strip_prefix("shared/") {
        Some(entry) => (shared_dir(), entry),
        None if entry == "shared" => (shared_dir(), "index"),
        None => (rust_dir(), entry),
    };
    dir.join(format!("{entry}.md")).is_file() || dir.join(entry).join("index.md").is_file()
}

/// The keys of a page's front matter. A sample's live preview is asked for in its fence.
const FRONT_MATTER_KEYS: &[&str] = &[
    "title",
    "description",
    "type",
    "related",
    "prerequisites",
    "filament",
    "roadmap",
];

/// The rustdoc attributes a Rust sample of the docs may carry.
const RUST_ATTRIBUTES: &[&str] = &[
    "rust",
    "standalone_crate",
    "test_harness",
    "no_run",
    "ignore",
    "compile_fail",
    "should_panic",
];

#[test]
fn every_folder_lists_its_pages_in_its_meta_json() {
    let (folders, _) = tree();
    let mut problems = Vec::new();
    for folder in &folders {
        let meta_path = folder.join("meta.json");
        let Ok(meta) = fs::read_to_string(&meta_path) else {
            problems.push(format!("{}: no meta.json", relative(folder)));
            continue;
        };
        let meta: serde_json::Value = serde_json::from_str(&meta).unwrap();
        if !meta["title"].is_string() {
            problems.push(format!("{}: no title", relative(&meta_path)));
        }
        let listed: Vec<&str> = meta["pages"]
            .as_array()
            .map(|pages| pages.iter().filter_map(serde_json::Value::as_str).collect())
            .unwrap_or_default();
        let mut seen = BTreeSet::new();
        for item in &listed {
            let separator = item.len() > 6 && item.starts_with("---") && item.ends_with("---");
            if separator {
                continue;
            }
            if !seen.insert(*item) {
                problems.push(format!("{}: `{item}` twice", relative(&meta_path)));
            }
            let exists = folder.join(format!("{item}.md")).is_file() || folder.join(item).join("meta.json").is_file();
            if !exists || item.contains(['/', '.', '[', '!']) {
                problems.push(format!("{}: `{item}` is no page or folder here", relative(&meta_path)));
            }
        }
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let page = path.extension().is_some_and(|extension| extension == "md");
            if (page || path.is_dir()) && !listed.contains(&name.as_str()) {
                problems.push(format!("{}: list `{name}` in its meta.json", relative(&path)));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn every_page_has_its_front_matter() {
    let problems: Vec<_> = pages()
        .iter()
        .flat_map(|page| {
            let (keys, body) = read_page(page);
            let mut problems = Vec::new();
            if keys.get("title").is_none_or(String::is_empty) {
                problems.push(format!("{}: no title", relative(page)));
            }
            if !keys.get("type").is_some_and(|kind| PAGE_TYPES.contains(&kind.as_str())) {
                problems.push(format!(
                    "{}: type is tutorial, how-to, explanation or reference",
                    relative(page)
                ));
            }
            for (key, entries) in front_matter_lists(&fs::read_to_string(page).unwrap()) {
                for entry in entries.iter().filter(|entry| !names_a_page(entry)) {
                    problems.push(format!("{}: `{key}` names `{entry}`, which is no page", relative(page)));
                }
            }
            if body.trim().is_empty() {
                problems.push(format!("{}: write the page body", relative(page)));
            }
            if keys.get("description").is_none_or(String::is_empty) {
                problems.push(format!("{}: no description", relative(page)));
            }
            for key in keys.keys().filter(|key| !FRONT_MATTER_KEYS.contains(&key.as_str())) {
                problems.push(format!("{}: the skill's front matter has no `{key}`", relative(page)));
            }
            problems
        })
        .collect();
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The keys a fence's attribute block may hold: the file a sample is, and the alt text of the live
/// preview that the site draws under it.
const FENCE_KEYS: &[&str] = &["title", "preview"];

/// The keys and values of a fence's attribute block, `{title="src/app.rs" preview="…"}`, or `None` when it
/// isn't one. rustdoc reads the block and skips its keys, but drops the sample unseen on a value that
/// holds a quote, escaped or not.
fn fence_attributes(meta: &str) -> Option<Vec<(&str, &str)>> {
    let block = meta.strip_prefix('{')?.strip_suffix('}')?;
    let parts: Vec<&str> = block.split('"').collect();
    if parts.len().is_multiple_of(2) || !parts.last()?.trim().is_empty() {
        return None;
    }
    parts[..parts.len() - 1]
        .chunks(2)
        .map(|pair| {
            let key = pair[0].trim().strip_suffix('=')?;
            (!key.is_empty() && !key.contains(char::is_whitespace) && !pair[1].contains('\\')).then_some((key, pair[1]))
        })
        .collect()
}

/// A sample's `preview` is the alt text of the live preview that the site draws under it, from the scene
/// that `rust/examples/shop/tests/docs_previews.rs` writes as `<page>/<n>.json`, `n` the sample's place among
/// its page's fences. Only a compiled `rust,standalone_crate` sample of the Rust edition's form, layout,
/// list, infolist, action, widget, resource or notification pages has one.
#[test]
fn every_preview_has_its_scene() {
    let mut problems = Vec::new();
    for page in pages() {
        let markdown = fs::read_to_string(&page).unwrap();
        let name = page.strip_prefix(rust_dir()).unwrap_or(&page).with_extension("");
        let section = page
            .starts_with(rust_dir())
            .then(|| name.iter().next().and_then(|section| section.to_str()))
            .flatten();
        for (index, fence) in split_fences(&markdown).1.iter().enumerate() {
            let (language, meta) = fence.info.split_once(char::is_whitespace).unwrap_or((&fence.info, ""));
            let Some(alt) = fence_attributes(meta.trim())
                .and_then(|attributes| attributes.into_iter().find(|(key, _)| *key == "preview"))
                .map(|(_, alt)| alt)
            else {
                continue;
            };
            let at = format!("{}:{}", relative(&page), fence.line);
            let attributes: Vec<&str> = language.split(',').collect();
            let scene = repository()
                .join("rust/examples/shop/previews")
                .join(&name)
                .join(format!("{}.json", index + 1));
            if alt.trim().is_empty() {
                problems.push(format!("{at}: describe what the preview shows in `preview`"));
            } else if attributes[0] != "rust"
                || !attributes.contains(&"standalone_crate")
                || attributes.contains(&"compile_fail")
            {
                problems.push(format!(
                    "{at}: only a compiled `rust,standalone_crate` sample has a preview"
                ));
            } else if !matches!(
                section,
                Some(
                    "forms"
                        | "layouts"
                        | "tables"
                        | "infolists"
                        | "actions"
                        | "widgets"
                        | "resources"
                        | "notifications"
                )
            ) {
                problems.push(format!(
                    "{at}: only the Rust edition's form, layout, list, infolist, action, widget, resource and \
                     notification pages have previews"
                ));
            } else if !scene.is_file() {
                problems.push(format!("{at}: run `cargo test -p halogen-shop --test docs_previews`"));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_links_between_the_pages_resolve() {
    let broken: Vec<_> = pages()
        .iter()
        .flat_map(|page| broken_links(page, &docs_dir(), true))
        .collect();
    assert!(broken.is_empty(), "broken links: {broken:#?}");
}

/// Each Rust sample is a crate of its own: the reader's code (`use crate::models::…`) can't resolve once
/// rustdoc merges samples into one crate. A `title` goes in rustdoc's attribute block, since a bare one
/// makes rustdoc drop the sample unseen, and a fence without a language is Rust to rustdoc.
#[test]
fn every_sample_is_fenced_for_rustdoc() {
    let mut problems = Vec::new();
    for page in pages() {
        let markdown = fs::read_to_string(&page).unwrap();
        for fence in split_fences(&markdown).1 {
            let at = format!("{}:{}", relative(&page), fence.line);
            let (language, meta) = fence.info.split_once(char::is_whitespace).unwrap_or((&fence.info, ""));
            let meta = meta.trim();
            if language.is_empty() {
                problems.push(format!("{at}: name the block's language, as `text`"));
                continue;
            }
            let keys: Option<Vec<&str>> = match meta {
                "" => Some(Vec::new()),
                _ => fence_attributes(meta).map(|attributes| attributes.into_iter().map(|(key, _)| key).collect()),
            };
            let known = keys.as_ref().is_some_and(|keys| {
                keys.iter().all(|key| FENCE_KEYS.contains(key))
                    && keys.iter().collect::<BTreeSet<_>>().len() == keys.len()
            });
            if !known {
                problems.push(format!(
                    "{at}: write the attributes as {{title=\"path\" preview=\"alt text\"}}, each once and \
                     without quotes inside, and nothing else after the language"
                ));
            }
            let attributes: Vec<&str> = language.split(',').collect();
            if attributes[0] != "rust" {
                continue;
            }
            if let Some(unknown) = attributes.iter().find(|attribute| !RUST_ATTRIBUTES.contains(attribute)) {
                problems.push(format!("{at}: `{unknown}` isn't a rustdoc attribute"));
            }
            if !attributes
                .iter()
                .any(|attribute| matches!(*attribute, "standalone_crate" | "test_harness" | "ignore"))
            {
                problems.push(format!(
                    "{at}: mark it `rust,standalone_crate` (or `rust,no_run,test_harness`)"
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The upgrade guides of the releases before the newest, `upgrade/0-2` beside the newest `upgrade/0-3`.
/// A guide's samples are the code of the releases it leads from and to, which the crate stops compiling
/// once the next release moves the API on, so only the newest guide compiles its samples.
fn historic_upgrade_guides() -> Vec<PathBuf> {
    let version = |name: &str| -> Option<Vec<u32>> { name.split('-').map(|part| part.parse().ok()).collect() };
    let mut guides: Vec<(Vec<u32>, PathBuf)> = pages_in(&rust_dir())
        .into_iter()
        .filter_map(|(name, page)| Some((version(name.strip_prefix("upgrade/")?)?, page)))
        .collect();
    guides.sort();
    guides.pop();
    guides.into_iter().map(|(_, page)| page).collect()
}

/// A historic upgrade guide shows its samples as they were written, each `rust,ignore`, with no
/// `roadmap`, since no phase brings them back.
#[test]
fn a_historic_upgrade_guide_ignores_its_samples() {
    let mut problems = Vec::new();
    for page in historic_upgrade_guides() {
        let (keys, body) = read_page(&page);
        if keys.contains_key("roadmap") {
            problems.push(format!("{}: a historic upgrade guide has no roadmap", relative(&page)));
        }
        for fence in split_fences(&body).1 {
            let rust = fence.info.split([',', ' ']).next() == Some("rust");
            if rust && !fence.info.split([',', ' ']).any(|attr| attr == "ignore") {
                problems.push(format!(
                    "{}:{}: a historic upgrade guide's sample is `rust,ignore`",
                    relative(&page),
                    fence.line
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// A sample of an API that isn't built yet is `rust,ignore`, on a page whose `roadmap` names the phases
/// it waits on. Once they're done, the samples compile and the mark goes. A historic upgrade guide
/// ignores its samples by its own rule.
#[test]
fn only_samples_of_phases_not_done_are_ignored() {
    let phases = phases();
    let historic = historic_upgrade_guides();
    let mut problems = Vec::new();
    for page in pages().into_iter().filter(|page| !historic.contains(page)) {
        let (keys, body) = read_page(&page);
        let ids = keys.get("roadmap").map(|value| roadmap_ids(value)).unwrap_or_default();
        for id in &ids {
            if !phases.contains_key(id) {
                problems.push(format!("{}: `{id}` is no phase of roadmap/README.md", relative(&page)));
            }
        }
        let waiting = ids.iter().any(|id| phases.get(id) == Some(&false));
        if !ids.is_empty() && !waiting {
            problems.push(format!(
                "{}: every phase of its roadmap {ids:?} is done: compile its samples and drop the roadmap",
                relative(&page)
            ));
        }
        let ignored = split_fences(&body)
            .1
            .iter()
            .any(|fence| fence.info.starts_with("rust") && fence.info.split([',', ' ']).any(|attr| attr == "ignore"));
        if ignored && !waiting {
            problems.push(format!(
                "{}: an ignored sample needs a roadmap of phases that aren't done",
                relative(&page)
            ));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The words and phrases of the skill's "Words the docs test rejects".
fn rejected_words() -> Vec<String> {
    let skill = fs::read_to_string(repository().join(".agents/skills/writing-halogen-docs/SKILL.md")).unwrap();
    let section = skill.split_once("### Words the docs test rejects").unwrap().1;
    let block = section
        .split_once("```text\n")
        .unwrap()
        .1
        .split_once("\n```")
        .unwrap()
        .0;
    block
        .lines()
        .map(|word| word.trim().to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

fn is_word_char(char: char) -> bool {
    char.is_alphanumeric() || matches!(char, '_' | '-' | '\'')
}

/// Whether `text` holds `phrase` as a whole word or phrase.
fn holds(text: &str, phrase: &str) -> bool {
    text.match_indices(phrase).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + phrase.len()..].chars().next();
        let bounded_before = !phrase.starts_with(is_word_char) || !before.is_some_and(is_word_char);
        let bounded_after = !phrase.ends_with(is_word_char) || !after.is_some_and(is_word_char);
        bounded_before && bounded_after
    })
}

#[test]
fn no_page_uses_a_rejected_word() {
    let words = rejected_words();
    let mut problems = Vec::new();
    for page in pages() {
        let (keys, body) = read_page(&page);
        let matter = ["title", "description"]
            .iter()
            .filter_map(|key| keys.get(*key))
            .cloned();
        let alts = split_fences(&body).1.into_iter().filter_map(|fence| {
            let meta = fence.info.split_once(char::is_whitespace)?.1.trim().to_owned();
            let attributes = fence_attributes(&meta)?;
            attributes
                .into_iter()
                .find(|(key, _)| *key == "preview")
                .map(|(_, alt)| alt.to_owned())
        });
        let mut text = matter.chain(alts).collect::<Vec<_>>().join("\n") + "\n" + &prose(&body);
        // Link targets and HTML comments aren't prose.
        while let Some(start) = text.find("](") {
            let end = text[start..].find(')').map_or(text.len(), |end| start + end + 1);
            text.replace_range(start..end, "]");
        }
        while let Some(start) = text.find("<!--") {
            let end = text[start..].find("-->").map_or(text.len(), |end| start + end + 3);
            text.replace_range(start..end, "");
        }
        let text = text.to_lowercase().replace('\u{2019}', "'");
        let found: Vec<_> = words.iter().filter(|word| holds(&text, word)).collect();
        if !found.is_empty() {
            problems.push(format!("{}: {found:?}", relative(&page)));
        }
    }
    assert!(problems.is_empty(), "the skill rejects these words: {problems:#?}");
}

/// Each page of the Rust edition is attached to Shop, whose doctests compile its samples.
#[test]
fn every_page_compiles_its_samples_in_the_shop() {
    let modules = repository().join("rust/examples/shop/src/docs");
    let attached: BTreeSet<String> = fs::read_dir(&modules)
        .unwrap()
        .flat_map(|entry| {
            let source = fs::read_to_string(entry.unwrap().path()).unwrap();
            source
                .split('"')
                .skip(1)
                .step_by(2)
                .filter(|literal| literal.starts_with("docs/") && literal.ends_with(".md"))
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    let missing: Vec<_> = pages()
        .iter()
        .filter(|page| page.starts_with(rust_dir()))
        .map(|page| relative(page))
        .filter(|page| !attached.contains(page))
        .collect();
    assert!(
        missing.is_empty(),
        "attach these pages in their section's module of rust/examples/shop/src/docs: {missing:?}"
    );
}

#[test]
fn the_rejected_words_are_found_as_whole_words() {
    assert!(holds("you just add it", "just"));
    assert!(!holds("adjust the column", "just"));
    assert!(!holds("a just-in-time build", "just"));
    assert!(holds("update: the field", "update:"));
    assert!(holds("let's start", "let's"));
}

#[test]
fn anchors_follow_github_and_custom_ids() {
    let anchors =
        anchors("## `max_length`\n## Select::relationship\n## Look\n## Look\n## Export some columns [#export]\n");
    let expected = ["max_length", "selectrelationship", "look", "look-1", "export"];
    assert_eq!(anchors, expected.into_iter().map(str::to_owned).collect());
}

#[test]
fn the_readmes_and_the_coverage_map_links_resolve() {
    let repository = repository();
    let mut broken = broken_links(&crate_dir().join("README.md"), &crate_dir(), false);
    broken.extend(broken_links(&repository.join("README.md"), &repository, false));
    broken.extend(broken_links(
        &repository.join("rust/examples/demo/README.md"),
        &repository,
        false,
    ));
    assert!(broken.is_empty(), "broken links: {broken:#?}");
}

/// Each placed feature links to the documentation that explains it.
#[test]
fn each_row_of_the_coverage_map_links_its_page() {
    let readme = fs::read_to_string(repository().join("rust/examples/demo/README.md")).unwrap();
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
        .filter(|line| !line.contains("](../../../docs/"))
        .map(str::to_owned)
        .collect();
    assert!(unlinked.is_empty(), "link each row to its docs page: {unlinked:#?}");
}

/// A page of the skill's outline: its slug in its section, its type, its sidebar group, empty for the
/// pages listed before the first group, and whether its Go column marks it as the Rust edition's alone.
struct OutlinePage {
    slug: String,
    kind: String,
    group: String,
    rust_only: bool,
}

/// The mark of the outline's Go column for a page that has no Go edition, as a historic upgrade guide.
const RUST_ONLY: &str = "Rust only";

/// A section of the outline: its folder, its sidebar title, the band of the edition's sidebar it sits in,
/// and its pages in order.
struct OutlineSection {
    folder: String,
    title: String,
    band: String,
    pages: Vec<OutlinePage>,
}

impl OutlineSection {
    /// The section's folder in the set it belongs to: `docs/shared/`, or the edition's `<folder>/`.
    fn dir(&self, edition: &Path) -> PathBuf {
        if self.folder == "shared" {
            shared_dir()
        } else {
            edition.join(&self.folder)
        }
    }

    /// The `pages` of the section's `meta.json`, with only the pages that `written` holds: the pages
    /// before the first group, then each group as a separator and its pages, a group with none left out.
    fn sidebar(&self, written: impl Fn(&str) -> bool) -> Vec<String> {
        let mut pages: Vec<String> = self
            .pages
            .iter()
            .filter(|page| page.group.is_empty() && written(&page.slug))
            .map(|page| page.slug.clone())
            .collect();
        let mut groups: Vec<&str> = Vec::new();
        for page in self.pages.iter().filter(|page| !page.group.is_empty()) {
            if !groups.contains(&page.group.as_str()) {
                groups.push(&page.group);
            }
        }
        for group in groups {
            let members: Vec<String> = self
                .pages
                .iter()
                .filter(|page| page.group == group && written(&page.slug))
                .map(|page| page.slug.clone())
                .collect();
            if !members.is_empty() {
                pages.push(format!("---{group}---"));
                pages.extend(members);
            }
        }
        pages
    }
}

/// The sections of the skill's `outline.md`. A band is a `## Band` heading, a section a `### Title ·
/// \`folder\`` heading under it, and a page a row of the section's table, `| \`slug\` | Title | type |
/// Group | Go | … |`; any other `##` heading ends the bands' part.
fn outline() -> Vec<OutlineSection> {
    let outline = fs::read_to_string(skill_dir().join("outline.md")).unwrap();
    let (mut sections, mut band, mut in_section) = (Vec::<OutlineSection>::new(), String::new(), false);
    for (_, line) in split_fences(&outline).0 {
        if let Some(heading) = line.strip_prefix("## ") {
            band = heading.trim().to_owned();
            in_section = false;
        } else if let Some(heading) = line.strip_prefix("### ") {
            in_section = false;
            if let Some((title, folder)) = heading.rsplit_once(" · `") {
                sections.push(OutlineSection {
                    folder: folder.trim_end_matches('`').to_owned(),
                    title: title.trim().to_owned(),
                    band: band.clone(),
                    pages: Vec::new(),
                });
                in_section = true;
            }
        } else if in_section && line.starts_with("| `") {
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            sections.last_mut().unwrap().pages.push(OutlinePage {
                slug: cells[0].trim_matches('`').to_owned(),
                kind: cells[2].to_owned(),
                group: cells[3].to_owned(),
                rust_only: cells[4] == RUST_ONLY,
            });
        }
    }
    sections
}

fn meta_json(folder: &Path) -> (String, Vec<String>) {
    let meta = fs::read_to_string(folder.join("meta.json")).unwrap_or_default();
    let meta: serde_json::Value = serde_json::from_str(&meta).unwrap_or_default();
    let pages = meta["pages"]
        .as_array()
        .map(|pages| {
            pages
                .iter()
                .filter_map(|page| page.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    (meta["title"].as_str().unwrap_or_default().to_owned(), pages)
}

/// The `pages` of an edition's own `meta.json`: each band as a separator and its sections that the edition
/// has, a band with none left out. The shared section isn't the edition's: the site lists it in both.
fn edition_sidebar(sections: &[OutlineSection], has: impl Fn(&OutlineSection) -> bool) -> Vec<String> {
    let mut pages = Vec::new();
    let mut band = "";
    for section in sections
        .iter()
        .filter(|section| section.folder != "shared" && has(section))
    {
        if section.band != band {
            band = &section.band;
            pages.push(format!("---{band}---"));
        }
        pages.push(section.folder.clone());
    }
    pages
}

/// The Rust edition and the shared set are the outline's pages: each page is written, each `meta.json`
/// lists them in the outline's order and groups, and each page's type is the outline's.
#[test]
fn the_outline_the_pages_and_the_sidebars_agree() {
    let sections = outline();
    let mut problems = Vec::new();
    for section in &sections {
        let dir = section.dir(&rust_dir());
        for page in &section.pages {
            let name = format!("{}/{}", section.folder, page.slug);
            let file = dir.join(format!("{}.md", page.slug));
            if !file.is_file() {
                problems.push(format!("outline.md: write `{name}`"));
            }
            if file.is_file() && read_page(&file).0.get("type") != Some(&page.kind) {
                problems.push(format!("{}: its type is the outline's, {}", relative(&file), page.kind));
            }
        }
        let (title, listed) = meta_json(&dir);
        if title != section.title {
            problems.push(format!(
                "{}: title it `{}`, as the outline does",
                relative(&dir),
                section.title
            ));
        }
        let expected = section.sidebar(|slug| dir.join(format!("{slug}.md")).is_file());
        if listed != expected {
            problems.push(format!("{}/meta.json: list {expected:?}", relative(&dir)));
        }
    }
    let (title, listed) = meta_json(&rust_dir());
    let expected = edition_sidebar(&sections, |_| true);
    if title != "Rust" || listed != expected {
        problems.push(format!("docs/rust/meta.json: title it `Rust` and list {expected:?}"));
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// A page of the Go edition that isn't written yet, with the phase that will write it.
#[derive(serde::Deserialize)]
struct KnownMissing {
    page: String,
    phase: String,
}

/// Go's pages are Rust's: the same slugs in the same sections and sidebar order, each of the outline's
/// type. Every Rust page without its Go page is in `docs/go/known-missing.json` with a phase that isn't
/// done, which lists no other page, unless the outline's Go column marks it as the Rust edition's alone,
/// which no Go page and no entry names.
#[test]
fn go_pages_mirror_rust_pages() {
    let sections = outline();
    let mut problems = Vec::new();
    let go_pages = pages_in(&go_dir());
    let rust_pages = pages_in(&rust_dir());
    let rust_only: BTreeSet<String> = sections
        .iter()
        .filter(|section| section.folder != "shared")
        .flat_map(|section| {
            section
                .pages
                .iter()
                .filter(|page| page.rust_only)
                .map(|page| format!("{}/{}", section.folder, page.slug))
        })
        .collect();
    for (name, page) in &go_pages {
        if !rust_pages.contains_key(name) {
            problems.push(format!("{}: the Rust edition has no `{name}`", relative(page)));
        }
        if rust_only.contains(name) {
            problems.push(format!(
                "{}: the outline marks `{name}` as the Rust edition's alone",
                relative(page)
            ));
        }
    }
    for section in sections.iter().filter(|section| section.folder != "shared") {
        let dir = section.dir(&go_dir());
        if !dir.is_dir() {
            continue;
        }
        let expected = section.sidebar(|slug| dir.join(format!("{slug}.md")).is_file());
        if meta_json(&dir) != (section.title.clone(), expected.clone()) {
            problems.push(format!(
                "{}/meta.json: title it `{}` and list {expected:?}",
                relative(&dir),
                section.title
            ));
        }
        for page in &section.pages {
            let file = dir.join(format!("{}.md", page.slug));
            if file.is_file() && read_page(&file).0.get("type") != Some(&page.kind) {
                problems.push(format!("{}: its type is the outline's, {}", relative(&file), page.kind));
            }
        }
    }
    let (title, listed) = meta_json(&go_dir());
    let expected = edition_sidebar(&sections, |section| section.dir(&go_dir()).is_dir());
    if title != "Go" || listed != expected {
        problems.push(format!("docs/go/meta.json: title it `Go` and list {expected:?}"));
    }

    let known: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(go_dir().join("known-missing.json")).unwrap()).unwrap();
    let known: Vec<KnownMissing> = serde_json::from_value(known["missing"].clone()).unwrap();
    let phases = phases();
    let mut listed = BTreeSet::new();
    for entry in &known {
        if !listed.insert(entry.page.as_str()) {
            problems.push(format!("known-missing.json: `{}` twice", entry.page));
        }
        if !rust_pages.contains_key(&entry.page) {
            problems.push(format!("known-missing.json: the Rust edition has no `{}`", entry.page));
        }
        if go_pages.contains_key(&entry.page) {
            problems.push(format!(
                "known-missing.json: `{}` is written in Go; take it off",
                entry.page
            ));
        }
        if rust_only.contains(&entry.page) {
            problems.push(format!(
                "known-missing.json: the outline marks `{}` as the Rust edition's alone; take it off",
                entry.page
            ));
        }
        match phases.get(&entry.phase) {
            None => problems.push(format!(
                "known-missing.json: `{}` is no phase of roadmap/README.md",
                entry.phase
            )),
            Some(true) => problems.push(format!(
                "known-missing.json: `{}` waits on {}, which is done: write its Go page",
                entry.page, entry.phase
            )),
            Some(false) => {}
        }
    }
    for name in rust_pages.keys() {
        if !go_pages.contains_key(name) && !listed.contains(name.as_str()) && !rust_only.contains(name) {
            problems.push(format!(
                "known-missing.json: list `{name}` with the phase that writes its Go page"
            ));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// A Go page has its Rust page's H2 and H3 headings, in order, with the same anchors, so that the site's
/// switch between the editions keeps the reader's place.
#[test]
fn go_headings_match_rust_headings() {
    let rust_pages = pages_in(&rust_dir());
    let sections = |page: &Path| -> Vec<(usize, String)> {
        let (_, body) = read_page(page);
        headings(&body)
            .into_iter()
            .filter(|(level, _)| matches!(level, 2 | 3))
            .collect()
    };
    let problems: Vec<_> = pages_in(&go_dir())
        .iter()
        .filter_map(|(name, page)| {
            let rust = rust_pages.get(name)?;
            let (go, rust) = (sections(page), sections(rust));
            (go != rust).then(|| {
                format!(
                    "{}: its H2 and H3 anchors are {rust:?}, as the Rust page's",
                    relative(page)
                )
            })
        })
        .collect();
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The language a fence names, `rust` for `rust,standalone_crate {title="…"}`.
fn fence_language(fence: &Fence) -> &str {
    fence.info.split([',', ' ', '{']).next().unwrap_or_default()
}

/// The IDs of a Rust page's samples, `<page>/<n>`, `n` the sample's place among the page's fenced code
/// blocks from 1, as `rust/examples/shop/build.rs` names a scene.
fn rust_sample_ids(name: &str, markdown: &str) -> Vec<String> {
    split_fences(markdown)
        .1
        .iter()
        .enumerate()
        .filter(|(_, fence)| fence_language(fence) == "rust")
        .map(|(index, _)| format!("{name}/{}", index + 1))
        .collect()
}

/// A Go page's include of a region of Go Shop, `::include[<path>#<id>]{meta='…'}`, Fumadocs' include
/// directive: the line it's on, the path relative to the page, and the region's ID, empty when the
/// directive includes the whole file.
struct Include {
    line: usize,
    path: String,
    region: String,
}

/// The include directives on the lines of a page outside its fenced code blocks. Fumadocs splits the
/// specifier at its last `#`.
fn includes(lines: &[(usize, &str)]) -> Vec<Include> {
    lines
        .iter()
        .filter_map(|(line, text)| {
            let specifier = text.trim().strip_prefix("::include[")?.split_once(']')?.0;
            let (path, region) = specifier.rsplit_once('#').unwrap_or((specifier, ""));
            Some(Include {
                line: *line,
                path: path.to_owned(),
                region: region.to_owned(),
            })
        })
        .collect()
}

/// The IDs of a Go file's regions, each opened by a `//#region <id>` line and closed by `//#endregion <id>`.
fn regions(source: &str) -> BTreeSet<String> {
    let marked = |marker: &str| -> BTreeSet<String> {
        source
            .lines()
            .filter_map(|line| line.trim().strip_prefix(marker))
            .map(|id| id.trim().to_owned())
            .collect()
    };
    let opened = marked("//#region ");
    opened.intersection(&marked("//#endregion ")).cloned().collect()
}

/// The `.go` files under `dir`, at any depth.
fn go_files(dir: &Path) -> Vec<PathBuf> {
    let (mut folders, mut files) = (vec![dir.to_path_buf()], Vec::new());
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "go") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

/// A Go sample is a region of Go Shop that its page includes, never code typed into the page. Each region
/// a Go page includes exists in Go Shop under its ID, and the ID is a Rust sample's of the same page, so
/// the editions' samples line up; every region of Go Shop carries a Rust sample's ID, so a Rust page that
/// renumbers its samples renames the regions too.
#[test]
fn go_samples_are_regions_of_go_shop() {
    let rust_samples: BTreeSet<String> = pages_in(&rust_dir())
        .iter()
        .flat_map(|(name, page)| rust_sample_ids(name, &fs::read_to_string(page).unwrap()))
        .collect();
    let shop = go_shop_dir();
    let mut problems = Vec::new();
    let mut shop_regions = BTreeMap::new();
    for file in go_files(&shop) {
        let found = regions(&fs::read_to_string(&file).unwrap());
        for id in found.iter().filter(|id| !rust_samples.contains(*id)) {
            problems.push(format!(
                "{}: the region `{id}` is no Rust sample's ID: name it after the sample it translates",
                relative(&file)
            ));
        }
        shop_regions.insert(file, found);
    }
    for (name, page) in pages_in(&go_dir()) {
        let markdown = fs::read_to_string(&page).unwrap();
        let (lines, fences) = split_fences(&markdown);
        for fence in fences
            .iter()
            .filter(|fence| matches!(fence_language(fence), "rust" | "go"))
        {
            problems.push(format!(
                "{}:{}: include the sample from Go Shop, `::include[<file>#<id>]`, rather than typing it",
                relative(&page),
                fence.line
            ));
        }
        for include in includes(&lines) {
            let at = format!("{}:{}", relative(&page), include.line);
            let file = page
                .parent()
                .unwrap()
                .join(&include.path)
                .canonicalize()
                .ok()
                .filter(|file| file.starts_with(&shop));
            let Some(file) = file else {
                problems.push(format!("{at}: `{}` is no file of Go Shop", include.path));
                continue;
            };
            if !include.region.starts_with(&format!("{name}/")) || !rust_samples.contains(&include.region) {
                problems.push(format!(
                    "{at}: `{}` is no sample of docs/rust/{name}.md: include a region by its Rust sample's ID",
                    include.region
                ));
            }
            if !shop_regions
                .get(&file)
                .is_some_and(|found| found.contains(&include.region))
            {
                problems.push(format!("{at}: {} has no region `{}`", relative(&file), include.region));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn includes_and_regions_are_read_as_fumadocs_reads_them() {
    let page = "Intro\n::include[../../../go/examples/shop/admin/products.go#getting-started/quickstart/6]{meta='title=\"admin/products.go\"'}\n";
    let lines: Vec<(usize, &str)> = page
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line))
        .collect();
    let found = includes(&lines);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 2);
    assert_eq!(found[0].path, "../../../go/examples/shop/admin/products.go");
    assert_eq!(found[0].region, "getting-started/quickstart/6");

    let source = "//#region forms/select/1\nfunc A() {}\n//#endregion forms/select/1\n\t//#region forms/select/2\n";
    assert_eq!(regions(source), BTreeSet::from(["forms/select/1".to_owned()]));
    assert_eq!(
        rust_sample_ids("forms/select", "```shell\nls\n```\n```rust,ignore\nx\n```\n"),
        ["forms/select/2"]
    );
}

/// A shared page holds no Rust or Go: both editions' readers read it, and a server's code is its edition's.
#[test]
fn shared_pages_hold_no_server_code() {
    let mut problems = Vec::new();
    for page in pages_in(&shared_dir()).values() {
        let markdown = fs::read_to_string(page).unwrap();
        for fence in split_fences(&markdown).1 {
            let language = fence_language(&fence);
            if matches!(language, "rust" | "go") {
                problems.push(format!(
                    "{}:{}: a `{language}` sample belongs on the edition's page",
                    relative(page),
                    fence.line
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}
