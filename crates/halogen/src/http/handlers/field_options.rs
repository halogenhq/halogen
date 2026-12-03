use laravel::prelude::*;
use serde_json::Value;

use crate::Panel;
use crate::http::PanelUser;
use crate::schema::SelectOption;

/// The options of a select that loads them: `GET {panel}/{resource}/fields/{field}/options` answers
/// `[{ "value", "label" }]`.
///
/// - A relationship select's are the records that its search finds, as the user types:
///   `?search=ann`, narrowed by its `modify_query`. The user must be allowed to `view_any` the related
///   model by its resource in the panel, whose query scope the options keep to. On an edit page,
///   `?record=37` names the record being edited, which a select that ignores it leaves out.
/// - A select whose options depend on another field's (see
///   [`Select::options_from`](crate::form::Select::options_from)) gets them for that field's value:
///   `?parent=3`. The user must be allowed to `view_any` or `create` the resource's records.
///
/// A field hidden from the user (`visible_to`), or a relationship select they may not change
/// (`editable_by`), is a `403`. Any other field is a `404`.
pub async fn index<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, field)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let resource = panel.find(&slug)?;
    let query = |name: &str| {
        form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    };
    let (_, access) = resource.form_for(&user).await?;
    if access.is_hidden(&field) {
        return Err(laravel::abort(403));
    }
    if resource.relationships().iter().any(|(name, _)| *name == field) {
        // A read-only select shows its choice from the page's option labels and never searches.
        if access.is_read_only(&field) {
            return Err(laravel::abort(403));
        }
        let Some(related) = panel.related(&user, &**resource, &field).await? else {
            return Err(laravel::abort(403));
        };
        let options = resource
            .relationship_options(
                &user,
                &field,
                related,
                query("search").as_deref(),
                query("record").as_deref(),
            )
            .await?;
        return Ok(Json(options));
    }
    if !resource.can_view_any(&user).await? && !resource.can_create(&user).await? {
        return Err(laravel::abort(403));
    }
    let parent = query("parent").map_or(Value::Null, Value::String);
    match resource.dependent_options(&field, parent).await? {
        Some(options) => Ok(Json(options)),
        None => Err(laravel::abort(404)),
    }
}
