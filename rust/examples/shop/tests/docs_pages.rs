//! Checks `docs/` against the `writing-halogen-docs` skill: the pages, their sidebars and
//! the skill's outline, their front matter, the samples each edition includes from its
//! Shop by region, the frozen samples of roadmap pages and historic upgrade guides, the
//! previews, the links and anchors, and the words the skill rejects. It reads each page
//! as CommonMark, as the site does.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use pulldown_cmark::{
    CodeBlockKind, Event, HeadingLevel, MetadataBlockKind, Options, Parser, Tag, TagEnd,
};
use serde::Deserialize;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap()
}

fn docs_dir() -> PathBuf {
    repository().join("docs")
}

fn rust_dir() -> PathBuf {
    docs_dir().join("rust")
}

fn go_dir() -> PathBuf {
    docs_dir().join("go")
}

fn shared_dir() -> PathBuf {
    docs_dir().join("shared")
}

fn shop_dir() -> PathBuf {
    repository().join("rust/examples/shop")
}

/// The sources of Shop's library and of the docs crates' libraries under `docs/`, which
/// build no tests.
fn libraries() -> Vec<PathBuf> {
    let mut libraries = vec![shop_dir().join("src")];
    for entry in fs::read_dir(shop_dir().join("docs")).unwrap() {
        let source = entry.unwrap().path().join("src");
        if source.is_dir() {
            libraries.push(source);
        }
    }
    libraries.sort();
    libraries
}

fn go_shop_dir() -> PathBuf {
    repository().join("go/examples/shop")
}

fn skill_dir() -> PathBuf {
    repository().join(".agents/skills/writing-halogen-docs")
}

fn relative(path: &Path) -> String {
    path.strip_prefix(repository())
        .unwrap_or(path)
        .display()
        .to_string()
}

/// The files under `dir` at any depth whose extension is `extension`, sorted.
fn files(dir: &Path, extension: &str) -> Vec<PathBuf> {
    let (mut folders, mut found) = (vec![dir.to_path_buf()], Vec::new());
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|found| found == extension) {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// The folders of the three sets, their roots included.
fn folders() -> Vec<PathBuf> {
    let mut folders = vec![rust_dir(), go_dir(), shared_dir()];
    let mut index = 0;
    while index < folders.len() {
        for entry in fs::read_dir(&folders[index]).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            }
        }
        index += 1;
    }
    folders.sort();
    folders
}

/// The pages under `dir`, by their path in it without `.md`, as `forms/text-input`.
fn pages_in(dir: &Path) -> BTreeMap<String, PathBuf> {
    files(dir, "md")
        .into_iter()
        .map(|page| {
            let name = page.strip_prefix(dir).unwrap().with_extension("");
            (name.to_string_lossy().replace('\\', "/"), page)
        })
        .collect()
}

fn all_pages() -> Vec<PathBuf> {
    [rust_dir(), go_dir(), shared_dir()]
        .iter()
        .flat_map(|dir| pages_in(dir).into_values())
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum PageType {
    Tutorial,
    HowTo,
    Explanation,
    Reference,
}

/// A page's front matter, which the site reads.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FrontMatter {
    title: String,
    description: String,
    #[serde(rename = "type")]
    kind: PageType,
    #[serde(default)]
    related: Vec<String>,
    #[serde(default)]
    prerequisites: Vec<String>,
    #[serde(default)]
    filament: Option<String>,
    #[serde(default)]
    roadmap: Vec<String>,
}

/// A fenced code block: the line it opens on, its language, and its text.
struct Fence {
    line: usize,
    language: String,
    body: String,
    /// The `.stderr` of the compile_fail sample that the fence follows, whose error it
    /// quotes.
    quotes: Option<PathBuf>,
}

/// A Fumadocs include directive, `::include[<path>#<region>]{lang="…" meta='title="…"
/// preview="…"'}`, on a paragraph of its own. Fumadocs splits the specifier at its last
/// `#`.
struct Include {
    line: usize,
    path: String,
    region: String,
    /// The directive's attributes, or `None` when they don't parse.
    attributes: Option<BTreeMap<String, String>>,
    /// The `meta` attribute's keys, or `None` when it doesn't parse.
    meta: Option<BTreeMap<String, String>>,
}

impl Include {
    fn parse(line: usize, source: &str) -> Option<Self> {
        let rest = source.lines().next()?.trim().strip_prefix("::include[")?;
        let (specifier, rest) = rest.split_once(']')?;
        let (path, region) = specifier.rsplit_once('#').unwrap_or((specifier, ""));
        let attributes = match rest.trim() {
            "" => Some(BTreeMap::new()),
            block => block
                .strip_prefix('{')
                .and_then(|block| block.strip_suffix('}'))
                .and_then(parse_attributes),
        };
        let meta = match attributes.as_ref().and_then(|found| found.get("meta")) {
            Some(meta) => parse_attributes(meta),
            None => Some(BTreeMap::new()),
        };
        Some(Self {
            line,
            path: path.to_owned(),
            region: region.to_owned(),
            attributes,
            meta,
        })
    }

    /// The file the directive names, resolved from its page.
    fn file(&self, page: &Path) -> Option<PathBuf> {
        page.parent()?.join(&self.path).canonicalize().ok()
    }

    fn lang(&self) -> Option<&str> {
        self.attributes.as_ref()?.get("lang").map(String::as_str)
    }

    fn preview(&self) -> Option<&str> {
        self.meta.as_ref()?.get("preview").map(String::as_str)
    }
}

