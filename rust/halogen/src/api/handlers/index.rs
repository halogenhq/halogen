//! A resource's list, `GET {api}/{resource}`.

use laravel::http::header;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::Value;

use super::{Call, Place, RouteParams};
use crate::ai::Operation;
use crate::api::problem;
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::TableQuery;
use crate::resource::exposed::ListRequest;

/// A page of the resource's records, as the panel's list reads them for the caller, from the query
/// string's `search`, `filter[name]`, `sort`, `page` or `cursor`, `per_page`, `group`, `read`, a list
/// tab's name, and `summaries=true`, each of them one that the list offers the user (D22): the
/// framework's paginator, its records in `data`, with `groups` beside it when the page is grouped,
/// and `summaries` when it asks for them. A part of the query that the list doesn't offer is a `422`
/// whose errors name the parameter, since no JSON Pointer locates a query string.
pub(crate) async fn index<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    request: Request,
) -> laravel::Result<Response> {
    let call = Call::new(panel, &request, place, &params, Operation::List).await?;
    let (asked, page) = page_request(request.uri().query().unwrap_or_default());
    let records = match call.exposed().page(asked, page).await {
        Ok(records) => records,
        Err(error) if error.is::<InvalidInput>() => return problem::invalid_query(&error),
        Err(error) => return Err(error),
    };
    let mut body = records.page;
    if let Value::Object(page) = &mut body {
        if let Some(groups) = records.groups {
            page.insert("groups".to_owned(), serde_json::to_value(groups)?);
        }
        if let Some(summaries) = records.summaries {
            page.insert("summaries".to_owned(), serde_json::to_value(summaries)?);
        }
    }
    Ok(([(header::CACHE_CONTROL, "private, no-cache")], Json(body)).into_response())
}

/// What the query string `query` asks of the list, and its page.
fn page_request(query: &str) -> (ListRequest, Option<u64>) {
    let parsed = TableQuery::parse(query);
    let mut asked = ListRequest {
        search: parsed.search,
        filters: parsed
            .filters
            .iter()
            .map(|(name, value)| (name.clone(), value.to_json()))
            .collect(),
        per_page: parsed.per_page,
        cursor: parsed.cursor,
        ..ListRequest::default()
    };
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        match &*key {
            "sort" => asked.sort = Some(value.to_owned()),
            "group" => asked.group = Some(value.to_owned()),
            "read" => asked.read = Some(value.to_owned()),
            "summaries" => asked.summaries = matches!(value, "true" | "1"),
            _ => {}
        }
    }
    (asked, parsed.page)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_query_string_asks_for_a_grouped_and_summarized_page_of_a_tab() {
        let (asked, page) = page_request(
            "search=rust&filter[published]=true&filter[stage][]=draft&sort=-published_at&page=2&per_page=25\
             &group=category__name&read=needs_review&summaries=true",
        );
        assert_eq!(asked.search.as_deref(), Some("rust"));
        assert_eq!(asked.filters["published"], json!("true"));
        assert_eq!(asked.filters["stage"], json!(["draft"]));
        assert_eq!(asked.sort.as_deref(), Some("-published_at"));
        assert_eq!((page, asked.per_page), (Some(2), Some(25)));
        assert_eq!(asked.group.as_deref(), Some("category__name"));
        assert_eq!(asked.read.as_deref(), Some("needs_review"));
        assert!(asked.summaries);
        assert!(!page_request("summaries=false").0.summaries);
    }
}
