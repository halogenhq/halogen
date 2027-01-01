use std::sync::{Mutex, PoisonError};

use halogen::rich_content::{self, fill_merge_tags};
use laravel::lang;

use crate::EmailText;
use crate::email::{Wording, name_of, tag_named};

/// Why a text isn't sent: the tags that it names and the email hasn't, and those that the email needs and it lacks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Faults {
    pub(crate) unknown: Vec<String>,
    pub(crate) missing: Vec<String>,
}

impl Faults {
    pub(crate) fn is_empty(&self) -> bool {
        self.unknown.is_empty() && self.missing.is_empty()
    }

    /// For the log.
    pub(crate) fn reason(&self) -> String {
        let part = |words: &str, tags: &[String]| (!tags.is_empty()).then(|| format!("{words} {}", listed(tags)));
        [
            part("the email has no", &self.unknown),
            part("the email needs", &self.missing),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", and ")
    }

    /// For the reader, in their language.
    pub(crate) fn notice(&self) -> Option<String> {
        if !self.unknown.is_empty() {
            return Some(lang::get!(
                "This text isn't sent, because the email has no :tags any more. The default goes out.",
                tags = listed(&self.unknown)
            ));
        }
        (!self.missing.is_empty()).then(|| {
            lang::get!(
                "This text isn't sent, because the email needs :tags. The default goes out.",
                tags = listed(&self.missing)
            )
        })
    }
}

pub(crate) fn listed(tags: &[String]) -> String {
    tags.iter()
        .map(|tag| format!("{{{{ {tag} }}}}"))
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn faults<E: EmailText>(wording: &Wording) -> laravel::Result<Faults> {
    let in_subject = names_in_text(&wording.subject);
    let in_body = names_in_body(&wording.body)?;
    let mut faults = Faults::default();
    let unknown = in_subject
        .iter()
        .filter(|name| tag_named::<E>(name).is_none_or(|tag| E::HTML_TAGS.contains(&tag)))
        .chain(in_body.iter().filter(|name| tag_named::<E>(name).is_none()));
    for name in unknown {
        if !faults.unknown.contains(name) {
            faults.unknown.push(name.clone());
        }
    }
    for tag in E::REQUIRED_TAGS {
        let name = name_of::<E>(tag)?;
        if !in_subject.contains(&name) && !in_body.contains(&name) {
            faults.missing.push(name);
        }
    }
    Ok(faults)
}

// Both readings fill each tag with nothing and keep its name.
fn names_in_text(text: &str) -> Vec<String> {
    let names = Mutex::new(Vec::new());
    fill_merge_tags(text, |name: String| note(&names, name));
    names.into_inner().unwrap_or_else(PoisonError::into_inner)
}

fn names_in_body(body: &str) -> laravel::Result<Vec<String>> {
    let names = Mutex::new(Vec::new());
    rich_content::render(body)
        .merge_tags_with(|name: String| note(&names, name))
        .to_html_sync()?;
    Ok(names.into_inner().unwrap_or_else(PoisonError::into_inner))
}

fn note(names: &Mutex<Vec<String>>, name: String) -> String {
    names.lock().unwrap_or_else(PoisonError::into_inner).push(name);
    String::new()
}
