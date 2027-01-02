use std::str::FromStr;

use laravel::http::{Middleware, Next, Request, Response};

use crate::PanelUser;
use crate::page::AnyPage;
use crate::panel::AnyPanel;
use crate::schema::{self, names};

const PARAMS: &str = "halogen.page_params";

// The parameters that the panel's own routes read.
const PANEL_PARAMS: [&str; 10] = [
    "action", "field", "handler", "key", "parent", "record", "related", "relation", "tenant", "token",
];

/// The value of the parameter `name` in the address of the [`CustomPage`](super::CustomPage) that the request is for,
/// such as `id` of a page at `providers/{id}`:
///
/// ```ignore
/// async fn authorize(user: &User) -> laravel::Result<Access> {
///     let provider = Provider::find_or_fail(halogen::custom::param::<i64>("id")?).await?;
///     Ability::check(ProviderPolicy::view, Some(user), &provider)
/// }
/// ```
///
/// The page's `authorize`, `title` and `props` read it, and so do its handlers and its header actions.
///
/// # Errors
///
/// Fails with a `404` when `T` can't hold the value, and with a `500` when the page's address has no parameter `name`.
pub fn param<T: FromStr>(name: &str) -> laravel::Result<T> {
    let value = params()
        .into_iter()
        .find_map(|(held, value)| (held == name).then_some(value));
    let value = value.ok_or_else(|| {
        laravel::Error::msg(format!(
            "the request's address has no parameter `{name}`: a custom page whose slug holds `{{{name}}}` has it"
        ))
    })?;
    value.parse().map_err(|_| laravel::abort(404))
}

fn params() -> Vec<(String, String)> {
    laravel::context::Context::current()
        .and_then(|_| laravel::context::get_hidden(PARAMS))
        .unwrap_or_default()
}

/// Keeps the parameters of the page at the slug, for the page and what it runs.
pub(crate) struct KeepParams(Vec<String>);

impl KeepParams {
    pub(crate) fn of(slug: &str) -> Option<Self> {
        let names: Vec<String> = names_in(slug).map(str::to_owned).collect();
        (!names.is_empty()).then_some(Self(names))
    }
}

impl Middleware for KeepParams {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let params: Vec<(String, String)> = request
            .current_route()
            .map(|route| route.params())
            .unwrap_or_default()
            .iter()
            .filter(|(name, _)| self.0.contains(name))
            .cloned()
            .collect();
        laravel::context::add_hidden(PARAMS, params);
        Ok(next.run(request).await)
    }
}

fn param_name(segment: &str) -> Option<&str> {
    segment.strip_prefix('{')?.strip_suffix('}')
}

fn names_in(slug: &str) -> impl Iterator<Item = &str> {
    slug.split('/').filter_map(param_name)
}

pub(crate) fn has_params(slug: &str) -> bool {
    names_in(slug).next().is_some()
}

/// The request's values of the parameters in `slug`, for a route under the page's own.
pub(crate) fn params_in(slug: &'static str) -> Vec<(&'static str, String)> {
    let params = params();
    names_in(slug)
        .filter_map(|name| {
            let (_, value) = params.iter().find(|(held, _)| held == name)?;
            Some((name, value.clone()))
        })
        .collect()
}

/// `slug` with the request's values in place of its parameters.
pub(crate) fn address(slug: &str) -> String {
    if !has_params(slug) {
        return slug.to_owned();
    }
    let params = params();
    let segments = slug.split('/').map(|segment| {
        let value = param_name(segment).and_then(|name| params.iter().find(|(held, _)| held == name));
        value.map_or_else(
            || segment.to_owned(),
            |(_, value)| crate::resource::key_segment(value).to_string(),
        )
    });
    segments.collect::<Vec<_>>().join("/")
}

/// The part of `slug` before its first parameter, where the page's item in a menu is.
pub(crate) fn fixed_path(slug: &str) -> &str {
    slug.split_once("/{").map_or(slug, |(fixed, _)| fixed)
}

/// The pages at the addresses before each parameter of `slug` that `user` may open, such as `providers` before
/// `providers/{id}`.
pub(super) async fn breadcrumbs<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    slug: &str,
) -> laravel::Result<Vec<schema::Breadcrumb>> {
    let mut breadcrumbs = Vec::new();
    for (at, _) in slug.match_indices("/{") {
        let before = &slug[..at];
        let Some(page) = panel.pages.iter().find(|page| page.slug() == before) else {
            continue;
        };
        if page.can_access(user).await? {
            breadcrumbs.push(schema::Breadcrumb {
                title: page.title(),
                url: Some(panel.link(&format!("/{}", address(before)))),
            });
        }
    }
    Ok(breadcrumbs)
}

