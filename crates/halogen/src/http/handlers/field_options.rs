use laravel::prelude::*;

use crate::Panel;
use crate::http::PanelUser;
use crate::schema::SelectOption;

/// The options of a relationship select, which the field searches as the user types:
/// `GET {panel}/{resource}/fields/{field}/options?search=ann` answers `[{ "value", "label" }]`.
///
/// The field must be a relationship select of the resource's form, and the user must be allowed to
/// `view_any` the related model by its resource in the panel.
pub async fn index<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, field)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let resource = panel.find(&slug)?;
    match panel.can_view_related(&user, &**resource, &field).await? {
        None => return Err(laravel::abort(404)),
        Some(false) => return Err(laravel::abort(403)),
        Some(true) => {}
    }
    let search = form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
        .find(|(key, _)| key == "search")
        .map(|(_, value)| value.trim().to_owned())
        .filter(|search| !search.is_empty());
    Ok(Json(resource.relationship_options(&field, search.as_deref()).await?))
}