/// `key="value" key='value'` pairs, each key once, or `None` when the text isn't that.
fn parse_attributes(block: &str) -> Option<BTreeMap<String, String>> {
    let mut found = BTreeMap::new();
    let mut rest = block.trim();
    while !rest.is_empty() {
        let (key, after) = rest.split_once('=')?;
        let quote = after
            .chars()
            .next()
            .filter(|quote| matches!(quote, '"' | '\''))?;
        let (value, tail) = after[1..].split_once(quote)?;
        let key = key.trim();
        if key.is_empty()
            || key.contains(char::is_whitespace)
            || found.insert(key.to_owned(), value.to_owned()).is_some()
        {
            return None;
        }
        rest = tail.trim_start();
    }
    Some(found)
}

/// A link or an image of the prose, by its target.
struct Link {
    target: String,
    image: bool,
}

/// A Markdown file as CommonMark reads it.
struct Page {
    path: PathBuf,
    front_matter: Option<String>,
    headings: Vec<(HeadingLevel, String)>,
    fences: Vec<Fence>,
    includes: Vec<Include>,
    links: Vec<Link>,
    /// The text outside code, HTML and include directives, where the rejected words are
    /// looked for.
    prose: String,
}

impl Page {
    fn read(path: &Path) -> Self {
        Self::parse(path, &fs::read_to_string(path).unwrap())
    }

    /// The page at `path` whose text is `markdown`.
    fn parse(path: &Path, markdown: &str) -> Self {
        let line_of = |offset: usize| markdown[..offset].matches('\n').count() + 1;
        let options = Options::ENABLE_TABLES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
        let mut page = Page {
            path: path.to_path_buf(),
            front_matter: None,
            headings: Vec::new(),
            fences: Vec::new(),
            includes: Vec::new(),
            links: Vec::new(),
            prose: String::new(),
        };
        let (mut matter, mut heading, mut fence) = (
            None::<String>,
            None::<(HeadingLevel, String)>,
            None::<Fence>,
        );
        let (mut in_include, mut quotes) = (false, None::<PathBuf>);
        for (event, range) in Parser::new_ext(markdown, options).into_offset_iter() {
            match event {
                Event::Start(Tag::MetadataBlock(MetadataBlockKind::YamlStyle)) => {
                    matter = Some(String::new())
                }
                Event::End(TagEnd::MetadataBlock(_)) => page.front_matter = matter.take(),
                Event::Start(Tag::Heading { level, .. }) => {
                    heading = Some((level, String::new()))
                }
                Event::End(TagEnd::Heading(_)) => {
                    page.headings.extend(heading.take());
                    page.prose.push('\n');
                }
                Event::Start(Tag::CodeBlock(kind)) => {
                    let language = match kind {
                        CodeBlockKind::Fenced(info) => info
                            .split([',', ' ', '{'])
                            .next()
                            .unwrap_or_default()
                            .to_owned(),
                        CodeBlockKind::Indented => String::new(),
                    };
                    let quotes = if language == "text" {
                        quotes.take()
                    } else {
                        None
                    };
                    fence = Some(Fence {
                        line: line_of(range.start),
                        language,
                        body: String::new(),
                        quotes,
                    });
                }
                Event::End(TagEnd::CodeBlock) => {
                    page.fences.extend(fence.take());
                    quotes = None;
                }
                Event::Start(Tag::Paragraph) => {
                    if let Some(include) =
                        Include::parse(line_of(range.start), &markdown[range])
                    {
                        quotes = (include.lang() == Some("rust,compile_fail"))
                            .then(|| {
                                include
                                    .file(path)
                                    .map(|file| file.with_extension("stderr"))
                            })
                            .flatten();
                        page.includes.push(include);
                        in_include = true;
                    }
                }
                Event::End(TagEnd::Paragraph | TagEnd::Item | TagEnd::TableCell) => {
                    in_include = false;
                    page.prose.push('\n');
                }
                Event::Start(Tag::Link { dest_url, .. }) => page.links.push(Link {
                    target: dest_url.to_string(),
                    image: false,
                }),
                Event::Start(Tag::Image { dest_url, .. }) => page.links.push(Link {
                    target: dest_url.to_string(),
                    image: true,
                }),
                Event::Text(text) => {
                    if let Some(matter) = &mut matter {
                        matter.push_str(&text);
                    } else if let Some(fence) = &mut fence {
                        fence.body.push_str(&text);
                    } else if !in_include {
                        if let Some((_, heading)) = &mut heading {
                            heading.push_str(&text);
                        }
                        page.prose.push_str(&text);
                    }
                }
                Event::Code(code) => {
                    if let Some((_, heading)) = &mut heading {
                        heading.push_str(&code);
                    }
                    page.prose.push(' ');
                }
                Event::SoftBreak | Event::HardBreak => page.prose.push('\n'),
                _ => {}
            }
        }
        page
    }

    fn front_matter(&self) -> Result<FrontMatter, String> {
        let yaml = self.front_matter.as_deref().ok_or("no front matter")?;
        serde_saphyr::from_str(yaml).map_err(|error| error.to_string())
    }

    /// The anchors of the headings in order: a custom ID written as `## Heading [#id]`,
    /// or the heading's slug, with `-1`, `-2`… after a repeat.
    fn anchors(&self) -> Vec<(HeadingLevel, String)> {
        let mut seen = BTreeMap::<String, usize>::new();
        self.headings
            .iter()
            .map(|(level, text)| {
                if let Some((_, id)) = text
                    .trim()
                    .strip_suffix(']')
                    .and_then(|text| text.rsplit_once(" [#"))
                {
                    return (*level, id.to_owned());
                }
                let base = slug(text);
                let count = seen.entry(base.clone()).or_default();
                let anchor = match *count {
                    0 => base.clone(),
                    count => format!("{base}-{count}"),
                };
                *count += 1;
                (*level, anchor)
            })
            .collect()
    }

    fn at(&self, line: usize) -> String {
        format!("{}:{line}", relative(&self.path))
    }
}

