//! `list-records`: a page of a resource's records, through its scope and its list's own filters,
//! sorts and search, each row the table's projection without what the user may not see.

use rmcp::model::JsonObject;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::{Answer, Call, Failure, Key, output, parent_schema, resource_schema, schema, truncated};
use crate::ai::Operation;
use crate::http::PanelUser;
use crate::resource::exposed::{ListRequest, MAX_PER_PAGE};

pub(super) fn definition(slugs: &[&str]) -> (&'static str, &'static str, Value, Value) {
    (
        "List records",
        "Lists a page of a resource's records, as its list in the admin panel does: in one of its tabs, searched, \
         filtered, sorted and grouped by what describe-resources says the list offers, each with its key, its title \
         and its attributes, and with `summaries`, its columns' summaries of the page and of every record that \
         matches. Long texts come cut, with their length: get-record with `field` reads one whole. Pass `next` \
         back as `cursor`, alone, for the next page.",
        schema(
            json!({
                "resource": resource_schema(slugs),
                "parent": parent_schema(),
                "read": { "type": "string", "description": "A tab of the list, by name, as describe-resources lists it." },
                "search": { "type": "string", "maxLength": 1000, "description": "Words that each record matches." },
                "filters": {
                    "type": "object",
                    "description": "Values by filter name, each as the filter's JSON Schema in describe-resources.",
                },
                "sort": {
                    "type": "string",
                    "description": "What to sort by, comma-separated, each with a leading `-` for the highest first, as \
                                    `-published_at,title`.",
                },
                "group": {
                    "type": "string",
                    "description": "A group of the list, by name, with a leading `-` for the highest value first.",
                },
                "summaries": { "type": "boolean", "description": "Whether to read the columns' summaries." },
                "per_page": { "type": "integer", "minimum": 1, "maximum": MAX_PER_PAGE },
                "cursor": { "type": "string", "description": "The `next` of an earlier page, sent alone." },
            }),
            &["resource"],
        ),
        output(json!({
            "resource": { "type": "string" },
            "records": { "type": "array", "items": { "type": "object" } },
            "count": { "type": ["integer", "null"], "description": "How many records match, when the list counts them." },
            "countIsCapped": { "type": "boolean", "description": "Whether more records match than the count says." },
            "next": { "type": ["string", "null"] },
            "groups": { "type": ["array", "null"], "items": { "type": "object" } },
            "summaries": { "type": ["object", "null"] },
        })),
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arguments {
    resource: String,
    parent: Option<Key>,
    read: Option<String>,
    search: Option<String>,
    #[serde(default)]
    filters: Map<String, Value>,
    sort: Option<String>,
    group: Option<String>,
    #[serde(default)]
    summaries: bool,
    per_page: Option<u64>,
    cursor: Option<String>,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: JsonObject) -> Result<Answer, Failure> {
    let arguments: Arguments = super::arguments(arguments)?;
    let resource = call
        .resource(&arguments.resource, arguments.parent, Operation::List)
        .await?;
    let page = call
        .exposed(&*resource)
        .list(ListRequest {
            read: arguments.read,
            search: arguments.search,
            filters: arguments.filters,
            sort: arguments.sort,
            group: arguments.group,
            summaries: arguments.summaries,
            per_page: arguments.per_page,
            cursor: arguments.cursor,
        })
        .await?;
    Ok(Answer {
        about: format!("a page of the records of `{}`", arguments.resource),
        value: json!({
            "resource": arguments.resource,
            "records": page.rows.into_iter().map(truncated).collect::<Vec<_>>(),
            "count": page.count,
            "countIsCapped": page.is_count_capped,
            "next": page.next,
            "groups": page.groups,
            "summaries": page.summaries,
        }),
    })
}
