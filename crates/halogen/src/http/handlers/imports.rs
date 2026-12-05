use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::events::{ImportStarted, dispatch_security};
use crate::export::owner;
use crate::http::{PanelUser, throttle};
use crate::import::{QueuedImport, csv};
use crate::schema::Status;
use crate::{Notification, Panel};

/// Imports one user starts a minute, across the panel's resources.
const START_LIMIT: Limit = Limit::per_minute(5);

/// A CSV file to import, and which of its columns each of the import's reads.
#[laravel::input]
#[validate(authenticated)]
pub struct StoreImport {
    #[validate(required, file, extensions("csv", "txt"))]
    file: UploadedFile,
    /// The header of the file's column that each of the import's columns reads, by name. A blank one
    /// leaves the column out, and a column that it doesn't name reads the header that is its name or
    /// label.
    mapping: Option<Map<String, Value>>,
}

/// Imports a CSV file into the resource's records: `POST {panel}/{resource}/import`, a multipart form
/// of `file` and `mapping` (see [`crate::import`]). The file is read and checked during the request:
/// one that isn't UTF-8 CSV, that has no rows, that has more than the import's `max_rows`, or that
/// lacks a column that the import requires is a `422`, before any row is written. Its rows then wait
/// on the files disk for the queue batch that writes them, and the list opens again with a toast.
///
/// The user must be allowed to list the records: each row is then authorized as the create or the
/// update that it is. Each user starts at most five imports a minute.
pub async fn store<U: PanelUser>(
    panel: Inject<Panel<U>>,
    Authenticated(user): Authenticated<U>,
    Params(slug): Params<String>,
    Valid(input): Valid<StoreImport>,
) -> laravel::Result<Redirect> {
    let resource = panel.find(&slug)?;
    let importer = resource.importer().ok_or_else(|| laravel::abort(404))?;
    if !resource.can_view_any(&user).await? {
        return Err(laravel::abort(403));
    }
    throttle(&panel, &format!("halogen.imports:{}", owner(&user)), START_LIMIT).await?;
    if panel.database_notifications.is_none() {
        return Err(laravel::Error::msg(
            "an import sends how it went in a database notification: add `database_notifications` to the panel",
        ));
    }
    let invalid = |key: &str, replacements: &[(&str, &dyn std::fmt::Display)]| {
        laravel::Error::from(InvalidInput::new().with("file", panel.trans(key, replacements)))
    };
    let text = String::from_utf8(input.file.bytes().await?).map_err(|_| invalid("imports.file.unreadable", &[]))?;
    let mut rows = csv::parse(&text)
        .ok_or_else(|| invalid("imports.file.unreadable", &[]))?
        .into_iter();
    let headers = rows.next().ok_or_else(|| invalid("imports.file.empty", &[]))?;
    let rows: Vec<Vec<String>> = rows.collect();
    if rows.is_empty() {
        return Err(invalid("imports.file.empty", &[]));
    }
    let max = importer.max_rows();
    if rows.len() as u64 > max {
        let count = rows.len();
        return Err(invalid(
            "imports.file.too_many_rows",
            &[("rows", &count), ("max", &max)],
        ));
    }
    let schema = resource.schema().table.importer.unwrap_or_default();
    let mapping = importer
        .map(&headers, &input.mapping.unwrap_or_default(), &schema)
        .map_err(|missing| {
            let mut errors = InvalidInput::new();
            for name in missing {
                let label = schema
                    .columns
                    .iter()
                    .find(|column| column.name == name)
                    .map_or(name, |column| &column.label);
                let message = panel.trans("imports.mapping.required", &[("column", &label)]);
                errors.add(format!("mapping.{name}"), message);
            }
            laravel::Error::from(errors)
        })?;
    let count = rows.len();
    let files_disk = panel.files_disk.as_deref();
    let import = QueuedImport::store(&slug, &user, importer, files_disk, headers, mapping, rows).await?;
    resource.queue_import(&user, import).await?;
    dispatch_security(ImportStarted {
        panel: panel.path.to_string(),
        resource: slug,
        actor: serde_json::to_value(user.auth_id())?,
        rows: count as u64,
    })
    .await;
    Notification::new(panel.trans("imports.queued.title", &[]))
        .body(panel.trans_choice("imports.queued.body", count))
        .status(Status::Info)
        .send()?;
    Ok(Redirect::back())
}

pub mod failures {
    use laravel::prelude::*;

    use crate::Panel;
    use crate::export::{ExportFormat, file_path, owner};
    use crate::http::PanelUser;
    use crate::http::handlers::exports::files::{download, is_id};
    use crate::import::failures_name;

    /// Downloads the rows that an import didn't write, with why: `GET
    /// {panel}/{resource}/imports/{import}/failures`, the link of the notification that the import
    /// sent. The file sits in the user's own directory for the resource, so that another user's is a
    /// `404`, as is one of a resource whose records the user may no longer list, even through the URL
    /// of a resource whose records they may.
    pub async fn show<U: PanelUser>(
        panel: Inject<Panel<U>>,
        Authenticated(user): Authenticated<U>,
        Params((slug, import)): Params<(String, String)>,
    ) -> laravel::Result<Response> {
        let resource = panel.find(&slug)?;
        let Some(importer) = resource.importer() else {
            return Err(laravel::abort(404));
        };
        if !is_id(&import) || !resource.can_view_any(&user).await? {
            return Err(laravel::abort(404));
        }
        let path = file_path(&owner(&user), resource.slug(), &failures_name(&import));
        let files_disk = importer.file_disk().or(panel.files_disk.as_deref());
        download(files_disk, &path, format!("{slug}-failures.csv"))
            .await
            .map(|download| download.content_type(ExportFormat::Csv.content_type()).into_response())
    }
}