/// The anchor GitHub and the site derive from a heading's text: lowercase, without
/// punctuation, spaces as hyphens.
fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter(|char| char.is_alphanumeric() || matches!(char, ' ' | '-' | '_'))
        .map(|char| if char == ' ' { '-' } else { char })
        .collect()
}

fn anchors_of(path: &Path) -> BTreeSet<String> {
    Page::read(path)
        .anchors()
        .into_iter()
        .map(|(_, anchor)| anchor)
        .collect()
}

/// The IDs of a source file's regions, each opened by a `//#region <id>` line and closed
/// by `//#endregion <id>`, as Fumadocs reads them.
fn regions(source: &str) -> BTreeSet<String> {
    let marked = |marker: &str| -> BTreeSet<String> {
        source
            .lines()
            .filter_map(|line| line.trim().strip_prefix(marker))
            .map(|id| id.trim().to_owned())
            .collect()
    };
    marked("//#region ")
        .intersection(&marked("//#endregion "))
        .cloned()
        .collect()
}

/// The regions of every file of Rust Shop, by file.
fn shop_regions() -> BTreeMap<PathBuf, BTreeSet<String>> {
    files(&shop_dir(), "rs")
        .into_iter()
        .filter(|file| !file.starts_with(shop_dir().join("target")))
        .map(|file| {
            let found = regions(&fs::read_to_string(&file).unwrap());
            (file, found)
        })
        .filter(|(_, found)| !found.is_empty())
        .collect()
}

/// The page a region's ID belongs to: `forms/text-input` for `forms/text-input/3`.
fn page_of(region: &str) -> &str {
    region.rsplit_once('/').map_or("", |(page, _)| page)
}

/// The phases of `roadmap/README.md`'s Phases table, each with whether its status is
/// `done`.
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
            if !id.starts_with('P') || !id[1..].chars().all(|char| char.is_ascii_digit())
            {
                return None;
            }
            let status = row
                .trim_end()
                .trim_end_matches('|')
                .rsplit('|')
                .next()?
                .trim();
            Some((id.to_owned(), status == "done"))
        })
        .collect()
}

/// Whether a `related` or `prerequisites` entry names a page: `shared/glossary` a shared
/// page, and any other entry, as `forms/validation` or the section `forms`, a page of the
/// Rust edition.
fn names_a_page(entry: &str) -> bool {
    let (dir, entry) = match entry.strip_prefix("shared/") {
        Some(entry) => (shared_dir(), entry),
        None if entry == "shared" => (shared_dir(), "index"),
        None => (rust_dir(), entry),
    };
    dir.join(format!("{entry}.md")).is_file()
        || dir.join(entry).join("index.md").is_file()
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

fn is_separator(item: &str) -> bool {
    item.len() > 6 && item.starts_with("---") && item.ends_with("---")
}

/// A sidebar's `pages` with only the items `keep` holds, and without a separator left
/// with none after it.
fn filtered(items: &[String], keep: impl Fn(&str) -> bool) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for item in items {
        if is_separator(item) {
            if kept.last().is_some_and(|last| is_separator(last)) {
                kept.pop();
            }
            kept.push(item.clone());
        } else if keep(item) {
            kept.push(item.clone());
        }
    }
    if kept.last().is_some_and(|last| is_separator(last)) {
        kept.pop();
    }
    kept
}

/// A section of the skill's `outline.md`: its band, its sidebar title, its folder, and
/// its pages, each with whether the outline marks it as the Rust edition's alone.
struct OutlineSection {
    band: String,
    title: String,
    folder: String,
    pages: BTreeMap<String, bool>,
}

/// The mark of the outline's Go column for a page that has no Go edition, as a historic
/// upgrade guide.
const RUST_ONLY: &str = "Rust only";

/// The outline's sections: a band is a `## Band` heading, a section a ``### Title ·
/// `folder` `` heading under it, and a page a row of the section's table, `` | `slug` |
/// Go | Purpose | ``.
fn outline() -> Vec<OutlineSection> {
    let outline = fs::read_to_string(skill_dir().join("outline.md")).unwrap();
    let mut sections = Vec::<OutlineSection>::new();
    let (mut band, mut heading, mut code) =
        (String::new(), None::<(HeadingLevel, String)>, String::new());
    let (mut in_section, mut in_head, mut in_cell) = (false, false, false);
    let (mut row, mut cell) = (Vec::<String>::new(), String::new());
    for event in Parser::new_ext(&outline, Options::ENABLE_TABLES) {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                heading = Some((level, String::new()));
                code.clear();
            }
            Event::End(TagEnd::Heading(_)) => {
                let (level, text) = heading.take().unwrap();
                in_section = false;
                let title = text
                    .strip_suffix(code.as_str())
                    .and_then(|title| title.trim_end().strip_suffix('·'));
                if level == HeadingLevel::H2 {
                    band = text.trim().to_owned();
                } else if let Some(title) =
                    title.filter(|_| level == HeadingLevel::H3 && !code.is_empty())
                {
                    sections.push(OutlineSection {
                        band: band.clone(),
                        title: title.trim().to_owned(),
                        folder: code.clone(),
                        pages: BTreeMap::new(),
                    });
                    in_section = true;
                }
            }
            Event::Start(Tag::TableHead) => in_head = true,
            // The head's cells sit in no row of their own.
            Event::End(TagEnd::TableHead) => {
                in_head = false;
                row.clear();
            }
            Event::Start(Tag::TableCell) => in_cell = true,
            Event::End(TagEnd::TableCell) => {
                in_cell = false;
                row.push(std::mem::take(&mut cell));
            }
            Event::End(TagEnd::TableRow) => {
                let cells = std::mem::take(&mut row);
                if in_section && !in_head && cells.len() >= 2 {
                    let section = sections.last_mut().unwrap();
                    section
                        .pages
                        .insert(cells[0].trim().to_owned(), cells[1].trim() == RUST_ONLY);
                }
            }
            Event::Text(text) => match &mut heading {
                Some((_, heading)) => heading.push_str(&text),
                None if in_cell => cell.push_str(&text),
                None => {}
            },
            Event::Code(text) => match &mut heading {
                Some((_, heading)) => {
                    heading.push_str(&text);
                    code = text.to_string();
                }
                None if in_cell => cell.push_str(&text),
                None => {}
            },
            _ => {}
        }
    }
    sections
}

