//! The panel's Activity page, `GET {panel}/activity`, which lists its activity log.

use std::collections::BTreeMap;

use laravel::inertia::{self, Page, Props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::Panel;
use crate::PanelId;
use crate::activity_log::page::{ActivitySource, table};
use crate::http::PanelUser;
use crate::resource::TableQuery;
use crate::schema::{self, PageComponent, Version};
use crate::table::{SourceQuery, TableSource};

/// The log's entries that the query asks for, under the ability that
/// [`Panel::activity_log_page`] gives, in a table that filters them, searches them by record key,
/// and expands each to its changes. Each row leads to its record's View page, or nowhere when the
/// record is gone. The page counts no entries, and offers the next page while this one is full.
pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Page> {
    let log = panel
        .features
        .activity_log
        .as_ref()
        .ok_or_else(|| laravel::abort(404))?;
    let ability = log.page.as_ref().ok_or_else(|| laravel::abort(404))?;
    ability.check(&user).await?.authorize()?;
    let table = table(&panel, &*log.store, &user).await?;
    let schema_table = table.to_schema();
    let query_string = request.uri().query().unwrap_or_default();
    let query = TableQuery::parse(query_string).apply_defaults(&schema_table, query_string);
    let asked = SourceQuery::new(&table, &query);
    let source = ActivitySource {
        panel: panel.erased(),
        store: log.store.clone(),
    };
    let page = source.records(&asked, &user).await?;
    let full = page.rows.len() as u64 >= asked.per_page;
    let mut urls = BTreeMap::new();
    let mut rows = Vec::new();
    for row in &page.rows {
        let row = serde_json::to_value(row)?;
        let id = row["id"].as_str().unwrap_or_default().to_owned();
        urls.insert(id, row["entry"]["recordUrl"].as_str().map(str::to_owned));
        rows.push(row);
    }
    // laravel-rust's `SimplePaginator` has no public constructor, so its JSON is written here, as a
    // source table's is.
    let from = (!rows.is_empty()).then(|| asked.offset() + 1);
    let records = json!({
        "current_page": asked.page,
        "data": rows,
        "from": from,
        "to": from.map(|from| from + page.rows.len() as u64 - 1),
        "per_page": asked.per_page,
        "next_page_url": full.then(|| format!("?page={}", asked.page + 1)),
        "prev_page_url": (asked.page > 1).then(|| format!("?page={}", asked.page - 1)),
    });
    let title = panel.trans("activity.title", &[]);
    let resource = schema::Resource {
        v: Version,
        slug: "activity".to_owned(),
        model_label: panel.trans("activity.entry", &[]),
        plural_model_label: title.clone(),
        navigation_label: title,
        record_route_key_name: "id".to_owned(),
        table: schema_table,
        ..schema::Resource::default()
    };
    let props = Props::new()
        .with("resource", resource)
        .with("records", records)
        .with("can", Value::Object(Default::default()))
        .with("recordUrls", urls)
        .with("query", query);
    Ok(inertia::render(PageComponent::ActivityIndex, props).without_ssr())
}
