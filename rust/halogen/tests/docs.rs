//! Checks Halogen's documentation in `docs/` at the repository's root, against the rules of the
//! `writing-halogen-docs` skill: every page is in its folder's `meta.json` and the other way round, its
//! front matter is whole, its relative links and anchors resolve, its Rust samples compile as doctests of
//! Shop (`rust/examples/shop/src/docs/`) unless they wait on a phase that isn't done, each sample's live
//! preview has its scene, and its prose holds none of the skill's rejected words.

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

fn relative(path: &Path) -> String {
    path.strip_prefix(repository()).unwrap_or(path).display().to_string()
}

/// The folders under `docs/`, itself included, and the Markdown pages in them, each sorted.
fn tree() -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut folders, mut pages) = (vec![docs_dir()], Vec::new());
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

/// The anchors of `markdown`'s headings: a custom ID written as `## Heading [#id]`, or the heading's slug,
/// with `-1`, `-2`… after a repeat.
fn anchors(markdown: &str) -> BTreeSet<String> {
    let mut seen = BTreeMap::<String, usize>::new();
    let mut anchors = BTreeSet::new();
    for (_, line) in split_fences(markdown).0 {
        if !line.starts_with('#') {
            continue;
        }
        let heading = line.trim_start_matches('#').trim();
        if let Some((_, id)) = heading.strip_suffix(']').and_then(|heading| heading.rsplit_once(" [#")) {
            anchors.insert(id.to_owned());
            continue;
        }
        let base = slug(heading);
        let count = seen.entry(base.clone()).or_default();
        anchors.insert(match *count {
            0 => base.clone(),
            count => format!("{base}-{count}"),
        });
        *count += 1;
    }
    anchors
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

fn read_page(page: &Path) -> (BTreeMap<String, String>, String) {
    let markdown = fs::read_to_string(page).unwrap();
    let (keys, body) = front_matter(&markdown).unwrap_or_else(|| panic!("{}: no front matter", relative(page)));
    (keys, body.to_owned())
}

/// The phases of `roadmap/README.md`'s Phases table, each with whether its status is `done`.
fn phases() -> BTreeMap<String, bool> {
    let roadmap = fs::read_to_string(repository().join("roadmap/README.md")).unwrap();
    let table = roadmap.split_once("\n## Phases\n").unwrap().1;
    let table = table.split_once("\n## ").map_or(table, |(table, _)| table);
    table
        .lines()
        .filter_map(|row| {
            let id = row.strip_prefix("| [")?.split_once(']')?.0;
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
            if !keys
                .get("type")
                .is_some_and(|kind| ["tutorial", "how-to", "concept", "reference"].contains(&kind.as_str()))
            {
                problems.push(format!(
                    "{}: type is tutorial, how-to, concept or reference",
                    relative(page)
                ));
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
/// its page's fences. Only a compiled `rust,standalone_crate` sample of a form's, a list's, an
/// infolist's, an action's, a widget's, a resource's or a notification's page has one.
#[test]
fn every_preview_has_its_scene() {
    let mut problems = Vec::new();
    for page in pages() {
        let markdown = fs::read_to_string(&page).unwrap();
        let name = page.strip_prefix(docs_dir()).unwrap().with_extension("");
        let section = name.iter().next().and_then(|section| section.to_str());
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
                        | "tables"
                        | "infolists"
                        | "actions"
                        | "dashboards-and-widgets"
                        | "resources"
                        | "notifications"
                )
            ) {
                problems.push(format!(
                    "{at}: only a form's, a list's, an infolist's, an action's, a widget's, a resource's or a \
                     notification's page has a preview"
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

/// A sample of an API that isn't built yet is `rust,ignore`, on a page whose `roadmap` names the phases
/// it waits on. Once they're done, the samples compile and the mark goes.
#[test]
fn only_samples_of_phases_not_done_are_ignored() {
    let phases = phases();
    let mut problems = Vec::new();
    for page in pages() {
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
