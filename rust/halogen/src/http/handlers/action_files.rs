use laravel::inertia;
use laravel::prelude::*;

use crate::action::files::kept_file;
use crate::schema::Status;
use crate::{Notification, Panel, PanelId, PanelUser};

#[laravel::query]
pub(crate) struct FileQuery {
    file: Option<String>,
}

// What the notification of a queued run that made a file posts to. Its page then opens the file or downloads it.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Query(query): Query<FileQuery>,
) -> laravel::Result<Response> {
    let token = query.file.ok_or_else(|| laravel::abort(404))?;
    match kept_file(&panel, &user, &token).await? {
        Some(file) => inertia::flash("file", file)?,
        None => Notification::new(panel.expired_message())
            .status(Status::Danger)
            .send()?,
    }
    Ok(Redirect::back().into_response())
}
