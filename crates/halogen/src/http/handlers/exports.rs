use laravel::prelude::*;

use crate::http::PanelUser;
use crate::schema::Status;
use crate::{Notification, Panel, TableQuery};

/// Exports the list's records, as the list's query string, the same as the list page's, selects
/// them: its search, filters, tab and sort, with the table's defaults (see [`crate::export`]).
///
/// The resource reads and streams a CSV file a page at a time during the request. A list that
/// matches more records than the export's row cap, and an export that is always queued, run over a
/// queue batch instead: the list opens again with a toast, and a database notification links the
/// user to the file once it is written. Without the panel's database notifications, a list above the
/// row cap isn't exported, and the toast asks to narrow it. The panel's access rule is checked again
/// before the first byte or the batch, since counting the records may have taken long enough for it
/// to change.
pub async fn show<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = panel.find(&slug)?;
    let query_string = request.uri().query().unwrap_or_default();
    let query = TableQuery::parse(query_string).with_defaults(&resource.schema().table, query_string);
    let export = resource
        .export(&user, query)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let list = match query_string {
        "" => format!("/{slug}"),
        query => format!("/{slug}?{query}"),
    };
    if !export.is_queued() {
        panel.access.check(&user).await?.authorize()?;
        return Ok(export.download(format!("{slug}.csv")).into_response());
    }
    if panel.database_notifications.is_none() {
        if export.is_always_queued() {
            return Err(laravel::Error::msg(
                "a queued export links its file in a database notification: add `database_notifications` to the panel",
            ));
        }
        let (rows, cap) = (export.rows(), export.row_cap());
        Notification::new(panel.trans("exports.too_many_rows.title", &[]))
            .body(panel.trans("exports.too_many_rows.body", &[("rows", &rows), ("max", &cap)]))
            .status(Status::Danger)
            .send()?;
        return Ok(Redirect::to(panel.url(&list)).into_response());
    }
    panel.access.check(&user).await?.authorize()?;
    resource.queue_export(&user, export.into_queued(&slug, &user)).await?;
    Notification::new(panel.trans("exports.queued.title", &[]))
        .body(panel.trans("exports.queued.body", &[]))
        .status(Status::Info)
        .send()?;
    Ok(Redirect::to(panel.url(&list)).into_response())
}

pub mod files {
    use laravel::http::Download;
    use laravel::prelude::*;
    use laravel::storage;

    use crate::Panel;
    use crate::export::{ExportFormat, file_path, owner};
    use crate::http::PanelUser;

    /// Downloads a file that a queued export wrote: `GET {panel}/{resource}/exports/{file}`, the link
    /// of the notification that the export sent. The file sits in the user's own directory for the
    /// resource, so that another user's file is a `404`, as is one of a resource whose records the user
    /// may no longer list, even through the URL of a resource whose records they may.
    pub async fn show<U: PanelUser>(
        panel: Inject<Panel<U>>,
        Authenticated(user): Authenticated<U>,
        Params((slug, file)): Params<(String, String)>,
    ) -> laravel::Result<Response> {
        let resource = panel.find(&slug)?;
        let format = match file.split_once('.') {
            Some((id, "csv")) if is_id(id) => ExportFormat::Csv,
            Some((id, "xlsx")) if is_id(id) => ExportFormat::Xlsx,
            _ => return Err(laravel::abort(404)),
        };
        if !resource.can_view_any(&user).await? {
            return Err(laravel::abort(404));
        }
        download(
            &file_path(&owner(&user), resource.slug(), &file),
            format!("{slug}.{}", format.extension()),
        )
        .await
        .map(|download| download.content_type(format.content_type()).into_response())
    }

    /// Whether `id` is a ULID, as the panel names the files it writes.
    pub(crate) fn is_id(id: &str) -> bool {
        id.len() == 26 && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
    }

    /// The download of the default disk's file at `path`, named `name`. A `404` when there is none.
    pub(crate) async fn download(path: &str, name: String) -> laravel::Result<Download> {
        let disk = storage::default_disk()?;
        if !disk.exists(path).await? {
            return Err(laravel::abort(404));
        }
        Ok(Download::new(name, disk.get(path).await?))
    }
}
