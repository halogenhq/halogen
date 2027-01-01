use std::collections::HashSet;

use laravel::lang;
use laravel::validation::InvalidInput;

use crate::{Redirect, RedirectStatus, Settings, paths};

/// How many redirects in a row are followed before they count as a circle.
const LONGEST_CHAIN: usize = 10;

/// One redirect of the table, or one that a form is about to write.
#[derive(Clone)]
pub(crate) struct Rule {
    pub(crate) id: Option<i64>,
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) status: RedirectStatus,
}

impl From<Redirect> for Rule {
    fn from(redirect: Redirect) -> Self {
        Self {
            id: Some(redirect.id),
            from: redirect.from_path,
            to: redirect.to_path,
            status: redirect.status,
        }
    }
}

/// Where the redirects lead a path that the website has no page at.
pub(crate) enum Lead {
    Nowhere,
    /// Back to the path itself, or to an address that the plugin doesn't allow.
    Broken,
    To {
        redirect: Option<i64>,
        address: String,
        status: RedirectStatus,
    },
}

/// Where `path` leads, by its nearest redirect, once the redirects that follow it lead somewhere.
pub(crate) async fn lead(path: &str, settings: &Settings) -> laravel::Result<Lead> {
    follow(path, None, settings).await
}

/// Refuses a redirect that the website couldn't answer with, each problem under the field that has it.
pub(crate) async fn check(id: Option<i64>, from: &str, to: &str, settings: &Settings) -> laravel::Result<()> {
    let mut errors = InvalidInput::new();
    if !paths::has_valid_wildcard(from) {
        errors.add(
            "from_path",
            lang::get!("A * stands at the end alone, after a slash, as in /blog/*."),
        );
    }
    if !paths::is_allowed(to, &settings.external_origins) {
        errors.add(
            "to_path",
            if settings.external_origins.is_empty() {
                lang::get!("Enter a path of the website, such as /about.")
            } else {
                lang::get!(
                    "Enter a path of the website, such as /about, or an address of :websites.",
                    websites = settings.external_origins.join(", ")
                )
            },
        );
    } else if to.contains('*') && (paths::section_of(from).is_none() || !paths::has_valid_wildcard(to)) {
        errors.add(
            "to_path",
            lang::get!("A * stands at the end alone, and only where the old address ends in one too."),
        );
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }
    let rule = Rule {
        id,
        from: from.to_owned(),
        to: to.to_owned(),
        status: RedirectStatus::Permanent,
    };
    if matches!(follow(from, Some(&rule), settings).await?, Lead::Broken) {
        return Err(InvalidInput::new()
            .with("to_path", lang::get!("This address leads back to the old one."))
            .into());
    }
    Ok(())
}

async fn follow(path: &str, proposed: Option<&Rule>, settings: &Settings) -> laravel::Result<Lead> {
    let mut path = path.to_owned();
    let mut passed = HashSet::new();
    let mut first = None;
    for _ in 0..LONGEST_CHAIN {
        let Some(rule) = rule_of(&path, proposed).await? else {
            return Ok(first.unwrap_or(Lead::Nowhere));
        };
        let address = paths::filled(&rule.from, &rule.to, &path);
        if !paths::is_allowed(&address, &settings.external_origins) {
            return Ok(first.unwrap_or(Lead::Broken));
        }
        let next = paths::path_of(&address);
        // A section may lead to a page inside itself, whose own redirect changes nothing.
        if let Some(first) = first.take_if(|_| next == path) {
            return Ok(first);
        }
        passed.insert(path);
        path = next;
        let leaves_the_website = !address.starts_with('/');
        if first.is_none() {
            first = Some(Lead::To {
                redirect: rule.id,
                address,
                status: rule.status,
            });
        }
        if leaves_the_website {
            return Ok(first.unwrap_or(Lead::Nowhere));
        }
        if passed.contains(&path) {
            return Ok(Lead::Broken);
        }
    }
    Ok(Lead::Broken)
}

/// The nearest redirect of `path`, with `proposed` in place of the row that it changes.
async fn rule_of(path: &str, proposed: Option<&Rule>) -> laravel::Result<Option<Rule>> {
    let addresses = paths::addresses_for(path);
    let redirects = Redirect::query()
        .filter(Redirect::from_path.is_in(addresses.clone()))
        .get()
        .await?;
    let mut rules: Vec<Rule> = redirects.into_iter().map(Rule::from).collect();
    if let Some(proposed) = proposed {
        rules.retain(|rule| rule.id != proposed.id && rule.from != proposed.from);
        rules.push(proposed.clone());
    }
    Ok(rules
        .into_iter()
        .filter_map(|rule| Some((addresses.iter().position(|address| *address == rule.from)?, rule)))
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, rule)| rule))
}
