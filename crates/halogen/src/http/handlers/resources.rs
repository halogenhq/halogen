use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use laravel::inertia::{self, Page, Prop, props};
use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::form::FieldAccess;
use crate::http::PanelUser;
use crate::resource::key_segment;
use crate::schema::{self, Operation, Status};
use crate::{FormRecord, IndexRecords, Notification, Panel, Resource, SavedRecord, TableQuery, Update};

pub async fn index<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    request: Request,
) -> laravel::Result<Page> {
    let resource = Arc::clone(panel.find(&slug)?);
    let mut related = Vec::new();
    for (column, _) in resource.relationships() {
        if let Some(resource) = panel.related(&user, &*resource, column).await? {
            related.push((column, resource));
        }
    }
    // The list carries the form as the create page shows it, so that visiting that page doesn't
    // send the schema again, and no field that the user may not see.
    let schema = schema::Resource {
        form: resource.form_for(&user).await?.0,
        ..resource.index_schema(&user, &related).await?
    };
    let query = TableQuery::parse(request.uri().query().unwrap_or_default()).with_default_sort(&schema.table);
    let IndexRecords {
        records,
        can,
        record_urls,
        record_actions,
    } = resource.index(&user, query.clone()).await?;
    Ok(inertia::render(
        "Halogen/Resources/Index",
        props! {
            resource => schema_prop(&schema)?,
            records => records,
            can => can,
            recordUrls => record_urls,
            recordActions => record_actions,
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
    let (schema, _) = form_schema(&**resource, &user).await?;
    Ok(inertia::render("Halogen/Resources/Create", props! { resource => schema_prop(&schema)? }).without_ssr())
}

/// The query string of a create: `_another=1` returns to a blank create form, as "Create & create
/// another" asks.
#[laravel::query]
pub struct StoreQuery {
    #[serde(rename = "_another")]
    #[default]
    another: bool,
}

pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    Query(query): Query<StoreQuery>,
    Json(input): Json<Map<String, Value>>,
) -> laravel::Result<Redirect> {
    let resource = panel.find(&slug)?;
    let related = panel.related_resources(&**resource);
    let stored = resource
        .store(&user, input, &related, panel.database_transactions)
        .await;
    respond(stored, panel.trans("resources.created", &[]), |saved| {
        match query.another {
            true => panel.url(&format!("/{slug}/create")),
            false => saved_url(&panel, &slug, &saved),
        }
    })
}

/// The View page: the record's form, read-only, under the policy's `view`, or its `update` when the
/// resource declares no `view`.
pub async fn show<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    let FormRecord { mut record, can } = resource.view_record(&user, &key).await?;
    let (schema, access) = form_schema(&**resource, &user).await?;
    hide_fields(&access, &mut record);
    let option_labels = option_labels(&panel, &user, &**resource, &schema, &record, Operation::View).await?;
    Ok(inertia::render(
        "Halogen/Resources/View",
        props! {
            resource => schema_prop(&schema)?,
            record => record,
            optionLabels => option_labels,
            can => json!({ "update": can.contains(&"update"), "delete": can.contains(&"delete") }),
        },
    )
    .without_ssr())
}

pub async fn edit<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
) -> laravel::Result<Page> {
    let resource = panel.find(&slug)?;
    let FormRecord { mut record, can } = resource.edit_record(&user, &key).await?;
    let (schema, access) = form_schema(&**resource, &user).await?;
    hide_fields(&access, &mut record);
    let option_labels = option_labels(&panel, &user, &**resource, &schema, &record, Operation::Edit).await?;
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

/// The resource's schema, with its form as `user` may see it, and what they may do with its fields.
async fn form_schema<U: PanelUser>(
    resource: &dyn Resource<U>,
    user: &U,
) -> laravel::Result<(schema::Resource, FieldAccess)> {
    let (form, access) = resource.form_for(user).await?;
    Ok((
        schema::Resource {
            form,
            ..resource.schema()
        },
        access,
    ))
}

/// Leaves the values of the fields that the user may not see out of `record`.
fn hide_fields(access: &FieldAccess, record: &mut Value) {
    if let Value::Object(record) = record {
        access.hide_in(record);
    }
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
/// field, so that `operation`'s page shows them before any search. A field the page hides or leaves
/// out, or whose related records the user may not see, has none.
async fn option_labels<U: PanelUser>(
    panel: &Panel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    schema: &schema::Resource,
    record: &Value,
    operation: Operation,
) -> laravel::Result<Map<String, Value>> {
    let mut labels = Map::new();
    for (field, _) in resource.relationships() {
        // A field that the user may not see has no value in the record.
        let Some(value) = record.get(field) else {
            continue;
        };
        let hidden = schema.form.components.iter().any(|component| {
            component.props.get("name").and_then(Value::as_str) == Some(field)
                && component
                    .props
                    .get("hiddenOn")
                    .and_then(Value::as_array)
                    .is_some_and(|pages| pages.iter().any(|page| page == operation.as_str()))
        });
        if hidden {
            continue;
        }
        let Some(related) = panel.related(user, resource, field).await? else {
            continue;
        };
        if let Some(option) = resource.relationship_option(user, field, related, value).await? {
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
    let resource = panel.find(&slug)?;
    let related = panel.related_resources(&**resource);
    let updated = resource
        .update(&user, &key, input, &related, panel.database_transactions)
        .await;
    // A conflict goes back to the edit page, never as a 409 or a 423: Inertia reads a 409 as a
    // version or location change, and any other status that isn't a page opens its error modal.
    let saved = match updated {
        Ok(Update::Saved(saved)) => Ok(saved),
        Ok(Update::Conflict(mut conflict)) => {
            resource.form_for(&user).await?.1.hide_in(&mut conflict.theirs);
            inertia::flash("conflict", conflict)?;
            return Ok(Redirect::back());
        }
        Err(error) => Err(error),
    };
    respond(saved, panel.trans("resources.saved", &[]), |saved| {
        saved_url(&panel, &slug, &saved)
    })
}

/// Deletes the record, then goes to the list: with the search, filters and page that it had when
/// the delete came from it, as the bulk delete keeps them, and without them from any other page,
/// such as the deleted record's own.
pub async fn destroy<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, key)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Redirect> {
    let destroyed = panel
        .find(&slug)?
        .destroy(&user, &key, panel.database_transactions)
        .await;
    respond(destroyed, panel.trans("resources.deleted", &[]), |()| {
        let list = panel.url(&format!("/{slug}"));
        match request.header("referer").and_then(|referer| list_query(referer, &list)) {
            Some(query) => format!("{list}?{query}"),
            None => list,
        }
    })
}

/// The query string of `referer` when it is the list at `list`, ignoring the origin, which the
/// application's URL may not share with the request's. The redirect rebuilds the URL from `list`,
/// so a forged `Referer` can't lead elsewhere.
fn list_query<'a>(referer: &'a str, list: &str) -> Option<&'a str> {
    let (path, query) = path_and_query(referer).split_once('?')?;
    (path == path_and_query(list) && !query.is_empty()).then_some(query)
}

/// A URL's path and query, without its scheme, host and fragment.
fn path_and_query(url: &str) -> &str {
    let url = url.split_once('#').map_or(url, |(url, _)| url);
    match url.split_once("://") {
        Some((_, rest)) => rest.find(['/', '?']).map_or("", |start| &rest[start..]),
        None => url,
    }
}

/// Where a saved record's page goes, as Filament's create and edit pages do: to the record's edit
/// page, at its key as saved, or to its View page when the user may no longer edit it but may view
/// it, or else to the list.
fn saved_url<U: PanelUser>(panel: &Panel<U>, slug: &str, saved: &SavedRecord) -> String {
    let key = key_segment(&saved.key);
    if saved.can.contains(&"update") {
        panel.url(&format!("/{slug}/{key}/edit"))
    } else if saved.can.contains(&"view") {
        panel.url(&format!("/{slug}/{key}"))
    } else {
        panel.url(&format!("/{slug}"))
    }
}

/// A write redirects to the URL that `to` gives its result, with `message` as a toast. A write that
/// the policy denies, or that a resource hook halts with a client error such as
/// `laravel::abort_with(409, "..")`, shows the error's message as a toast on the previous page rather
/// than replacing it with an error page. A missing record stays a `404`, and invalid input a `422`
/// with the fields' errors.
fn respond<T>(result: laravel::Result<T>, message: String, to: impl FnOnce(T) -> String) -> laravel::Result<Redirect> {
    match result {
        Ok(value) => {
            Notification::new(message).status(Status::Success).send()?;
            Ok(Redirect::to(to(value)))
        }
        Err(error)
            if error.status().is_client_error()
                && ![StatusCode::NOT_FOUND, StatusCode::UNPROCESSABLE_ENTITY].contains(&error.status()) =>
        {
            Notification::new(error.to_string()).status(Status::Danger).send()?;
            Ok(Redirect::back())
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_delete_keeps_the_query_of_the_list_it_came_from() {
        let list = "http://localhost/admin/posts";
        assert_eq!(list_query("http://localhost/admin/posts?page=2", list), Some("page=2"));
        assert_eq!(
            list_query("https://app.test/admin/posts?search=a#top", list),
            Some("search=a")
        );
        assert_eq!(list_query("/admin/posts?search=a", list), Some("search=a"));
        for referer in [
            "http://localhost/admin/posts",
            "http://localhost/admin/posts?",
            "http://localhost/admin/posts/1/edit?tab=2",
            "http://localhost/admin/posts-archive?page=2",
            "http://localhost?admin/posts",
        ] {
            assert_eq!(list_query(referer, list), None, "{referer}");
        }
    }
}