/// Where the tenant menu leads from `path`, which a parameter cut short: the panel's home where no page answers it.
pub(crate) fn switch_path<U: PanelUser>(panel: &AnyPanel<U>, path: String) -> String {
    let slug = path.trim_start_matches('/');
    let is_cut = |page: &&std::sync::Arc<dyn AnyPage<U>>| has_params(page.slug()) && fixed_path(page.slug()) == slug;
    let answers = panel.pages.iter().any(|page| page.slug() == slug);
    if !answers && panel.pages.iter().any(|page| is_cut(&page)) {
        return String::new();
    }
    path
}

/// Whether `segment` may stand in a page's slug: a word in kebab case, or a parameter, which `slug_problems` checks.
pub(crate) fn is_segment(segment: &str) -> bool {
    param_name(segment).is_some() || names::is_kebab(segment)
}

/// What the address `slug` of the page `owner` can't hold.
pub(crate) fn slug_problems(owner: &str, slug: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let names: Vec<&str> = names_in(slug).collect();
    for (index, name) in names.iter().enumerate() {
        if let Some((value, _)) = name.split_once(':') {
            problems.push(format!(
                "{owner}'s slug `{slug}` reads a model's field in `{{{name}}}`: name the value alone, as `{{{value}}}`, \
                 and find the record by it"
            ));
        } else if !is_snake(name) {
            problems.push(format!(
                "{owner}'s slug `{slug}` has the parameter `{{{name}}}`, whose name isn't in snake case: name it as \
                 `{{id}}` is"
            ));
        } else if PANEL_PARAMS.contains(name) {
            problems.push(format!(
                "{owner}'s slug `{slug}` has the parameter `{{{name}}}`, which the panel's own paths take: give it \
                 another name"
            ));
        } else if names[..index].contains(name) {
            problems.push(format!(
                "{owner}'s slug `{slug}` has the parameter `{{{name}}}` twice: give each its own name"
            ));
        }
    }
    problems
}

fn is_snake(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_lowercase())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

/// A page under a resource's path, and two pages that one address fits equally well.
pub(crate) fn address_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, page) in panel.pages.iter().enumerate() {
        let slug = page.slug();
        if !has_params(slug) {
            continue;
        }
        for resource in &panel.resources {
            let identity = resource.identity();
            let is_under = slug
                .strip_prefix(identity.slug())
                .is_some_and(|rest| rest.starts_with('/'));
            if identity.parent_model().is_none() && is_under {
                problems.push(format!(
                    "the `{slug}` page is under the `{}` resource, whose records take that path: make it a page of the \
                     record, a `RecordPage` in the resource's `record_sub_navigation`",
                    identity.slug(),
                ));
            }
        }
        for (other_index, other) in panel.pages.iter().enumerate() {
            let is_counted = has_params(other.slug()) && other_index >= index;
            if !is_counted && is_ambiguous(slug, other.slug()) {
                problems.push(format!(
                    "the `{}` page and the `{slug}` page answer one address: give one of them a fixed segment of its own",
                    other.slug(),
                ));
            }
        }
    }
    problems
}

// Neither is the more specific, with a fixed segment wherever the other has a parameter.
fn is_ambiguous(a: &str, b: &str) -> bool {
    if a.split('/').count() != b.split('/').count() {
        return false;
    }
    let (mut a_is_fixed, mut b_is_fixed) = (false, false);
    for (a, b) in a.split('/').zip(b.split('/')) {
        match (param_name(a).is_some(), param_name(b).is_some()) {
            (false, false) if a != b => return false,
            (false, true) => a_is_fixed = true,
            (true, false) => b_is_fixed = true,
            _ => {}
        }
    }
    a_is_fixed == b_is_fixed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slug_names_each_parameter_once_in_snake_case() {
        assert!(slug_problems("LotPage", "lots/{lot}/weighings/{weighing_id}").is_empty());
        for (slug, problem) in [
            ("lots/{lot}/{lot}", "twice"),
            ("lots/{lot:code}", "reads a model's field"),
            ("lots/{lot?}", "isn't in snake case"),
            ("lots/{Lot}", "isn't in snake case"),
            ("lots/{}", "isn't in snake case"),
            ("lots/{tenant}", "the panel's own paths take"),
        ] {
            let problems = slug_problems("LotPage", slug);
            assert!(
                problems.len() == 1 && problems[0].contains(problem),
                "{slug}: {problems:?}"
            );
        }
    }

    #[test]
    fn a_fixed_segment_beats_a_parameter() {
        assert!(!is_ambiguous("lots/{lot}", "lots/new"));
        assert!(!is_ambiguous("lots/{lot}", "lots/{lot}/log"));
        assert!(is_ambiguous("lots/{lot}", "lots/{code}"));
        assert!(is_ambiguous("lots/{lot}/log", "lots/new/{lot}"));
        assert_eq!(fixed_path("lots/{lot}/log"), "lots");
        assert_eq!(fixed_path("lots"), "lots");
    }
}
