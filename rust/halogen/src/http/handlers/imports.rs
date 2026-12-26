use std::marker::PhantomData;

use laravel::http::{Middleware, Next, UploadedFile};
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::{InvalidInput, Rule, Rules};
use laravel::workflow::Status as RunStatus;
use serde_json::{Map, Value};

use crate::action::queued::follow_import;
use crate::dialog_options::choose;
use crate::events::{ImportStarted, dispatch_security};
use crate::export::{owner, place};
use crate::form::Wording;
use crate::http::handlers::exports::files::is_id;
use crate::http::middleware::request_user;
use crate::http::throttle;
use crate::import::{MAX_COLUMNS, QueuedImport, Refused, import_run, in_turn, is_kept, list_key, retry_path, work_of};
use crate::macro_support::enqueue;
use crate::panel::AnyPanel;
use crate::relation_manager::{Managed, bind_for, reach};
use crate::resource::ResourceAbility;
use crate::schema::{BuiltinActionName, Status};
use crate::tenancy::Segments;
use crate::workplace::Workplace;
use crate::{Notification, Panel, Resource};
use crate::{PanelId, PanelUser};

const START_LIMIT: Limit = Limit::per_minute(5);

#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
pub(crate) struct StoreImport {
    file: UploadedFile,
    mapping: Option<Map<String, Value>>,
    // As JSON, since a form's body would send each value as text.
    options: Option<String>,
}

impl StoreImport {
    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        let words = Wording::current().await;
        Ok(rules.field(
            "file",
            [
                words.rule("validation.required", Rule::required()),
                words.rule("validation.file", Rule::file()),
                words.rule("validation.extensions", Rule::extensions(["csv", "txt", "xlsx"])),
            ],
        ))
    }
}

// The route's middleware, which asks the policy and counts the start before the body, so that a user whom the import
// refuses or who has started too many sends no file.
pub(crate) struct AuthorizeImport<U, I>(PhantomData<fn() -> (U, I)>);

impl<U, I> AuthorizeImport<U, I> {
    pub(crate) const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<U: PanelUser, I: PanelId> Middleware for AuthorizeImport<U, I> {
    fn handle(&self, request: Request, next: Next) -> impl Future<Output = laravel::Result<Response>> + Send {
        crate::macro_support::boxed(move || async move {
            let panel = laravel::resolve::<Panel<U, I>>().await?;
            let user = request_user::<U>(&request).await?.ok_or_else(|| laravel::abort(403))?;
            let (slug, manager) = match request.current_route().and_then(|route| route.param("relation")) {
                Some(_) => {
                    let Segments((slug, key, relation)) = Segments::<(String, String, String)>::of(&request)?;
                    (slug, Some(Managed::new(&key, &relation)))
                }
                None => (Segments::<String>::of(&request)?.0, None),
            };
            crate::macro_support::boxed(|| async {
                let resource = reach(
                    &panel,
                    &user,
                    &slug,
                    manager.as_ref(),
                    BuiltinActionName::Import.as_str(),
                )
                .await?;
                if resource.imports().and_then(|imports| imports.importer()).is_none() {
                    return Err(laravel::abort(404));
                }
                if !resource.authorization().can(&user, ResourceAbility::Import).await? {
                    return Err(laravel::abort(403));
                }
                throttle(&panel, &format!("halogen.imports:{}", owner(&user)), START_LIMIT).await
            })
            .await?;
            Ok(next.run(request).await)
        })
    }
}

// The file is read off the async runtime's threads, and checked before any row is written.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Redirect> {
    let resource = &panel.resource_at(&user, &slug).await?;
    start(&panel, &user, &**resource, &slug, None, &request).await
}

// Each row is written as the manager's form writes it, with the owner's key, and finds records among the owner's
// related ones alone.
pub(crate) async fn store_related<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation))): Params<Segments<(String, String, String)>>,
    request: Request,
) -> laravel::Result<Redirect> {
    let manager = bind_for(
        &panel,
        &user,
        &slug,
        (&key, &relation),
        BuiltinActionName::Import.as_str(),
    )
    .await?;
    let managed = Managed::new(&key, &relation);
    start(&panel, &user, &*manager, &slug, Some(managed), &request).await
}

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
    let input = crate::macro_support::boxed(|| async { Ok(request.validate::<StoreImport>().await?) }).await?;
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
    let options = input.options.as_deref().map(serde_json::from_str).transpose();
    let options = options.map_err(|_| laravel::abort_with(400, "The import's options aren't a JSON object."))?;
    let options = choose(importer.options_form(), user, options).await?;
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
                    .map_or(name.as_str(), |column| column.label.as_str());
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
        .choosing(options)
        .keep(rows)
        .await?;
    let id = import.id().to_owned();
    let run = in_turn(&import.unique_key(), |going| async move {
        if going.is_some() {
            import.discard().await?;
            return Err(QueuedImport::already_running::<U>().await?);
        }
        imports.queue_import(user, import).await
    })
    .await?;
    let label = resource.schema().declared().navigation_label;
    let label = panel.trans("imports.progress", &[("label", &label)]);
    let retry = panel.url(&retry_path(&resource_place, &id));
    follow_import(user, &id, run, label, count as u64, retry).await?;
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

pub(crate) async fn retry<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, import))): Params<Segments<(String, String)>>,
) -> laravel::Result<Redirect> {
    let resource = &panel.resource_at(&user, &slug).await?;
    let place = resource.identity().slug().to_owned();
    resume(&panel, &user, &**resource, &place, &import).await
}

