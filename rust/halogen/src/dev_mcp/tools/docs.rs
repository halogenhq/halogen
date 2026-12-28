use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use super::{Failure, Outcome};

const MATCHES: usize = 10;
const MATCHES_OF_A_PAGE: usize = 3;
const EXCERPT: usize = 300;
const LEAD: usize = 60;

/// The docs of this version, searched and read as `conformance/dev-mcp/search.json` says.
#[derive(Debug)]
pub(super) struct Docs {
    pages: Vec<Page>,
    entries: Vec<Entry>,
}

#[derive(Debug)]
struct Page {
    path: String,
    title: String,
    sections: Vec<Section>,
}

#[derive(Debug)]
struct Section {
    depth: usize,
    heading: String,
    markdown: String,
}

#[derive(Debug)]
struct Entry {
    page: usize,
    section: usize,
    of_page: HashSet<String>,
    of_heading: HashSet<String>,
    of_text: HashMap<String, usize>,
}

impl Entry {
    fn place(&self, word: &str) -> usize {
        let counted = self.of_text.get(word).copied().unwrap_or_default();
        6 * usize::from(self.of_page.contains(word)) + 4 * usize::from(self.of_heading.contains(word)) + counted.min(3)
    }
}

impl Docs {
    /// Reads the pages that `README.md` lists through `file`, or `None` where the build holds none.
    pub(super) fn open<'a>(file: impl Fn(&str) -> Option<&'a [u8]>) -> Option<Self> {
        let text = |path: &str| file(path).map(|bytes| String::from_utf8_lossy(bytes).into_owned());
        let pages: Vec<Page> = text("README.md")?
            .lines()
            .filter(|line| line.starts_with("- ["))
            .filter_map(|line| line.split_once("](")?.1.split_once(')'))
            .map(|(file, _)| {
                let sections = sections(&text(file)?);
                let path = file.trim_end_matches(".md");
                Some(Page {
                    path: path.strip_suffix("/index").unwrap_or(path).to_owned(),
                    title: sections.first()?.heading.clone(),
                    sections,
                })
            })
            .collect::<Option<_>>()?;
        let entries = entries(&pages);
        Some(Self { pages, entries })
    }

    pub(super) fn search(&self, query: &str, page: Option<&str>) -> Outcome<Value> {
        let mut sought: Vec<String> = Vec::new();
        for (_, word) in words(query, false) {
            if !sought.contains(&word) {
                sought.push(word);
            }
        }
        if sought.is_empty() {
            return Err(Failure::Refused("`query` holds no word to look for.".to_owned()));
        }
        let entries = &self.entries;
        let rarity: Vec<usize> = sought
            .iter()
            .map(|word| {
                let holding = entries.iter().filter(|entry| entry.place(word) > 0).count();
                entries.len().checked_div(holding).map_or(0, bits)
            })
            .collect();
        let mut found: Vec<(usize, &Entry)> = entries
            .iter()
            .filter(|entry| page.is_none_or(|page| is_under(&self.pages[entry.page].path, page)))
            .filter_map(|entry| {
                let places = sought.iter().map(|word| entry.place(word));
                let held = places.clone().filter(|place| *place > 0).count();
                let score: usize = places.zip(&rarity).map(|(place, rarity)| place * rarity).sum();
                let weight = if is_aside(&self.pages[entry.page].path) { 1 } else { 2 };
                (held > 0).then_some((score * held * weight, entry))
            })
            .collect();
        found.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
        let mut of_page: HashMap<usize, usize> = HashMap::new();
        let matches: Vec<Value> = found
            .into_iter()
            .filter(|(_, entry)| {
                let count = of_page.entry(entry.page).or_default();
                *count += 1;
                *count <= MATCHES_OF_A_PAGE
            })
            .take(MATCHES)
            .map(|(_, entry)| {
                let page = &self.pages[entry.page];
                let section = &page.sections[entry.section];
                json!({
                    "page": page.path,
                    "title": page.title,
                    "heading": section.heading,
                    "excerpt": excerpt(&section.markdown, &sought),
                })
            })
            .collect();
        Ok(json!({ "matches": matches }))
    }

    pub(super) fn read(&self, path: &str, heading: Option<&str>) -> Outcome<Value> {
        let Some(page) = self.pages.iter().find(|page| page.path == path) else {
            return Err(Failure::Refused(format!(
                "The docs have no page `{path}`. Find one with `search-docs`."
            )));
        };
        let sections = match heading {
            None => &page.sections[..],
            Some(heading) => {
                let sought = heading.to_lowercase();
                let start = page
                    .sections
                    .iter()
                    .position(|section| section.heading.to_lowercase() == sought);
                let Some(start) = start else {
                    let headings: Vec<_> = page.sections.iter().map(|section| &*section.heading).collect();
                    return Err(Failure::Refused(format!(
                        "`{path}` has no section `{heading}`. Its sections: {}.",
                        headings.join("; ")
                    )));
                };
                let depth = page.sections[start].depth;
                let under = page.sections[start + 1..]
                    .iter()
                    .take_while(|section| section.depth > depth)
                    .count();
                &page.sections[start..=start + under]
            }
        };
        let blocks: Vec<String> = sections
            .iter()
            .flat_map(|section| {
                let heading = format!("{} {}", "#".repeat(section.depth), section.heading);
                [heading, section.markdown.clone()]
            })
            .filter(|block| !block.is_empty())
            .collect();
        Ok(json!({ "page": page.path, "title": page.title, "markdown": blocks.join("\n\n") }))
    }
}