#[test]
fn every_folder_lists_its_pages_in_its_meta_json() {
    let mut problems = Vec::new();
    for folder in folders() {
        let meta_path = folder.join("meta.json");
        let Ok(meta) = fs::read_to_string(&meta_path) else {
            problems.push(format!("{}: no meta.json", relative(&folder)));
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
        for item in listed.iter().filter(|item| !is_separator(item)) {
            if !seen.insert(*item) {
                problems.push(format!("{}: `{item}` twice", relative(&meta_path)));
            }
            let exists = folder.join(format!("{item}.md")).is_file()
                || folder.join(item).join("meta.json").is_file();
            if !exists || item.contains(['/', '.', '[', '!']) {
                problems.push(format!(
                    "{}: `{item}` is no page or folder here",
                    relative(&meta_path)
                ));
            }
        }
        for entry in fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let page = path.extension().is_some_and(|extension| extension == "md");
            if (page || path.is_dir()) && !listed.contains(&name.as_str()) {
                problems.push(format!(
                    "{}: list `{name}` in its meta.json",
                    relative(&path)
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn every_page_has_its_front_matter() {
    let mut problems = Vec::new();
    for path in all_pages() {
        let page = Page::read(&path);
        match page.front_matter() {
            Err(error) => problems.push(format!("{}: {error}", relative(&path))),
            Ok(matter) => {
                if matter.title.trim().is_empty() || matter.description.trim().is_empty()
                {
                    problems.push(format!(
                        "{}: write its title and description",
                        relative(&path)
                    ));
                }
                if matter
                    .filament
                    .as_deref()
                    .is_some_and(|concept| concept.trim().is_empty())
                {
                    problems.push(format!(
                        "{}: name the Filament concept or drop `filament`",
                        relative(&path)
                    ));
                }
                for entry in matter
                    .related
                    .iter()
                    .chain(&matter.prerequisites)
                    .filter(|entry| !names_a_page(entry))
                {
                    problems.push(format!("{}: `{entry}` is no page", relative(&path)));
                }
            }
        }
        if page.prose.trim().is_empty() && page.includes.is_empty() {
            problems.push(format!("{}: write the page body", relative(&path)));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The outline names each section of the editions' sidebar in its band, in
/// `docs/rust/meta.json`'s order and with its folder's title, and each page of the
/// section once.
#[test]
fn the_outline_names_every_section_and_page() {
    let sections = outline();
    let mut problems = Vec::new();
    let mut bands = Vec::new();
    for section in sections.iter().filter(|section| section.folder != "shared") {
        if !bands.contains(&format!("---{}---", section.band)) {
            bands.push(format!("---{}---", section.band));
        }
        bands.push(section.folder.clone());
    }
    let (title, listed) = meta_json(&rust_dir());
    if title != "Rust" || listed != bands {
        problems.push(format!(
            "docs/rust/meta.json: title it `Rust` and list the outline's {bands:?}"
        ));
    }
    let mut outlined = BTreeSet::new();
    for section in &sections {
        let dir = if section.folder == "shared" {
            shared_dir()
        } else {
            rust_dir().join(&section.folder)
        };
        outlined.insert(dir.clone());
        if meta_json(&dir).0 != section.title {
            problems.push(format!(
                "{}/meta.json: title it `{}`, as the outline does",
                relative(&dir),
                section.title
            ));
        }
        let written: BTreeSet<String> = fs::read_dir(&dir)
            .map(|entries| {
                entries
                    .filter_map(|entry| {
                        entry.ok()?.path().file_stem()?.to_str().map(str::to_owned)
                    })
                    .filter(|name| dir.join(format!("{name}.md")).is_file())
                    .collect()
            })
            .unwrap_or_default();
        let named: BTreeSet<String> = section.pages.keys().cloned().collect();
        for page in named.difference(&written) {
            problems.push(format!(
                "outline.md: `{}/{page}` is no page",
                section.folder
            ));
        }
        for page in written.difference(&named) {
            problems.push(format!(
                "outline.md: add `{}/{page}` to its section",
                section.folder
            ));
        }
    }
    for folder in folders()
        .into_iter()
        .filter(|folder| folder.parent() == Some(&rust_dir()))
    {
        if !outlined.contains(&folder) {
            problems.push(format!(
                "outline.md: add the section `{}`",
                relative(&folder)
            ));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[derive(Deserialize)]
struct KnownMissing {
    page: String,
    phase: String,
}

/// Go's pages are Rust's: the same slugs, titles and types, its sidebars Rust's with only
/// the pages it has. Every Rust page without its Go page is in
/// `docs/go/known-missing.json` with a phase that isn't done, unless the outline marks it
/// as the Rust edition's alone.
#[test]
fn go_pages_mirror_rust_pages() {
    let mut problems = Vec::new();
    let go_pages = pages_in(&go_dir());
    let rust_pages = pages_in(&rust_dir());
    let rust_only: BTreeSet<String> = outline()
        .iter()
        .flat_map(|section| {
            section
                .pages
                .iter()
                .filter(|(_, only)| **only)
                .map(|(slug, _)| format!("{}/{slug}", section.folder))
                .collect::<Vec<_>>()
        })
        .collect();
    for (name, page) in &go_pages {
        let Some(rust) = rust_pages.get(name) else {
            problems.push(format!(
                "{}: the Rust edition has no `{name}`",
                relative(page)
            ));
            continue;
        };
        if rust_only.contains(name) {
            problems.push(format!(
                "{}: the outline marks `{name}` as the Rust edition's alone",
                relative(page)
            ));
        }
        if let (Ok(go), Ok(rust)) = (
            Page::read(page).front_matter(),
            Page::read(rust).front_matter(),
        ) && (go.title != rust.title || go.kind != rust.kind)
        {
            problems.push(format!(
                "{}: title it `{}` and type it {:?}, as the Rust page",
                relative(page),
                rust.title,
                rust.kind
            ));
        }
    }
    for folder in folders()
        .into_iter()
        .filter(|folder| folder.starts_with(go_dir()))
    {
        let rust = rust_dir().join(folder.strip_prefix(go_dir()).unwrap());
        let (title, listed) = meta_json(&rust);
        let expected = filtered(&listed, |item| {
            folder.join(format!("{item}.md")).is_file()
                || folder.join(item).join("meta.json").is_file()
        });
        let title = if folder == go_dir() {
            "Go".to_owned()
        } else {
            title
        };
        if meta_json(&folder) != (title.clone(), expected.clone()) {
            problems.push(format!(
                "{}/meta.json: title it `{title}` and list {expected:?}",
                relative(&folder)
            ));
        }
    }

    let known: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(go_dir().join("known-missing.json")).unwrap(),
    )
    .unwrap();
    let known: Vec<KnownMissing> =
        serde_json::from_value(known["missing"].clone()).unwrap();
    let phases = phases();
    let mut listed = BTreeSet::new();
    for entry in &known {
        if !listed.insert(entry.page.as_str()) {
            problems.push(format!("known-missing.json: `{}` twice", entry.page));
        }
        if !rust_pages.contains_key(&entry.page) {
            problems.push(format!(
                "known-missing.json: the Rust edition has no `{}`",
                entry.page
            ));
        }
        if go_pages.contains_key(&entry.page) {
            problems.push(format!(
                "known-missing.json: `{}` is written in Go; take it off",
                entry.page
            ));
        }
        if rust_only.contains(&entry.page) {
            problems.push(format!(
                "known-missing.json: the outline marks `{}` as the Rust edition's alone",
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
        if !go_pages.contains_key(name)
            && !listed.contains(name.as_str())
            && !rust_only.contains(name)
        {
            problems.push(format!(
                "known-missing.json: list `{name}` with the phase that writes its Go page"
            ));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// Each edition's guide to a release, which holds the changes that its own hosts make.
fn is_upgrade_guide(name: &str) -> bool {
    name.strip_prefix("upgrade/")
        .is_some_and(|guide| guide.starts_with(|first: char| first.is_ascii_digit()))
}

/// A Go page has its Rust page's H2 and H3 anchors in order, so the site's switch between
/// the editions keeps the reader's place. An upgrade guide has its edition's changes.
#[test]
fn go_headings_match_rust_headings() {
    let rust_pages = pages_in(&rust_dir());
    let sections = |page: &Path| -> Vec<String> {
        Page::read(page)
            .anchors()
            .into_iter()
            .filter(|(level, _)| matches!(level, HeadingLevel::H2 | HeadingLevel::H3))
            .map(|(_, anchor)| anchor)
            .collect()
    };
    let problems: Vec<_> = pages_in(&go_dir())
        .iter()
        .filter(|(name, _)| !is_upgrade_guide(name))
        .filter_map(|(name, page)| {
            let rust = sections(rust_pages.get(name)?);
            (sections(page) != rust).then(|| {
                format!(
                    "{}: its H2 and H3 anchors are {rust:?}, as the Rust page's",
                    relative(page)
                )
            })
        })
        .collect();
    assert!(problems.is_empty(), "{problems:#?}");
}

/// An edition's sample is a region of its Shop that the page includes, never code typed
/// into the page, and a shared page holds neither edition's code.
#[test]
fn the_pages_include_their_samples() {
    let mut problems = Vec::new();
    for path in all_pages() {
        let page = Page::read(&path);
        for fence in page
            .fences
            .iter()
            .filter(|fence| matches!(fence.language.as_str(), "rust" | "go"))
        {
            problems.push(format!(
                "{}: include the sample from its Shop, `::include[<file>#<region>]`, rather than typing it",
                page.at(fence.line)
            ));
        }
        if path.starts_with(shared_dir()) {
            for include in &page.includes {
                problems.push(format!(
                    "{}: a sample belongs on the edition's page",
                    page.at(include.line)
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The meta keys an include may carry: the file the sample is in the reader's app, and
/// the alt text of the live preview that the site draws under it.
const META_KEYS: &[&str] = &["title", "preview"];

fn is_sample_name(name: &str) -> bool {
    !name.is_empty()
        && name.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|char| char.is_ascii_lowercase() || char.is_ascii_digit())
        })
}

/// A Rust page includes each sample from a file of Shop, by a region under the page's
/// name, `<page>/<n>` or `<page>/<name>`, which the file has. A sample the compiler
/// rejects is a trybuild case of `tests/compile_fail`, which the include marks
/// `lang="rust,compile_fail"`.
#[test]
fn rust_includes_name_regions_of_shop() {
    let shop = shop_dir();
    let found = shop_regions();
    let mut problems = Vec::new();
    for (name, path) in pages_in(&rust_dir()) {
        let page = Page::read(&path);
        for include in &page.includes {
            let at = page.at(include.line);
            let Some(file) = include.file(&path).filter(|file| file.starts_with(&shop))
            else {
                problems.push(format!("{at}: `{}` is no file of Shop", include.path));
                continue;
            };
            let (Some(attributes), Some(meta)) = (&include.attributes, &include.meta)
            else {
                problems.push(format!(
                    "{at}: write the attributes as {{meta='title=\"…\" preview=\"…\"'}}"
                ));
                continue;
            };
            if let Some(key) = attributes
                .keys()
                .find(|key| !matches!(key.as_str(), "lang" | "meta"))
            {
                problems.push(format!(
                    "{at}: an include takes `lang` and `meta`, not `{key}`"
                ));
            }
            if let Some(key) = meta.keys().find(|key| !META_KEYS.contains(&key.as_str()))
            {
                problems.push(format!(
                    "{at}: the meta takes `title` and `preview`, not `{key}`"
                ));
            }
            let rejected = file.starts_with(shop.join("tests/compile_fail"));
            match (include.lang(), rejected) {
                (None, false) | (Some("rust,compile_fail"), true) => {}
                (_, true) => problems.push(format!(
                    "{at}: mark the rejected sample `lang=\"rust,compile_fail\"`"
                )),
                (Some(lang), false) => problems.push(format!(
                    "{at}: `lang=\"{lang}\"` is for a case of tests/compile_fail"
                )),
            }
            if rejected && !file.with_extension("stderr").is_file() {
                problems.push(format!("{at}: run `TRYBUILD=overwrite cargo test -p halogen-shop --test compile_fail`"));
            }
            let sample = include.region.strip_prefix(&format!("{name}/"));
            if !sample.is_some_and(is_sample_name) {
                problems.push(format!(
                    "{at}: name the region `{name}/<n>` or `{name}/<name>`, not `{}`",
                    include.region
                ));
            }
            if !found
                .get(&file)
                .is_some_and(|regions| regions.contains(&include.region))
            {
                problems.push(format!(
                    "{at}: {} has no region `{}`",
                    relative(&file),
                    include.region
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// Each region of Shop is a sample that its page includes.
#[test]
fn every_region_of_shop_is_included_by_its_page() {
    let mut included = BTreeSet::new();
    for path in pages_in(&rust_dir()).values() {
        let page = Page::read(path);
        included.extend(
            page.includes.iter().filter_map(|include| {
                Some((include.file(path)?, include.region.clone()))
            }),
        );
    }
    let mut problems = Vec::new();
    for (file, regions) in shop_regions() {
        for region in regions {
            if !included.contains(&(file.clone(), region.clone())) {
                problems.push(format!(
                    "{}: docs/rust/{}.md includes no region `{region}` of this file",
                    relative(&file),
                    page_of(&region)
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// A test that a page shows runs: the libraries build no tests, so a region that holds
/// one is a file of an integration target under a crate's `tests/`.
#[test]
fn every_test_sample_is_in_a_test_target() {
    let mut problems = Vec::new();
    for file in libraries().iter().flat_map(|library| files(library, "rs")) {
        let source = fs::read_to_string(&file).unwrap();
        for region in regions(&source) {
            let open = format!("//#region {region}");
            let close = format!("//#endregion {region}");
            let sample = source
                .lines()
                .skip_while(|line| line.trim() != open)
                .take_while(|line| line.trim() != close);
            if sample.map(str::trim).any(|line| {
                line.starts_with("#[test]") || line.starts_with("#[laravel::test")
            }) {
                problems.push(format!(
                    "{}: the region `{region}` holds a test, which runs only from a file of tests/",
                    relative(&file)
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// A Go page includes regions of Go Shop under the IDs that its Rust page includes, so
/// the editions' samples line up, and every region of Go Shop carries such an ID. An
/// upgrade guide's samples are its edition's own.
#[test]
fn go_includes_name_regions_their_rust_page_includes() {
    let go_guides = pages_in(&go_dir())
        .into_iter()
        .filter(|(name, _)| is_upgrade_guide(name));
    let samples: BTreeSet<String> = pages_in(&rust_dir())
        .into_iter()
        .filter(|(name, _)| !is_upgrade_guide(name))
        .chain(go_guides)
        .flat_map(|(_, page)| {
            Page::read(&page)
                .includes
                .into_iter()
                .map(|include| include.region)
        })
        .collect();
    let shop = go_shop_dir();
    let mut problems = Vec::new();
    let mut shop_regions = BTreeMap::new();
    for file in files(&shop, "go") {
        let found = regions(&fs::read_to_string(&file).unwrap());
        for id in found.iter().filter(|id| !samples.contains(*id)) {
            problems.push(format!(
                "{}: the region `{id}` is no Rust sample's: name it after the sample it translates",
                relative(&file)
            ));
        }
        shop_regions.insert(file, found);
    }
    for (name, path) in pages_in(&go_dir()) {
        let page = Page::read(&path);
        for include in &page.includes {
            let at = page.at(include.line);
            let Some(file) = include.file(&path).filter(|file| file.starts_with(&shop))
            else {
                problems.push(format!("{at}: `{}` is no file of Go Shop", include.path));
                continue;
            };
            if page_of(&include.region) != name || !samples.contains(&include.region) {
                problems.push(format!(
                    "{at}: docs/rust/{name}.md includes no `{}`: include a region by its Rust sample's ID",
                    include.region
                ));
            }
            if !shop_regions
                .get(&file)
                .is_some_and(|found| found.contains(&include.region))
            {
                problems.push(format!(
                    "{at}: {} has no region `{}`",
                    relative(&file),
                    include.region
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The upgrade guides of the releases before the newest, `upgrade/0-4` beside the newest
/// `upgrade/0-5`.
fn historic_upgrade_guides() -> BTreeSet<String> {
    let version = |name: &str| -> Option<Vec<u32>> {
        name.split('-').map(|part| part.parse().ok()).collect()
    };
    let mut guides: Vec<(Vec<u32>, String)> = pages_in(&rust_dir())
        .into_keys()
        .filter_map(|name| Some((version(name.strip_prefix("upgrade/")?)?, name)))
        .collect();
    guides.sort();
    guides.pop();
    guides.into_iter().map(|(_, name)| name).collect()
}

/// A sample that no target compiles is a frozen file of `samples/`: a historic upgrade
/// guide's, in `samples/upgrade/<guide>.rs`, as its releases wrote it, and an unbuilt
/// API's, in `samples/roadmap/<page>.rs`, on a page whose `roadmap` names a phase that
/// isn't done.
#[test]
fn frozen_samples_wait_on_their_phase() {
    let phases = phases();
    let historic = historic_upgrade_guides();
    let samples = shop_dir().join("samples");
    let mut problems = Vec::new();
    for (name, path) in pages_in(&rust_dir()) {
        let page = Page::read(&path);
        let roadmap = page
            .front_matter()
            .map(|matter| matter.roadmap)
            .unwrap_or_default();
        for id in roadmap.iter().filter(|id| !phases.contains_key(*id)) {
            problems.push(format!(
                "{}: `{id}` is no phase of roadmap/README.md",
                relative(&path)
            ));
        }
        let waiting = roadmap.iter().any(|id| phases.get(id) == Some(&false));
        if historic.contains(&name) && !roadmap.is_empty() {
            problems.push(format!(
                "{}: a historic upgrade guide has no roadmap",
                relative(&path)
            ));
        } else if !roadmap.is_empty() && !waiting {
            problems.push(format!(
                "{}: every phase of its roadmap {roadmap:?} is done: compile its samples and drop the roadmap",
                relative(&path)
            ));
        }
        let frozen = if historic.contains(&name) {
            samples.join(format!(
                "upgrade/{}.rs",
                name.trim_start_matches("upgrade/")
            ))
        } else {
            samples.join(format!("roadmap/{name}.rs"))
        };
        for include in &page.includes {
            let file = include.file(&path).unwrap_or_default();
            let at = page.at(include.line);
            if historic.contains(&name) && file != frozen {
                problems.push(format!(
                    "{at}: a historic upgrade guide's samples are frozen in {}",
                    relative(&frozen)
                ));
            } else if file.starts_with(&samples)
                && (file != frozen || !waiting)
                && !historic.contains(&name)
            {
                problems.push(format!(
                    "{at}: a frozen sample is in {} and waits on a roadmap phase that isn't done",
                    relative(&frozen)
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// A `text` block right after a sample the compiler rejects quotes its error, which its
/// trybuild case's `.stderr` holds.
#[test]
fn quoted_errors_are_the_compilers() {
    let mut problems = Vec::new();
    for path in pages_in(&rust_dir()).into_values() {
        let page = Page::read(&path);
        for fence in &page.fences {
            let Some(stderr) = &fence.quotes else {
                continue;
            };
            let output = fs::read_to_string(stderr).unwrap_or_default();
            for line in fence.body.lines().filter(|line| line.starts_with("error")) {
                if !output
                    .lines()
                    .any(|found| found.trim_end() == line.trim_end())
                {
                    problems.push(format!(
                        "{}: {} has no `{line}`",
                        page.at(fence.line),
                        relative(stderr)
                    ));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The sections whose pages draw a live preview under a sample.
const PREVIEWED: &[&str] = &[
    "forms",
    "layouts",
    "tables",
    "infolists",
    "actions",
    "widgets",
    "resources",
    "notifications",
];

/// A sample's `preview` is the alt text of its frozen scene,
/// `conformance/previews/<region>.json`, for an app's sample of a form, layout, list,
/// infolist, action, widget, resource or notification page.
#[test]
fn every_preview_has_its_scene() {
    let mut problems = Vec::new();
    for (name, path) in pages_in(&rust_dir()) {
        let page = Page::read(&path);
        for include in &page.includes {
            let Some(alt) = include.preview() else {
                continue;
            };
            let at = page.at(include.line);
            let section = name.split('/').next().unwrap_or_default();
            if alt.trim().is_empty() {
                problems.push(format!(
                    "{at}: describe what the preview shows in `preview`"
                ));
            } else if !PREVIEWED.contains(&section) {
                problems.push(format!(
                    "{at}: only the pages of {PREVIEWED:?} have previews"
                ));
            } else if !include.file(&path).is_some_and(|file| {
                libraries().iter().any(|library| file.starts_with(library))
            }) {
                problems.push(format!("{at}: only a sample of a library has a preview"));
            } else if !repository()
                .join("conformance/previews")
                .join(format!("{}.json", include.region))
                .is_file()
            {
                problems.push(format!(
                    "{at}: freeze its scene in conformance/previews/{}.json",
                    include.region
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// The words and phrases of the skill's "Words the docs test rejects".
fn rejected_words() -> Vec<String> {
    let skill = fs::read_to_string(skill_dir().join("SKILL.md")).unwrap();
    let section = skill
        .split_once("### Words the docs test rejects")
        .unwrap()
        .1;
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
        let bounded_before =
            !phrase.starts_with(is_word_char) || !before.is_some_and(is_word_char);
        let bounded_after =
            !phrase.ends_with(is_word_char) || !after.is_some_and(is_word_char);
        bounded_before && bounded_after
    })
}

#[test]
fn no_page_uses_a_rejected_word() {
    let words = rejected_words();
    let mut problems = Vec::new();
    for path in all_pages() {
        let page = Page::read(&path);
        let mut text = page.prose.clone();
        if let Ok(matter) = page.front_matter() {
            text = format!("{}\n{}\n{text}", matter.title, matter.description);
        }
        for alt in page.includes.iter().filter_map(Include::preview) {
            text.push('\n');
            text.push_str(alt);
        }
        let text = text.to_lowercase().replace('\u{2019}', "'");
        let found: Vec<_> = words.iter().filter(|word| holds(&text, word)).collect();
        if !found.is_empty() {
            problems.push(format!("{}: {found:?}", relative(&path)));
        }
    }
    assert!(
        problems.is_empty(),
        "the skill rejects these words: {problems:#?}"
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

/// The blob URL of the repository's `main`, whose files and anchors resolve in the
/// checkout.
const BLOB: &str = "https://github.com/halogenhq/halogen/blob/main/";

/// Every link of `page` whose file or anchor doesn't resolve, as `path: target`. A
/// relative link stays inside `root`; a docs page links relatively, and its images are
/// the site's.
fn broken_links(path: &Path, root: &Path) -> Vec<String> {
    let page = Page::read(path);
    let docs = path.starts_with(docs_dir());
    let mut broken = Vec::new();
    for Link { target, image } in &page.links {
        let (file, anchor) = target.split_once('#').unwrap_or((target, ""));
        let resolved = if let Some(file) = file.strip_prefix(BLOB) {
            repository().join(file)
        } else if ["https://", "http://", "mailto:"]
            .iter()
            .any(|scheme| target.starts_with(scheme))
            || (*image && docs)
        {
            continue;
        } else if docs && file.starts_with('/') {
            broken.push(format!(
                "{}: {target} (link to the page's file, relatively)",
                relative(path)
            ));
            continue;
        } else if file.is_empty() {
            path.to_path_buf()
        } else {
            path.parent().unwrap().join(file)
        };
        let root = if file.starts_with(BLOB) {
            repository()
        } else {
            root.to_path_buf()
        };
        let found = resolved
            .canonicalize()
            .is_ok_and(|resolved| resolved.starts_with(&root));
        let anchored = anchor.is_empty()
            || resolved
                .extension()
                .is_none_or(|extension| extension != "md")
            || anchors_of(&resolved).contains(anchor);
        if !found || !anchored {
            broken.push(format!("{}: {target}", relative(path)));
        }
    }
    broken
}

/// The links of the docs, of the READMEs and of the demo's coverage map resolve, anchors
/// included; a crate's README stays inside its crate, which crates.io publishes alone.
#[test]
fn the_links_and_anchors_resolve() {
    let repository = repository();
    let mut broken: Vec<String> = all_pages()
        .iter()
        .flat_map(|page| broken_links(page, &docs_dir()))
        .collect();
    for readme in [
        "README.md",
        "rust/examples/demo/README.md",
        "rust/examples/shop/README.md",
        "go/examples/shop/README.md",
    ] {
        broken.extend(broken_links(&repository.join(readme), &repository));
    }
    for krate in ["rust/halogen", "rust/halogen-react"] {
        broken.extend(broken_links(
            &repository.join(krate).join("README.md"),
            &repository.join(krate),
        ));
    }
    assert!(broken.is_empty(), "broken links: {broken:#?}");
}

/// Each placed feature of the demo's coverage map links to the page that explains it.
#[test]
fn each_row_of_the_coverage_map_links_its_page() {
    let readme =
        fs::read_to_string(repository().join("rust/examples/demo/README.md")).unwrap();
    let map = readme
        .split_once("## Coverage map")
        .and_then(|(_, map)| {
            map.split_once("\n## ")
                .map_or(Some(map), |(map, _)| Some(map))
        })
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
    assert!(
        unlinked.is_empty(),
        "link each row to its docs page: {unlinked:#?}"
    );
}

fn read_str(markdown: &str) -> Page {
    Page::parse(&repository().join("docs/rust/forms/select.md"), markdown)
}

#[test]
fn anchors_follow_github_and_custom_ids() {
    let page = read_str(
        "## `max_length`\n## Select::relationship\n## Look\n## Look\n## Export some columns [#export]\n",
    );
    let anchors: Vec<String> = page
        .anchors()
        .into_iter()
        .map(|(_, anchor)| anchor)
        .collect();
    assert_eq!(
        anchors,
        [
            "max_length",
            "selectrelationship",
            "look",
            "look-1",
            "export"
        ]
    );
}

#[test]
fn includes_and_regions_are_read_as_fumadocs_reads_them() {
    let page = read_str(concat!(
        "---\ntitle: T\ndescription: D\ntype: how-to\n---\n\nIntro\n\n",
        "::include[../../../rust/examples/shop/docs/forms-fields/src/select.rs#forms/select/2]",
        "{lang=\"rust,compile_fail\" meta='title=\"src/admin/resources/products.rs\" preview=\"A select.\"'}\n\n",
        "```text\nerror[E0277]: no\n```\n",
    ));
    assert_eq!(page.front_matter().unwrap().kind, PageType::HowTo);
    assert_eq!(page.includes.len(), 1);
    let include = &page.includes[0];
    assert_eq!(include.line, 9);
    assert_eq!(
        include.path,
        "../../../rust/examples/shop/docs/forms-fields/src/select.rs"
    );
    assert_eq!(include.region, "forms/select/2");
    assert_eq!(include.lang(), Some("rust,compile_fail"));
    assert_eq!(include.preview(), Some("A select."));
    assert!(!page.prose.contains("include"));
    assert_eq!(page.fences[0].language, "text");

    let source = "//#region forms/select/1\nfn a() {}\n//#endregion forms/select/1\n    //#region forms/select/2\n";
    assert_eq!(
        regions(source),
        BTreeSet::from(["forms/select/1".to_owned()])
    );
    assert!(
        is_sample_name("3")
            && is_sample_name("edit-of")
            && !is_sample_name("Edit")
            && !is_sample_name("")
    );
}
