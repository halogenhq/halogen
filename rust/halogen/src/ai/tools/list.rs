use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{Answer, Key, Refusal, Toolbox, truncated};
use crate::PanelUser;
use crate::ai::Operation;
use crate::records::{ListQuery, ListedRecord, MAX_PER_PAGE};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Arguments {
    resource: String,
    /// For a nested resource, the key of the parent record.
    parent: Option<Key>,
    /// A tab, by name.
    tab: Option<String>,
    /// A lens, by name, in place of a tab.
    lens: Option<String>,
    /// Words that each record matches.
    #[schemars(length(max = 1000))]
    search: Option<String>,
    /// Values by filter name, as describe-resources gives their schemas.
    #[serde(default)]
    filters: Map<String, Value>,
    /// Comma-separated columns, each after a - for descending order.
    sort: Option<String>,
    /// A group, by name, after a - for descending order.
    group: Option<String>,
    /// Include the columns' summaries.
    #[serde(default)]
    summaries: bool,
    #[schemars(range(min = 1, max = MAX_PER_PAGE))]
    per_page: Option<u64>,
    /// The previous page's next value. Omit the other list options.
    cursor: Option<String>,
}

#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Output {
    resource: String,
    #[schemars(with = "Vec<Map<String, Value>>")]
    records: Vec<Value>,
    count: Option<u64>,
    count_is_capped: bool,
    next: Option<String>,
    #[schemars(with = "Option<Vec<Map<String, Value>>>")]
    groups: Option<Value>,
    #[schemars(with = "Option<Map<String, Value>>")]
    summaries: Option<Value>,
}

#[derive(Serialize)]
struct Listed {
    #[serde(flatten)]
    record: ListedRecord,
    url: Option<String>,
}

pub(super) async fn call<U: PanelUser>(toolbox: &Toolbox<'_, U>, arguments: Arguments) -> Result<Answer, Refusal> {
    let resource = toolbox
        .resource(&arguments.resource, arguments.parent, Operation::List)
        .await?;
    let page = toolbox
        .records(&*resource)
        .list(ListQuery {
            tab: arguments.tab,
            lens: arguments.lens,
            search: arguments.search,
            filters: arguments.filters,
            sort: arguments.sort,
            group: arguments.group,
            summaries: arguments.summaries,
            per_page: arguments.per_page,
            cursor: arguments.cursor,
        })
        .await?;
    let keys: Vec<String> = page.records.iter().map(|record| record.key.clone()).collect();
    let records = page
        .records
        .into_iter()
        .zip(toolbox.pages(&*resource, &keys).await?)
        .map(|(record, url)| Ok(truncated(serde_json::to_value(Listed { record, url })?)))
        .collect::<laravel::Result<_>>()?;
    let groups = value(page.groups)?;
    let summaries = value(page.summaries)?;
    Ok(Answer {
        about: format!("a page of the records of `{}`", arguments.resource),
        value: super::payload(Output {
            resource: arguments.resource,
            records,
            count: page.count,
            count_is_capped: page.is_count_capped,
            next: page.next,
            groups,
            summaries,
        }),
    })
}

fn value(shown: Option<impl Serialize>) -> laravel::Result<Option<Value>> {
    Ok(shown.map(serde_json::to_value).transpose()?)
}
