use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::PanelId;
use crate::events::{ImportStarted, dispatch_security};
use crate::export::{owner, place};
use crate::http::handlers::relation_managers::bind;
use crate::http::{PanelUser, throttle};
use crate::import::{MAX_COLUMNS, QueuedImport, Refused};
use crate::panel::AnyPanel;
use crate::relation_manager::Managed;
use crate::resource::ResourceAbility;
use crate::schema::Status;
use crate::tenancy::Segments;
use crate::{Notification, Panel, Resource};

/// Imports one user starts a minute, across the panel's resources.
const START_LIMIT: Limit = Limit::per_minute(5);

/// A CSV file or an Excel workbook to import, and which of its columns each of the import's reads.
#[laravel::input]
#[validate(authenticated)]
pub(crate) struct StoreImport {
    #[validate(required, file, extensions("csv", "txt", "xlsx"))]
    file: UploadedFile,
    /// The header of the file's column that each of the import's columns reads, by name. A blank one
    /// leaves the column out, and a column that it doesn't name reads the header that is its name or
    /// label.
    mapping: Option<Map<String, Value>>,
}

/// Imports a CSV file or an Excel workbook into the resource's records: `POST {panel}/{resource}/imports`,
/// a multipart form of `file` and `mapping` (see [`crate::import`]). The file is read and checked
/// during the request, off the async runtime's threads: one that is neither CSV nor a workbook, that
/// reaches a cap of the import's bytes or rows or of the panel's columns or cell bytes, that has no
/// rows, or that lacks a column that the import requires is a `422`, at the first of them and before
/// any row is written. Its rows then wait on the files disk for the queue batch that writes them, and
/// the list opens again with a toast, above the import's progress among the user's runs.
///
/// The policy's `import`, or else its `create`, must let the user import before the file is checked,
/// as a form request authorizes before it validates: each row is then authorized as the create or the
/// update that it is. Each user starts at most five imports a minute.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Redirect> {
    let resource = &panel.resource_at(&user, &slug).await?;
    start(&panel, &user, &**resource, &slug, None, &request).await
}

/// Imports a file into the related records of a relation manager's owner record, as [`store`] does
/// into a resource's: `POST {panel}/{resource}/{key}/relations/{relation}/imports`. The manager binds
/// to the owner as the owner's edit page binds it, each row is written as the manager's form writes
/// it, with the owner's key filled in, and a row that updates a record finds it among the owner's
/// related records alone. The related resource's policy decides who may import.
pub(crate) async fn store_related<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation))): Params<Segments<(String, String, String)>>,
    request: Request,
) -> laravel::Result<Redirect> {
    let manager = bind(&panel, &user, &slug, &key, &relation).await?;
    let managed = Managed::new(&key, &relation);
    start(&panel, &user, &*manager, &slug, Some(managed), &request).await
}

/// Checks that `user` may import into `resource`, the panel's resource `slug` or its relation manager
/// `manager`, then validates the request's file, reads and checks it, keeps its rows and starts the
/// import.
async fn start<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    slug: &str,
    manager: Option<Managed>,
    request: &Request,
) -> laravel::Result<Redirect> {
    let imports = resource.imports().ok_or_else(|| laravel::abort(404))?;
    let importer = imports.importer().ok_or_else(|| laravel::abort(404))?;
    if !resource.authorization().can(user, ResourceAbility::Import).await? {
        return Err(laravel::abort(403));
    }
    let input = crate::macro_support::boxed(|| async { Ok(request.validate::<StoreImport>().await?) }).await?;
    throttle(panel, &format!("halogen.imports:{}", owner(user)), START_LIMIT).await?;
    let invalid = |key: &str, replacements: &[(&str, &dyn std::fmt::Display)]| {
        laravel::Error::from(InvalidInput::new().with("file", panel.trans(key, replacements)))
    };
    let max_bytes = importer.max_bytes();
    let refused = |refused: Refused| match refused {
        Refused::Unreadable => invalid("imports.file.unreadable", &[]),
        Refused::TooLarge => invalid("imports.file.too_large", &[("max", &megabytes(max_bytes))]),
        #[cfg(feature = "xlsx")]
        Refused::TooLargeUnpacked => invalid(
            "imports.file.too_large_unpacked",
            &[(
                "max",
                &megabytes(max_bytes.saturating_mul(crate::import::MAX_UNPACKED_RATIO)),
            )],
        ),
        Refused::Empty => invalid("imports.file.empty", &[]),
        Refused::TooManyRows => invalid("imports.file.too_many_rows", &[("max", &importer.max_rows())]),
        Refused::TooManyColumns => invalid("imports.file.too_many_columns", &[("max", &MAX_COLUMNS)]),
        Refused::CellTooLong(row) => invalid("imports.file.cell_too_long", &[("row", &row)]),
    };
    if input.file.size() > max_bytes {
        return Err(refused(Refused::TooLarge));
    }
    let bytes = input.file.bytes().await?;
    let reader = importer.clone();
    let (headers, rows) = laravel::task::spawn_blocking(move || reader.read(&bytes))
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?
        .map_err(refused)?;
    let schema = resource.schema().declared().table.importer.unwrap_or_default();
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
    let files_disk = panel.files.disk.as_deref();
    let resource_place = place(slug, manager.as_ref());
    let import = QueuedImport::new(slug, user, importer, files_disk, headers, mapping, count as u64)
        .within(manager, imports.imported_rows_connection())
        .keep(rows)
        .await?;
    let id = import.id().to_owned();
    let run = imports.queue_import(user, import).await?;
    let label = resource.schema().declared().navigation_label;
    let label = panel.trans("imports.progress", &[("label", &label)]);
    crate::action::queued::follow_import(user, &id, run, label, count as u64).await?;
    dispatch_security(ImportStarted {
        panel: panel.path.to_string(),
        resource: resource_place,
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

/// `bytes` in whole megabytes of 1,048,576 bytes, and at least one, as a refused file's message says
/// them.
fn megabytes(bytes: u64) -> u64 {
    (bytes >> 20).max(1)
}

pub(crate) mod example {
    use crate::PanelId;
    use crate::tenancy::Segments;
    use laravel::http::Download;
    use laravel::prelude::*;

    use crate::export::{Csv, ExportFormat};
    use crate::http::PanelUser;
    use crate::http::handlers::relation_managers::bind;
    use crate::resource::ResourceAbility;
    use crate::{Panel, Resource};

    /// Downloads a CSV file of the import's columns, its header the columns' labels and its row their
    /// examples, every cell kept from running as a formula: `GET {panel}/{resource}/imports/example`,
    /// the dialog's "Download example CSV". The policy's import ability decides who may download it,
    /// as it does who may import.
    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments(slug)): Params<Segments<String>>,
    ) -> laravel::Result<Response> {
        let resource = &panel.resource_at(&user, &slug).await?;
        example(&**resource, &user, &slug).await
    }

    /// A relation manager's example, as [`show`] downloads a resource's: `GET
    /// {panel}/{resource}/{key}/relations/{relation}/imports/example`.
    pub(crate) async fn show_related<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation))): Params<Segments<(String, String, String)>>,
    ) -> laravel::Result<Response> {
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
        example(&*manager, &user, &relation).await
    }

    async fn example<U: PanelUser>(resource: &dyn Resource<U>, user: &U, name: &str) -> laravel::Result<Response> {
        let importer = resource
            .imports()
            .and_then(|imports| imports.importer())
            .ok_or_else(|| laravel::abort(404))?;
        if !resource.authorization().can(user, ResourceAbility::Import).await? {
            return Err(laravel::abort(403));
        }
        let labels = resource.schema().declared().table.importer.unwrap_or_default();
        let name = name.rsplit('/').next().unwrap_or(name);
        Ok(
            Download::new(format!("{name}-example.csv"), importer.example_csv(&labels))
                .content_type(Csv.content_type())
                .into_response(),
        )
    }
}

