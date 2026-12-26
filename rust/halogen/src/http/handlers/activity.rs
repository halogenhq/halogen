use std::collections::BTreeMap;

use laravel::inertia::{self, Page, Props};
use laravel::prelude::*;
use serde_json::{Value, json};

use super::filter_options::asked_options;
use crate::PanelId;
use crate::activity_log::ActivityLog;
use crate::activity_log::page::{ActivityRow, ActivitySource, TenantMembers, chosen_actors, found_actors, table};
use crate::icon_nodes;
use crate::panel::AnyPanel;
use crate::resource::TableQuery;
use crate::schema::{self, PageComponent, SelectOption, Version};
use crate::table::{FilterValue, Row, SourceQuery, TableSource};
use crate::{Panel, PanelUser};

async fn opened<'a, U: PanelUser>(panel: &'a AnyPanel<U>, user: &U) -> laravel::Result<&'a ActivityLog<U>> {
    let log = panel.features.activity_log.as_ref();
    let log = log.ok_or_else(|| laravel::abort(404))?;
    let ability = log.page.as_ref().ok_or_else(|| laravel::abort(404))?;
    ability.check(user).await?.authorize()?;
    Ok(log)
}

// The options of the page's filter by user, as a resource's filters answer theirs.
pub(crate) async fn actor_options<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let log = opened(&panel, &user).await?;
    let (search, values) = asked_options(&request);
    let members = TenantMembers::new(request);
    let options = if values.is_empty() {
        found_actors(&panel, &*log.store, &members, search.as_deref().unwrap_or_default()).await?
    } else {
        chosen_actors(&panel, &*log.store, &members, &values).await?
    };
    Ok(Json(options))
}

pub(crate) async fn index<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    request: Request,
) -> laravel::Result<Page> {
    let log = opened(&panel, &user).await?;
    let query_string = request.uri().query().unwrap_or_default().to_owned();
    let members = TenantMembers::new(request);
    let query = TableQuery::parse(&query_string);
    let record_key = query.filters.get("record_key").and_then(FilterValue::as_str);
    let table = table(&panel, &user, record_key).await?;
    let schema_table = table.to_schema();
    let query = query.apply_defaults(&schema_table, &query_string);
    let asked = SourceQuery::new(&table, ActivityRow::KEY, &query);
    let source = ActivitySource {
        panel: panel.erased(),
        store: log.store.clone(),
        members,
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
    let mut resource = schema::Resource {
        v: Version,
        slug: "activity".to_owned(),
        model_label: panel.trans("activity.entry", &[]),
        plural_model_label: title.clone(),
        navigation_label: title,
        record_route_key_name: "id".to_owned(),
        table: schema_table,
        ..schema::Resource::default()
    };
    resource.icon_nodes = icon_nodes::of(&resource);
    let record_icon_nodes = icon_nodes::of(&records);
    let props = Props::new()
        .with("resource", resource)
        .with("records", records)
        .with("can", Value::Object(Default::default()))
        .with("recordUrls", urls)
        .with("recordIconNodes", record_icon_nodes)
        .with("query", query);
    Ok(inertia::render(PageComponent::ActivityIndex, props))
}
