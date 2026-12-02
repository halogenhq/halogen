use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::http::PanelUser;
use crate::schema::{self, Operation};
use crate::{EditRecord, IndexRecords, Panel, Resource, TableQuery};

pub async fn index<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    request: Request,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    let query = TableQuery::parse(request.uri().query().unwrap_or_default());
    let IndexRecords { records, can } = resource.index(&user, query.clone()).await?;
    let mut related = Vec::new();
    for (column, _) in resource.relationships() {
        if panel.can_view_related(&user, resource, column).await? == Some(true) {
            related.push(column);
        }
    }
    let schema = resource.index_schema(&related).await?;
    let can_create = resource.can_create(&user).await?;
    Ok(inertia::render(
        "Halogen/Resources/Index",
        props! { resource => schema, records => records, can => can, query => query, canCreate => can_create },
    )
    .without_ssr())
}

pub async fn create<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    if !resource.can_create(&user).await? {
        return Err(laravel::abort(403));
    }
    Ok(inertia::render("Halogen/Resources/Create", props! { resource => resource.schema() }).without_ssr())
}

pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Redirect> {
    let stored = panel.find(&slug)?.store(&user, input).await.map(drop);
    respond(&panel, &slug, stored, "Created.")
}

pub async fn edit<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    let EditRecord { record, can } = resource.show(&user, &key).await?;
    let schema = resource.schema();
    let option_labels = option_labels(&panel, &user, resource, &schema, &record).await?;
    Ok(inertia::render(
        "Halogen/Resources/Edit",
        props! {
            resource => schema,
            record => record,
            optionLabels => option_labels,
            can => json!({ "delete": can.contains(&"delete") }),
        },
    )
    .without_ssr())
}

/// The labels of the related records that the record's relationship selects have chosen, keyed by
/// field, so that the edit page shows them before any search. A field the edit page hides, or whose
/// related records the user may not see, has none.
async fn option_labels<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    schema: &schema::Resource,
    record: &Value,
) -> laravel::Result<Map<String, Value>> {
    let mut labels = Map::new();
    for (field, _) in resource.relationships() {
        let hidden = schema.form.components.iter().any(|component| {
            component.props.get("name").and_then(Value::as_str) == Some(field)
                && component
                    .props
                    .get("hiddenOn")
                    .and_then(Value::as_array)
                    .is_some_and(|pages| pages.iter().any(|page| page == Operation::Edit.as_str()))
        });
        if hidden || panel.can_view_related(user, resource, field).await? != Some(true) {
            continue;
        }
        if let Some(option) = resource.relationship_option(field, &record[field]).await? {
            labels.insert(field.to_owned(), Value::String(option.label));
        }
    }
    Ok(labels)
}

pub async fn update<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Redirect> {
    let updated = panel.find(&slug)?.update(&user, &key, input).await.map(drop);
    respond(&panel, &slug, updated, "Saved.")
}

pub async fn destroy<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let destroyed = panel.find(&slug)?.destroy(&user, &key).await;
    respond(&panel, &slug, destroyed, "Deleted.")
}

/// A denied write shows a toast on the previous page rather than replacing it with an error page.
fn respond<U: PanelUser>(
    panel: &Panel<U>,
    slug: &str,
    result: laravel::Result<()>,
    message: &str,
) -> laravel::Result<Redirect> {
    match result {
        Ok(()) => {
            inertia::flash("toast", json!({ "type": "success", "message": message }))?;
            Ok(Redirect::to(panel.url(&format!("/{slug}"))))
        }
        Err(error) if error.status() == StatusCode::FORBIDDEN => {
            inertia::flash("toast", json!({ "type": "error", "message": error.to_string() }))?;
            Ok(Redirect::back())
        }
        Err(error) => Err(error),
    }
}
