//! `list-records`: a page of a resource's records, through its scope and its list's own filters,
//! sorts and search, each row the table's projection without what the user may not see.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{Answer, Call, Failure, Key, truncated};
use crate::ai::Operation;
use crate::http::PanelUser;
use crate::resource::exposed::{ListRequest, MAX_PER_PAGE};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    /// The resource slug from describe-resources.
    resource: String,
    /// For a nested resource, the key of the parent record.
    parent: Option<Key>,
    /// A list tab named by describe-resources.
    read: Option<String>,
    /// Words that each record matches.
    #[schemars(length(max = 1000))]
    search: Option<String>,
    /// Values by filter name, following the schemas in describe-resources.
    #[serde(default)]
    filters: Map<String, Value>,
    /// Comma-separated columns. Prefix a column with `-` for descending order.
    sort: Option<String>,
    /// A group name. Prefix it with `-` for descending order.
    group: Option<String>,
    /// Include column summaries.
    #[serde(default)]
    summaries: bool,
    #[schemars(range(min = 1, max = MAX_PER_PAGE))]
    per_page: Option<u64>,
    /// The previous page's `next` value. Omit the other list options.
    cursor: Option<String>,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Output {
    resource: String,
    #[schemars(with = "Vec<rmcp::model::JsonObject>")]
    records: Vec<Value>,
    count: Option<u64>,
    count_is_capped: bool,
    next: Option<String>,
    #[schemars(with = "Option<Vec<rmcp::model::JsonObject>>")]
    groups: Option<Value>,
    #[schemars(with = "Option<rmcp::model::JsonObject>")]
    summaries: Option<Value>,
}

pub(super) async fn call<U: PanelUser>(call: &Call<'_, U>, arguments: Arguments) -> Result<Answer, Failure> {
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
        value: super::payload(Output {
            resource: arguments.resource,
            records: page.rows.into_iter().map(truncated).collect::<Vec<_>>(),
            count: page.count,
            count_is_capped: page.is_count_capped,
            next: page.next,
            groups: page.groups,
            summaries: page.summaries,
        }),
    })
}