pub(crate) async fn retry_related<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation, import))): Params<Segments<(String, String, String, String)>>,
) -> laravel::Result<Redirect> {
    let manager = bind_for(
        &panel,
        &user,
        &slug,
        (&key, &relation),
        BuiltinActionName::Import.as_str(),
    )
    .await?;
    let place = place(&slug, Some(&Managed::new(&key, &relation)));
    resume(&panel, &user, &*manager, &place, &import).await
}

// A run of another user's, panel's, tenant's or resource's is a `404`. Of two clicks at once, the store retries the
// run once, and a run that waits for another import into its list stays among the user's runs.
async fn resume<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    place: &str,
    import: &str,
) -> laravel::Result<Redirect> {
    let importer = resource
        .imports()
        .and_then(|imports| imports.importer())
        .ok_or_else(|| laravel::abort(404))?;
    if !resource.authorization().can(user, ResourceAbility::Import).await? {
        return Err(laravel::abort(403));
    }
    if !is_id(import) {
        return Err(laravel::abort(404));
    }
    throttle(panel, &format!("halogen.imports:{}", owner(user)), START_LIMIT).await?;
    let list = list_key(&owner(user), &Workplace::current(), place);
    let run = import_run(import)
        .await?
        .filter(|run| run.list == list)
        .ok_or_else(|| laravel::abort(404))?;
    let work = work_of(&owner(user), place, import);
    if !is_kept(importer.file_disk().or(panel.files.disk.as_deref()), &work).await? {
        return not_resumed(panel);
    }
    let is_resumed = match run.status {
        RunStatus::Failed => {
            let (is_resumed, waits) = in_turn(&list, |going| async move {
                let is_resumed = match going {
                    Some(going) => going == run.id,
                    None => enqueue(laravel::workflow::retry(run.id)).await?,
                };
                Ok((is_resumed, going.is_some() && !is_resumed))
            })
            .await?;
            if is_resumed || waits {
                let label = resource.schema().declared().navigation_label;
                let label = panel.trans("imports.progress", &[("label", &label)]);
                let retry = panel.url(&retry_path(place, import));
                follow_import(user, import, run.id, label, run.rows, retry).await?;
            }
            if waits {
                return Err(QueuedImport::already_running::<U>().await?);
            }
            is_resumed
        }
        status => !status.has_ended(),
    };
    if !is_resumed {
        return not_resumed(panel);
    }
    Notification::new(panel.trans("imports.retried.title", &[]))
        .body(panel.trans("imports.retried.body", &[]))
        .status(Status::Info)
        .send()?;
    Ok(Redirect::back())
}

fn not_resumed<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<Redirect> {
    Notification::new(panel.trans("imports.not_resumed.title", &[]))
        .body(panel.trans("imports.not_resumed.body", &[]))
        .status(Status::Warning)
        .send()?;
    Ok(Redirect::back())
}

fn megabytes(bytes: u64) -> u64 {
    (bytes >> 20).max(1)
}

pub(crate) mod example {
    use crate::tenancy::Segments;
    use crate::{PanelId, PanelUser};
    use laravel::http::Download;
    use laravel::prelude::*;

    use crate::export::{Csv, ExportFormat};
    use crate::relation_manager::bind_for;
    use crate::resource::ResourceAbility;
    use crate::schema::BuiltinActionName;
    use crate::{Panel, Resource};

    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments(slug)): Params<Segments<String>>,
    ) -> laravel::Result<Response> {
        let resource = &panel.resource_at(&user, &slug).await?;
        example(&**resource, &user, &slug).await
    }

    pub(crate) async fn show_related<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation))): Params<Segments<(String, String, String)>>,
    ) -> laravel::Result<Response> {
        let manager = bind_for(
            &panel,
            &user,
            &slug,
            (&key, &relation),
            BuiltinActionName::Import.as_str(),
        )
        .await?;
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
    use crate::tenancy::Segments;
    use crate::{PanelId, PanelUser};
    use laravel::prelude::*;

    use crate::export::{Csv, ExportFormat, file_path, owner, place, workplace_owner};
    use crate::http::handlers::exports::files::{download, expired, is_id};
    use crate::import::failures_name;
    use crate::panel::AnyPanel;
    use crate::relation_manager::Managed;
    use crate::relation_manager::bind_for;
    use crate::resource::ResourceAbility;
    use crate::schema::BuiltinActionName;
    use crate::workplace::Workplace;
    use crate::{Panel, Resource};

    // Another user's file is a `404`, as is one of a resource whose records the user may no longer import, or one
    // written under another tenant or panel.
    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, import))): Params<Segments<(String, String)>>,
    ) -> laravel::Result<Response> {
        let resource = &panel.resource_at(&user, &slug).await?;
        let place = resource.identity().slug().to_owned();
        failures(&panel, &user, &**resource, &place, &slug, &import).await
    }

    pub(crate) async fn show_related<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, import))): Params<Segments<(String, String, String, String)>>,
    ) -> laravel::Result<Response> {
        let manager = bind_for(
            &panel,
            &user,
            &slug,
            (&key, &relation),
            BuiltinActionName::Import.as_str(),
        )
        .await?;
        let place = place(&slug, Some(&Managed::new(&key, &relation)));
        failures(&panel, &user, &*manager, &place, &relation, &import).await
    }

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
