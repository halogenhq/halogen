use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use laravel::inertia::{self, Page, Prop, props};
use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::http::PanelUser;
use crate::resource::key_segment;
use crate::schema::{self, Operation, Status};
use crate::{EditRecord, IndexRecords, Notification, Panel, Resource, SavedRecord, TableQuery};

pub async fn index<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    request: Request,
) -> laravel::Result<Page> {
    let resource = Arc::clone(panel.find(&slug)?);
    let query = TableQuery::parse(request.uri().query().unwrap_or_default());
    let IndexRecords { records, can } = resource.index(&user, query.clone()).await?;
    let mut related = Vec::new();
    for (column, _) in resource.relationships() {
        if panel.can_view_related(&user, &*resource, column).await? == Some(true) {
            related.push(column);
        }
    }
    let schema = schema_prop(&resource.index_schema(&related).await?)?;
    Ok(inertia::render(
        "Halogen/Resources/Index",
        props! {
            resource => schema,
            records => records,
            can => can,
            query => query,
            canCreate => inertia::lazy(async move || resource.can_create(&user).await),
        },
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
    let schema = schema_prop(&resource.schema())?;
    Ok(inertia::render("Halogen/Resources/Create", props! { resource => schema }).without_ssr())
}

pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Redirect> {
    let stored = panel.find(&slug)?.store(&user, input).await;
    respond(stored, "Created.", |saved| saved_url(&panel, &slug, &saved))
}

pub async fn edit<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    let EditRecord { record, can } = resource.show(&user, &key).await?;
    let schema = resource.schema();
    let option_labels = option_labels(&panel, &user, &**resource, &schema, &record).await?;
    Ok(inertia::render(
        "Halogen/Resources/Edit",
        props! {
            resource => schema_prop(&schema)?,
            record => record,
            optionLabels => option_labels,
            can => json!({ "delete": can.contains(&"delete") }),
        },
    )
    .without_ssr())
}

/// The resource's schema as a prop that the browser keeps. Its key changes with its content, so a
/// visit from a page that shows the same schema, such as from the list to the create page, doesn't
/// send it again, and a changed schema, such as a filter's new options, is always sent.
fn schema_prop(schema: &schema::Resource) -> laravel::Result<Prop> {
    let json = serde_json::to_value(schema)?;
    let mut hasher = DefaultHasher::new();
    json.to_string().hash(&mut hasher);
    let key = format!("halogen.schema.{}.{:016x}", schema.slug, hasher.finish());
    Ok(inertia::lazy(async move || json).once_as(key))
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
    let updated = panel.find(&slug)?.update(&user, &key, input).await;
    respond(updated, "Saved.", |saved| saved_url(&panel, &slug, &saved))
}

pub async fn destroy<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let destroyed = panel.find(&slug)?.destroy(&user, &key).await;
    respond(destroyed, "Deleted.", |()| panel.url(&format!("/{slug}")))
}

/// Where a saved record's page goes, as Filament's create and edit pages do: to the record's edit
/// page, at its key as saved, or to the list when the user may no longer edit it.
fn saved_url<U: PanelUser>(panel: &Panel<U>, slug: &str, saved: &SavedRecord) -> String {
    if saved.can.contains(&"update") {
        panel.url(&format!("/{slug}/{}/edit", key_segment(&saved.key)))
    } else {
        panel.url(&format!("/{slug}"))
    }
}

/// A write redirects to the URL that `to` gives its result. A denied write shows a toast on the
/// previous page rather than replacing it with an error page.
fn respond<T>(result: laravel::Result<T>, message: &str, to: impl FnOnce(T) -> String) -> laravel::Result<Redirect> {
    match result {
        Ok(value) => {
            Notification::new(message).status(Status::Success).send()?;
            Ok(Redirect::to(to(value)))
        }
        Err(error) if error.status() == StatusCode::FORBIDDEN => {
            Notification::new(error.to_string()).status(Status::Danger).send()?;
            Ok(Redirect::back())
        }
        Err(error) => Err(error),
    }
}
