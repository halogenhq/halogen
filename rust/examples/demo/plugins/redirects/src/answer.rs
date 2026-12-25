use std::collections::HashSet;

use laravel::http::{IntoResponse, Redirect as RedirectTo, Response, header};
use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};

use crate::{Redirect, path_of};

/// What a `Location` header can't hold, beside what isn't ASCII.
const UNSENDABLE: &AsciiSet = &CONTROLS.add(b' ');

/// The redirect of the address at `path`, which a reader asked for with `query`, for a website that has
/// no page there: `None` when the address has none, or one that leads in a circle or to another
/// website.
pub async fn answer(path: &str, query: Option<&str>) -> laravel::Result<Option<Response>> {
    let mut path = path_of(path);
    let Some(redirect) = redirect_from(&path).await? else {
        return Ok(None);
    };
    let Some(target) = target(&redirect.to_path, query) else {
        return Ok(None);
    };
    let status = redirect.status.code();
    let mut passed = HashSet::new();
    let mut next = Some(redirect);
    while let Some(redirect) = next {
        passed.insert(path);
        path = path_of(&redirect.to_path);
        if passed.contains(&path) {
            return Ok(None);
        }
        next = redirect_from(&path).await?;
    }
    // A browser that kept a 301 would never see the post take its old headline back.
    let answer = RedirectTo::to(target)
        .status(status)
        .with_header(header::CACHE_CONTROL, "no-cache");
    Ok(Some(answer.into_response()))
}

async fn redirect_from(path: &str) -> laravel::Result<Option<Redirect>> {
    Redirect::query().filter(Redirect::from_path.eq(path)).first().await
}

/// `to_path` with the query string that the reader came with, or `None` for an address that the form
/// refuses.
fn target(to_path: &str, query: Option<&str>) -> Option<String> {
    // A browser reads // and /\ as another website's address, once it dropped the control characters.
    if !to_path.starts_with('/') || to_path.starts_with("//") || to_path.starts_with("/\\") {
        return None;
    }
    if to_path.contains(|c: char| c.is_ascii_control()) {
        return None;
    }
    let (address, fragment) = to_path.split_at(to_path.find('#').unwrap_or(to_path.len()));
    let query = match query.filter(|query| !query.is_empty()) {
        Some(query) => format!("{}{query}", if address.contains('?') { '&' } else { '?' }),
        None => String::new(),
    };
    Some(utf8_percent_encode(&format!("{address}{query}{fragment}"), UNSENDABLE).to_string())
}

#[cfg(test)]
mod tests {
    use super::target;

    #[test]
    fn a_reader_keeps_the_query_string_on_the_website() {
        for (to_path, query, address) in [
            ("/about", None, Some("/about")),
            ("/about", Some("a=1&b=2"), Some("/about?a=1&b=2")),
            ("/search?q=rust#top", Some("a=1"), Some("/search?q=rust&a=1#top")),
            ("/bài mới", None, Some("/b%C3%A0i%20m%E1%BB%9Bi")),
            ("/b%C3%A0i", None, Some("/b%C3%A0i")),
            ("https://evil.example/", None, None),
            ("//evil.example/", None, None),
            ("/\\evil.example/", None, None),
            ("/\t/evil.example/", None, None),
        ] {
            assert_eq!(target(to_path, query).as_deref(), address, "{to_path:?}");
        }
    }
}
