use laravel::http::HeaderMap;
use laravel::prelude::*;

use super::resources::respond_with;
use crate::activity_log::restore::{Restore, Restored};
use crate::records::ResourceError;
use crate::schema::Status;
use crate::tenancy::Segments;
use crate::version::ExpectedVersion;
use crate::{Notification, Panel, PanelId, PanelUser};

#[laravel::query]
pub(crate) struct PreviewQuery {
    #[validate(max_length(255))]
    field: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct RestoreInput {
    #[serde(default)]
    fields: Vec<String>,
}

// One field that `field` names, or every change of the entry that the user may restore.
pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, entry))): Params<Segments<(String, String, String)>>,
    Query(query): Query<PreviewQuery>,
) -> laravel::Result<Response> {
    let resource = panel.resource_at(&user, &slug).await?;
    let restore = Restore::open(&panel, &user, &*resource, &key, &entry).await?;
    let fields = match query.field {
        Some(field) => vec![field],
        None => restore.restorable(),
    };
    Ok(Json(restore.preview(&fields).await?).into_response())
}

// A save since the preview keeps the record as it is, and goes back as a conflict does, never as a 409.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, entry))): Params<Segments<(String, String, String)>>,
    headers: HeaderMap,
    Valid(input): Valid<RestoreInput>,
) -> laravel::Result<Response> {
    let resource = panel.resource_at(&user, &slug).await?;
    let restore = Restore::open(&panel, &user, &*resource, &key, &entry).await?;
    let label = resource.identity().model_label();
    let toast = match restore
        .apply(&input.fields, ExpectedVersion::of_request(&headers, &key))
        .await
    {
        Ok(Restored::Saved) => Notification::new(panel.trans("activity.restore.restored", &[])).status(Status::Success),
        Ok(Restored::Nothing) => Notification::new(panel.trans("activity.restore.nothing", &[])).status(Status::Info),
        Err(ResourceError::Stale(_)) => {
            Notification::new(panel.trans("activity.restore.stale", &[("label", &label)])).status(Status::Danger)
        }
        Err(error) => return respond_with(&panel, Err::<(), _>(error.into()), |_| None, |()| Redirect::back()),
    };
    toast.send()?;
    Ok(Redirect::back().into_response())
}
