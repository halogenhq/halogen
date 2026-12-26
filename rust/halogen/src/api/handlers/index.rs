use std::collections::BTreeSet;

use laravel::http::header;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::Value;

use super::{Call, Place, RouteParams};
use crate::PanelUser;
use crate::ai::Operation;
use crate::api::problem;
use crate::panel::AnyPanel;
use crate::records::{ListQuery, ResourceError};
use crate::resource::TableQuery;
use crate::schema::RecordPage;

// An error names the query's parameter, since no JSON Pointer locates a query string.
pub(crate) async fn index<U: PanelUser>(
    panel: &AnyPanel<U>,
    place: &Place,
    params: RouteParams,
    request: Request,
) -> laravel::Result<Response> {
    let call = Call::new(panel, &request, place, &params, Operation::List).await?;
    let query = request.uri().query().unwrap_or_default();
    let unknown = unknown_parameters(query);
    if !unknown.is_empty() {
        return problem::invalid_query(&unknown.into());
    }
    let (asked, page) = page_request(query);
    let records = match call.records().paginated(asked, page).await {
        Ok(records) => records,
        Err(ResourceError::Invalid(invalid)) => return problem::invalid_query(&invalid.into()),
        Err(error) => return Err(error.into()),
    };
    let Value::Object(page) = records.page else {
        return Err(laravel::Error::msg("a page of records isn't a paginator"));
    };
    let body = RecordPage {
        page,
        groups: records.groups,
        summaries: records.summaries,
    };
    Ok(([(header::CACHE_CONTROL, "private, no-cache")], Json(body)).into_response())
}

const PARAMETERS: [&str; 10] = [
    "cursor",
    "group",
    "lens",
    "locale",
    "page",
    "per_page",
    "search",
    "sort",
    "summaries",
    "tab",
];

// A list that dropped a parameter would answer with more records than the client asked for.
fn unknown_parameters(query: &str) -> InvalidInput {
    let mut invalid = InvalidInput::new();
    let names: BTreeSet<_> = form_urlencoded::parse(query.as_bytes()).map(|(name, _)| name).collect();
    for name in names {
        if name == "filter" {
            invalid.add("filters", "The filters are an object of values by name.");
        } else if !name.starts_with("filter[") && !PARAMETERS.contains(&&*name) {
            invalid.add(&*name, format!("These records' list has no parameter `{name}`."));
        }
    }
    invalid
}

fn page_request(query: &str) -> (ListQuery, Option<u64>) {
    let parsed = TableQuery::parse(query);
    let mut asked = ListQuery {
        search: parsed.search,
        filters: parsed
            .filters
            .iter()
            .map(|(name, value)| (name.clone(), value.to_json()))
            .collect(),
        per_page: parsed.per_page,
        cursor: parsed.cursor,
        ..ListQuery::default()
    };
    for (key, value) in form_urlencoded::parse(query.as_bytes()) {
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        match &*key {
            "sort" => asked.sort = Some(value.to_owned()),
            "group" => asked.group = Some(value.to_owned()),
            "tab" => asked.tab = Some(value.to_owned()),
            "lens" => asked.lens = Some(value.to_owned()),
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
             &group=category__name&tab=needs_review&summaries=true",
        );
        assert_eq!(asked.search.as_deref(), Some("rust"));
        assert_eq!(asked.filters["published"], json!("true"));
        assert_eq!(asked.filters["stage"], json!(["draft"]));
        assert_eq!(asked.sort.as_deref(), Some("-published_at"));
        assert_eq!((page, asked.per_page), (Some(2), Some(25)));
        assert_eq!(asked.group.as_deref(), Some("category__name"));
        assert_eq!(asked.tab.as_deref(), Some("needs_review"));
        assert!(asked.summaries);
        assert!(!page_request("summaries=false").0.summaries);
    }

    #[test]
    fn a_list_takes_no_parameter_that_it_does_not_know() {
        let known = "search=a&filter[stage][]=draft&sort=a&page=2&per_page=25&cursor=a&group=a&tab=a&lens=a&locale=vi&summaries=1";
        assert!(unknown_parameters(known).is_empty());
        for (query, unknown) in [
            ("read=pending", vec!["read"]),
            ("tab=pending&read=", vec!["read"]),
            ("sort[]=title&per-page=5&per-page=6", vec!["per-page", "sort[]"]),
            ("filters[stage]=draft", vec!["filters[stage]"]),
            ("filter=draft", vec!["filters"]),
        ] {
            let invalid = unknown_parameters(query);
            assert_eq!(invalid.errors().keys().collect::<Vec<_>>(), unknown, "{query}");
        }
    }
}
