use laravel::prelude::*;

use crate::Panel;
use crate::http::PanelUser;
use crate::schema::SelectOption;

/// The options of a relationship select, which the field searches as the user types:
/// `GET {panel}/{resource}/fields/{field}/options?search=ann` answers `[{ "value", "label" }]`.
///
/// The field must be a relationship select of the resource's form, and the user must be allowed to
/// `view_any` the related model by its resource in the panel, whose query scope the options keep to.
pub async fn index<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params((slug, field)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Json<Vec<SelectOption>>> {
    let resource = panel.find(&slug)?;
    if !resource.relationships().iter().any(|(name, _)| *name == field) {
        return Err(laravel::abort(404));
    }
    let Some(related) = panel.related(&user, &**resource, &field).await? else {
        return Err(laravel::abort(403));
    };
    let search = form_urlencoded::parse(request.uri().query().unwrap_or_default().as_bytes())
        .find(|(key, _)| key == "search")
        .map(|(_, value)| value.trim().to_owned())
        .filter(|search| !search.is_empty());
    Ok(Json(
        resource
            .relationship_options(&user, &field, related, search.as_deref())
            .await?,
    ))
}
