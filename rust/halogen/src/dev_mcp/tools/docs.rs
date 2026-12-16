use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::{Value, json};

use super::{Failure, Outcome};

const MATCHES: usize = 10;
const MATCHES_OF_A_PAGE: usize = 3;
const EXCERPT: usize = 300;
const LEAD: usize = 60;

/// The docs of this version, searched and read as `conformance/dev-mcp/search.json` says.
#[derive(Debug, Deserialize)]
pub(super) struct Docs {
    pages: Vec<Page>,
    #[serde(skip)]
    index: OnceLock<Vec<Entry>>,
}

#[derive(Debug, Deserialize)]
struct Page {
    page: String,
    title: String,
    sections: Vec<Section>,
}

#[derive(Debug, Deserialize)]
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
    pub(super) fn search(&self, query: &str, page: Option<&str>) -> Outcome<Value> {
        let mut sought: Vec<String> = Vec::new();
        for word in words(query) {
            if !sought.contains(&word) {
                sought.push(word);
            }
        }
        if sought.is_empty() {
            return Err(Failure::Refused("`query` holds no word to look for.".to_owned()));
        }
        let entries = self.entries();
        let rarity: Vec<usize> = sought
            .iter()
            .map(|word| {
                let holding = entries.iter().filter(|entry| entry.place(word) > 0).count();
                entries.len().checked_div(holding).map_or(0, bits)
            })
            .collect();
        let mut found: Vec<(usize, &Entry)> = entries
            .iter()
            .filter(|entry| page.is_none_or(|page| is_under(&self.pages[entry.page].page, page)))
            .filter_map(|entry| {
                let places = sought.iter().map(|word| entry.place(word));
                let held = places.clone().filter(|place| *place > 0).count();
                let score: usize = places.zip(&rarity).map(|(place, rarity)| place * rarity).sum();
                (held > 0).then_some((score * held, entry))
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
                    "page": page.page,
                    "title": page.title,
                    "heading": section.heading,
                    "excerpt": excerpt(&section.markdown, &sought),
                })
            })
            .collect();
        Ok(json!({ "matches": matches }))
    }

    pub(super) fn read(&self, path: &str, heading: Option<&str>) -> Outcome<Value> {
        let Some(page) = self.pages.iter().find(|page| page.page == path) else {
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
        Ok(json!({ "page": page.page, "title": page.title, "markdown": blocks.join("\n\n") }))
    }

    fn entries(&self) -> &[Entry] {
        self.index.get_or_init(|| {
            let mut entries = Vec::new();
            for (index, page) in self.pages.iter().enumerate() {
                let of_page: HashSet<String> = words(&page.page).chain(words(&page.title)).collect();
                for (section, content) in page.sections.iter().enumerate() {
                    let mut of_text = HashMap::new();
                    for word in words(&content.markdown) {
                        *of_text.entry(word).or_default() += 1;
                    }
                    entries.push(Entry {
                        page: index,
                        section,
                        of_page: of_page.clone(),
                        of_heading: words(&content.heading).collect(),
                        of_text,
                    });
                }
            }
            entries
        })
    }
}

fn is_under(page: &str, path: &str) -> bool {
    page.strip_prefix(path)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

const fn bits(count: usize) -> usize {
    (usize::BITS - count.leading_zeros()) as usize
}

fn words(text: &str) -> impl Iterator<Item = String> {
    let text: Vec<char> = text.chars().collect();
    word_places(&text).map(|(_, word)| word).collect::<Vec<_>>().into_iter()
}

// Each word with the index of the character that it starts at.
fn word_places(text: &[char]) -> impl Iterator<Item = (usize, String)> {
    let mut next = 0;
    std::iter::from_fn(move || {
        let start = next + text[next..].iter().position(char::is_ascii_alphanumeric)?;
        let mut end = start + 1;
        while end < text.len()
            && text[end].is_ascii_alphanumeric()
            && !(text[end].is_ascii_uppercase() && !text[end - 1].is_ascii_uppercase())
        {
            end += 1;
        }
        next = end;
        let mut word: String = text[start..end].iter().map(char::to_ascii_lowercase).collect();
        if word.len() > 3 && word.ends_with('s') && !word.ends_with("ss") {
            word.pop();
        }
        Some((start, word))
    })
}

fn excerpt(markdown: &str, sought: &[String]) -> String {
    let text: Vec<char> = markdown
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .collect();
    if text.len() <= EXCERPT {
        return text.into_iter().collect();
    }
    let first = word_places(&text)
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
        let docs: Docs = serde_json::from_value(json!({ "pages": file["pages"] })).unwrap();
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