pub(crate) mod failures {
    use crate::PanelId;
    use crate::tenancy::Segments;
    use laravel::prelude::*;

    use crate::export::{Csv, ExportFormat, file_path, owner, place, workplace_owner};
    use crate::http::PanelUser;
    use crate::http::handlers::exports::files::{download, expired, is_id};
    use crate::http::handlers::relation_managers::bind;
    use crate::import::failures_name;
    use crate::panel::AnyPanel;
    use crate::relation_manager::Managed;
    use crate::resource::ResourceAbility;
    use crate::workplace::Workplace;
    use crate::{Panel, Resource};

    /// Downloads the rows that an import didn't write, with why: `GET
    /// {panel}/{resource}/imports/{import}/failures`, the link of the notification that the import
    /// sent. The file sits in the user's own directory for the panel, the tenant and the resource, so
    /// that another user's is a `404`, as is one of a resource whose records the user may no longer
    /// import, even through the URL of a resource whose records they may, and one written under
    /// another tenant or panel, even one that they still reach.
    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, import))): Params<Segments<(String, String)>>,
    ) -> laravel::Result<Response> {
        let resource = &panel.resource_at(&user, &slug).await?;
        let place = resource.identity().slug().to_owned();
        failures(&panel, &user, &**resource, &place, &slug, &import).await
    }

    /// The failures of an import into a relation manager's records, as [`show`] downloads a
    /// resource's: `GET {panel}/{resource}/{key}/relations/{relation}/imports/{import}/failures`,
    /// whose file sits in the user's directory for that manager of that owner record.
    pub(crate) async fn show_related<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, import))): Params<Segments<(String, String, String, String)>>,
    ) -> laravel::Result<Response> {
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
        let place = place(&slug, Some(&Managed::new(&key, &relation)));
        failures(&panel, &user, &*manager, &place, &relation, &import).await
    }

    /// The failures' file of `import` into `resource`, kept under `place` and downloaded as
    /// `{name}-failures.csv`.
    async fn failures<U: PanelUser>(
        panel: &AnyPanel<U>,
        user: &U,
        resource: &dyn Resource<U>,
        place: &str,
        name: &str,
        import: &str,
    ) -> laravel::Result<Response> {
        let Some(importer) = resource.imports().and_then(|imports| imports.importer()) else {
            return Err(laravel::abort(404));
        };
        if !is_id(import) || !resource.authorization().can(user, ResourceAbility::Import).await? {
            return Err(laravel::abort(404));
        }
        let path = file_path(
            &workplace_owner(&owner(user), &Workplace::current()),
            place,
            &failures_name(import),
        );
        let files_disk = importer.file_disk().or(panel.files.disk.as_deref());
        if let Some(expired) = expired(panel, &path) {
            return Ok(expired);
        }
        download(files_disk, &path, format!("{name}-failures.csv"))
            .await
            .map(|download| download.content_type(Csv.content_type()).into_response())
    }
}