fn sections(markdown: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    let mut fence = 0;
    for line in markdown.lines() {
        let text = line.trim();
        let backticks = text.len() - text.trim_start_matches('`').len();
        if fence > 0 {
            if backticks >= fence && backticks == text.len() {
                fence = 0;
            }
        } else if backticks >= 3 {
            fence = backticks;
        } else if let Some((marks, heading)) = line.split_once(' ')
            && (1..=6).contains(&marks.len())
            && marks.bytes().all(|mark| mark == b'#')
        {
            sections.push(Section {
                depth: marks.len(),
                heading: heading.to_owned(),
                markdown: String::new(),
            });
            continue;
        }
        if let Some(section) = sections.last_mut() {
            section.markdown.push_str(line);
            section.markdown.push('\n');
        }
    }
    for section in &mut sections {
        section.markdown = section.markdown.trim().to_owned();
    }
    sections
}

fn entries(pages: &[Page]) -> Vec<Entry> {
    let mut entries = Vec::new();
    for (index, page) in pages.iter().enumerate() {
        let of_page: HashSet<String> = words(&page.path, true)
            .into_iter()
            .chain(words(&page.title, true))
            .map(|(_, word)| word)
            .collect();
        for (section, content) in page.sections.iter().enumerate() {
            let mut of_text = HashMap::new();
            for (_, word) in words(&content.markdown, true) {
                *of_text.entry(word).or_default() += 1;
            }
            entries.push(Entry {
                page: index,
                section,
                of_page: of_page.clone(),
                of_heading: words(&content.heading, true)
                    .into_iter()
                    .map(|(_, word)| word)
                    .collect(),
                of_text,
            });
        }
    }
    entries
}

/// Whether a page is for the authors of renderers or a guide from one minor to the next, which most searches don't mean.
fn is_aside(page: &str) -> bool {
    page.starts_with("shared/") || page.starts_with("prologue/upgrade/")
}

fn is_under(page: &str, path: &str) -> bool {
    page.strip_prefix(path)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

const fn bits(count: usize) -> usize {
    (usize::BITS - count.leading_zeros()) as usize
}

// Each word with the index of the character that it starts at. With `names`, one such as `TextInput` is a word too.
fn words(text: &str, names: bool) -> Vec<(usize, String)> {
    let word = |characters: &[char]| {
        let mut word: String = characters.iter().map(char::to_ascii_lowercase).collect();
        if word.len() > 3 && word.ends_with('s') && !word.ends_with("ss") {
            word.pop();
        }
        word
    };
    let mut places = Vec::new();
    let mut start = 0;
    let text: Vec<char> = text.chars().collect();
    for run in text.split(|character| !character.is_ascii_alphanumeric()) {
        let parts = run.chunk_by(|before, after| before.is_ascii_uppercase() || !after.is_ascii_uppercase());
        let mut at = start;
        if names && parts.clone().count() > 1 {
            places.push((start, word(run)));
        }
        for part in parts {
            places.push((at, word(part)));
            at += part.len();
        }
        start += run.len() + 1;
    }
    places
}

fn excerpt(markdown: &str, sought: &[String]) -> String {
    let line = markdown.split_whitespace().collect::<Vec<_>>().join(" ");
    let text: Vec<char> = line.chars().collect();
    if text.len() <= EXCERPT {
        return line;
    }
    let first = words(&line, true)
        .into_iter()
        .find(|(_, word)| sought.contains(word))
        .map_or(0, |(start, _)| start);
    let start = (first.saturating_sub(LEAD)..text.len())
        .find(|&index| index == 0 || text[index - 1] == ' ')
        .unwrap_or(0);
    let end = match start + EXCERPT {
        end if end >= text.len() => text.len(),
        end => (start..=end).rev().find(|&index| text[index] == ' ').unwrap_or(end),
    };
    let mut excerpt = String::new();
    if start > 0 {
        excerpt.push('…');
    }
    excerpt.extend(&text[start..end]);
    if end < text.len() {
        excerpt.push('…');
    }
    excerpt
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_neutral_cases_answer_as_they_say() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/dev-mcp/search.json");
        let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let docs = Docs::open(|path| file["files"][path].as_str().map(str::as_bytes)).unwrap();
        for case in file["cases"].as_array().unwrap() {
            let argument = |name: &str| case["arguments"][name].as_str();
            let answer = match case["tool"].as_str().unwrap() {
                "search-docs" => docs.search(argument("query").unwrap(), argument("page")),
                "read-doc" => docs.read(argument("page").unwrap(), argument("heading")),
                tool => panic!("no case of `{tool}` reads the docs"),
            };
            let answer = match answer {
                Ok(answer) => json!({ "answer": answer }),
                Err(Failure::Refused(message)) => json!({ "error": message }),
                Err(Failure::Failed(error)) => panic!("{error}"),
            };
            let expected = match case.get("answer") {
                Some(answer) => json!({ "answer": answer }),
                None => json!({ "error": case["error"] }),
            };
            assert_eq!(answer, expected, "{}", case["description"]);
        }
    }
}
