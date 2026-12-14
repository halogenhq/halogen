use laravel::inertia;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::InvalidInput;
use laravel::{cache, url};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::PanelId;
use crate::export::{ExportRequest, owner};
use crate::http::handlers::relation_managers::bind;
use crate::http::{PanelUser, throttle};
use crate::relation_manager::{Managed, scoped_query};
use crate::resource::{ResourceAbility, TableQuery};
use crate::schema::Status;
use crate::tenancy::{self, Segments};
use crate::{Notification, Panel, Resource};

/// Exports one user starts a minute, across the panel's resources.
const START_LIMIT: Limit = Limit::per_minute(10);

/// How long the link to a streamed export works, once.
const STREAM_LIFETIME_MINUTES: i64 = 5;

/// A streamed export that a user started and hasn't downloaded yet, which its one-time link names.
#[derive(Serialize, Deserialize)]
struct PendingStream {
    owner: String,
    resource: String,
    #[serde(default)]
    manager: Option<Managed>,
    request: ExportRequest,
}

/// The body of `POST {resource}/exports`, as the export's dialog sends it.
#[derive(Deserialize)]
struct StoreExport {
    query: Option<String>,
    columns: Option<Vec<String>>,
    format: Option<String>,
    keys: Option<Vec<String>>,
    #[serde(default)]
    except: Vec<String>,
}

/// Starts an export of the list's records: `POST {panel}/{resource}/exports`, with the list's query
/// string, the same as the list page's, as `query` in the body, the names of the chosen `columns`,
/// the `format`, and the `keys` of the selected records for [`ExportBulkAction`], or with every
/// matching record selected, the `except` keys of those deselected since. It selects the
/// records as the list does: its search, filters, tab and sort, with the table's defaults (see
/// [`crate::export`]), and of those the selected ones. A write, so that a cross-site page can't start
/// one: `PreventRequestForgery` lets every `GET` through. A user whom the policy doesn't let export
/// gets a `403`, before anything else is read. Each user starts at most ten a minute. A table that is
/// read-only for the user exports nothing, with a `403`, unless the list offers the export.
///
/// A list within the export's row cap streams a CSV file during the request: the answer sends the
/// browser to a signed link, which works once, within five minutes, for the user who started it. A
/// list that matches more records than the row cap, an export that is always queued and an XLSX
/// file run over a queue batch instead: the list opens again with a toast, and a database
/// notification links the user to the file once it is written. Without the panel's database
/// notifications, a list above the row cap isn't exported, and the toast asks to narrow it. The
/// panel's access rule is checked again before the batch, since counting the records may have taken
/// long enough for it to change.
///
/// [`ExportBulkAction`]: crate::export::ExportBulkAction
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = &panel.resource_at(&user, &slug).await?;
    // A cluster's resource answers under the cluster's prefix, and its links carry its whole slug.
    let slug = resource.identity().slug().to_owned();
    start(&panel, &user, &**resource, slug, None, request).await
}

/// Starts an export of the related records of a relation manager's owner record, as [`store`] does
/// of a resource's list: `POST {panel}/{resource}/{key}/relations/{relation}/exports`, with the owner
/// page's query string as `query`, whose keys under the relation, such as `posts[search]`, are the
/// manager's table's. The manager binds to the owner as the owner's edit page binds it, and exports
/// the owner's related records alone, under the related resource's policy. The page goes back once
/// the export is queued or refused.
pub(crate) async fn store_related<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation))): Params<Segments<(String, String, String)>>,
    request: Request,
) -> laravel::Result<Response> {
    let manager = bind(&panel, &user, &slug, &key, &relation).await?;
    let managed = Managed::new(&key, &relation);
    start(&panel, &user, &*manager, slug, Some(managed), request).await
}

/// Starts the export of `resource`, the panel's resource `slug` or its relation manager `manager`.
async fn start<U: PanelUser, I: PanelId>(
    panel: &Panel<U, I>,
    user: &U,
    resource: &dyn Resource<U>,
    slug: String,
    manager: Option<Managed>,
    mut request: Request,
) -> laravel::Result<Response> {
    if !resource.authorization().can(user, ResourceAbility::Export).await? {
        return Err(laravel::abort(403));
    }
    let exports = resource.exports().ok_or_else(|| laravel::abort(404))?;
    super::resources::refuse_read_only(resource, user, "export", super::resources::Run::NoRecord).await?;
    request.load_input().await?;
    let input: Map<String, Value> = request.parse()?;
    let input: StoreExport = serde_json::from_value(Value::Object(input))
        .map_err(|_| InvalidInput::new().with("format", panel.trans("exports.format.unknown", &[])))?;
    throttle(panel, &format!("halogen.exports:{}", owner(user)), START_LIMIT).await?;
    let page_query = input.query.unwrap_or_default();
    let query_string = match &manager {
        Some(manager) => scoped_query(&page_query, &manager.relation),
        None => page_query.clone(),
    };
    let export_request = ExportRequest {
        query: TableQuery::parse(&query_string).apply_defaults(&resource.schema().declared().table, &query_string),
        columns: input.columns,
        format: input.format,
        keys: input.keys,
        except: input.except,
    };
    let export = exports
        .export(user, export_request.clone())
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let back = || match (&manager, page_query.as_str()) {
        (Some(_), _) => Redirect::back(),
        (None, "") => Redirect::to(panel.url(&format!("/{slug}"))),
        (None, query) => Redirect::to(panel.url(&format!("/{slug}?{query}"))),
    };
    if !export.is_queued() {
        let token = laravel::str::ulid().to_string();
        let pending = PendingStream {
            owner: owner(user),
            resource: slug.clone(),
            manager,
            request: export_request,
        };
        cache::put(&stream_key(&token), pending, STREAM_LIFETIME_MINUTES.minutes()).await?;
        let link = url::temporary_signed_route(
            streams::show::<U, I>,
            STREAM_LIFETIME_MINUTES.minutes(),
            stream_params(slug, token),
        )?;
        return Ok(inertia::location(link)?.into_response());
    }
    // An export that may queue whatever its size needs the notifications to boot, so only a list
    // above the row cap gets here without them.
    if panel.notifications.database.is_none() {
        let (rows, cap) = (export.rows(), export.row_cap());
        Notification::new(panel.trans("exports.too_many_rows.title", &[]))
            .body(panel.trans("exports.too_many_rows.body", &[("rows", &rows), ("max", &cap)]))
            .status(Status::Danger)
            .send()?;
        return Ok(back().into_response());
    }
    panel.access.rule.check(user).await?.authorize()?;
    let to_page = back();
    let queued = export.into_queued(&slug, user, panel.files.disk.as_deref(), manager);
    exports.queue_export(user, queued).await?;
    Notification::new(panel.trans("exports.queued.title", &[]))
        .body(panel.trans("exports.queued.body", &[]))
        .status(Status::Info)
        .send()?;
    Ok(to_page.into_response())
}

/// The cache key of the streamed export that the link `token` names.
fn stream_key(token: &str) -> String {
    format!("halogen.exports.stream:{token}")
}

pub(crate) mod streams {
    use crate::PanelId;
    use crate::tenancy::Segments;
    use laravel::cache;
    use laravel::prelude::*;

    use super::{PendingStream, stream_key};
    use crate::Panel;
    use crate::events::{ExportDownloaded, dispatch_security};
    use crate::export::{owner, place};
    use crate::http::PanelUser;
    use crate::relation_manager::reach;

    /// Streams the file of an export that [`store`](super::store) started: `GET
    /// {panel}/{resource}/exports/streams/{token}`, behind `ValidateSignature`. The link works once,
    /// for the user who started the export: a second visit, another user's or one through another
    /// resource's URL is a `404`. The records are read again, in the user's scope, under the policy's
    /// export ability, and the panel's access rule is checked before the first byte. A relation
    /// manager's export binds the manager to its owner record again first.
    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, token))): Params<Segments<(String, String)>>,
    ) -> laravel::Result<Response> {
        let key = stream_key(&token);
        // Another user's visit leaves the link to its owner. The owner's takes it, once: of visits at
        // the same time, only the one whose delete removes the entry goes on.
        let pending = cache::get::<PendingStream>(&key)
            .await?
            .filter(|pending| pending.owner == owner(&user) && pending.resource == slug)
            .ok_or_else(|| laravel::abort(404))?;
        if !cache::forget(&key).await? {
            return Err(laravel::abort(404));
        }
        let resource = reach(&panel, &user, &slug, pending.manager.as_ref()).await?;
        let export = resource
            .exports()
            .ok_or_else(|| laravel::abort(404))?
            .export(&user, pending.request)
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        panel.access.rule.check(&user).await?.authorize()?;
        dispatch_security(ExportDownloaded {
            panel: panel.path.to_string(),
            resource: place(&slug, pending.manager.as_ref()),
            actor: serde_json::to_value(user.auth_id())?,
            file: None,
        })
        .await;
        let name = match &pending.manager {
            Some(manager) => manager.relation.as_str(),
            None => slug.rsplit('/').next().unwrap_or(&slug),
        };
        let file = format!("{name}.{}", export.format().extension());
        Ok(export.download(file).into_response())
    }
}

pub(crate) mod files {
    use crate::PanelId;
    use crate::panel::AnyPanel;
    use crate::tenancy::Segments;
    use laravel::http::Download;
    use laravel::inertia::{self, Props};
    use laravel::prelude::*;
    use laravel::str::Ulid;

    use crate::events::{ExportDownloaded, dispatch_security};
    use crate::export::{file_path, owner, place, workplace_owner};
    use crate::form::disk;
    use crate::http::PanelUser;
    use crate::http::handlers::relation_managers::bind;
    use crate::relation_manager::Managed;
    use crate::resource::ResourceAbility;
    use crate::schema::PageComponent;
    use crate::schema::props::PageError;
    use crate::workplace::Workplace;
    use crate::{Panel, Resource};

    /// Downloads a file that a queued export wrote: `GET {panel}/{resource}/exports/{file}`, the link
    /// of the notification that the export sent. The file sits in the user's own directory for the
    /// resource, so that another user's file is a `404`, as is one of a resource whose records the user
    /// may no longer export, even through the URL of a resource whose records they may.
    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, file))): Params<Segments<(String, String)>>,
    ) -> laravel::Result<Response> {
        let resource = &panel.resource_at(&user, &slug).await?;
        let place = resource.identity().slug().to_owned();
        file_download(&panel, &user, &**resource, &place, &slug, file).await
    }

    /// Downloads a file that a relation manager's queued export wrote, as [`show`] does a
    /// resource's: `GET {panel}/{resource}/{key}/relations/{relation}/exports/{file}`, whose file sits
    /// in the user's directory for that manager of that owner record.
    pub(crate) async fn show_related<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, file))): Params<Segments<(String, String, String, String)>>,
    ) -> laravel::Result<Response> {
        let manager = bind(&panel, &user, &slug, &key, &relation).await?;
        let place = place(&slug, Some(&Managed::new(&key, &relation)));
        file_download(&panel, &user, &*manager, &place, &relation, file).await
    }

    /// The export's `file` of `resource`, kept under `place` and downloaded as `{name}.{extension}`.
    async fn file_download<U: PanelUser>(
        panel: &AnyPanel<U>,
        user: &U,
        resource: &dyn Resource<U>,
        place: &str,
        name: &str,
        file: String,
    ) -> laravel::Result<Response> {
        let extension = match file.split_once('.') {
            Some((id, extension)) if is_id(id) && is_extension(extension) => extension.to_owned(),
            _ => return Err(laravel::abort(404)),
        };
        if !resource.authorization().can(user, ResourceAbility::Export).await? {
            return Err(laravel::abort(404));
        }
        let path = file_path(&workplace_owner(&owner(user), &Workplace::current()), place, &file);
        if let Some(expired) = expired(panel, &path) {
            return Ok(expired);
        }
        let download = download(
            resource
                .exports()
                .and_then(|exports| exports.export_file_disk())
                .or(panel.files.disk.as_deref()),
            &path,
            format!("{name}.{extension}"),
        )
        .await?;
        dispatch_security(ExportDownloaded {
            panel: panel.path.to_string(),
            resource: place.to_owned(),
            actor: serde_json::to_value(user.auth_id())?,
            file: Some(file),
        })
        .await;
        // A file of a format that the export no longer offers takes the media type of its name.
        let content_type = resource
            .exports()
            .and_then(|exports| exports.export_content_type(&extension));
        Ok(match content_type {
            Some(content_type) => download.content_type(content_type).into_response(),
            None => download.into_response(),
        })
    }

    /// Whether `extension` is one that a format names its files with, as `csv` or `jsonl`.
    fn is_extension(extension: &str) -> bool {
        !extension.is_empty()
            && extension
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    }

    /// Whether `id` is a ULID, as the panel names the files it writes.
    pub(crate) fn is_id(id: &str) -> bool {
        id.len() == 26 && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
    }

    /// The error page that says that the file at `path` expired, a `410`, when it is older than the
    /// panel's `exports_retention`, which its ULID name dates, whether or not `halogen:prune` deleted
    /// it yet. The framework's error pages tell a `410` by its reason alone, so the panel renders its
    /// own.
    pub(crate) fn expired<U: PanelUser>(panel: &AnyPanel<U>, path: &str) -> Option<Response> {
        if !is_expired(path, panel.files.exports_retention) {
            return None;
        }
        let days = (panel.files.exports_retention + 86_399) / 86_400;
        let error = PageError {
            status: 410,
            message: panel.trans("exports.expired", &[("days", &days)]),
        };
        Some(
            inertia::render(PageComponent::Error, Props::new().with("error", error))
                .with_status(410)
                .without_ssr()
                .into_response(),
        )
    }

    /// The download of the file at `path` of the files disk `files`, named `name`, streamed from the
    /// disk whatever its size. A `404` when there is none.
    pub(crate) async fn download(files: Option<&str>, path: &str, name: String) -> laravel::Result<Download> {
        let disk = disk(files)?;
        if !disk.exists(path).await? {
            return Err(laravel::abort(404));
        }
        Ok(Download::try_stream(name, disk.read_stream(path).await?.stream))
    }

    /// Whether the file at `path`, whose name starts with the ULID that the panel named it with, was
    /// written more than `retention` seconds ago.
    fn is_expired(path: &str, retention: i64) -> bool {
        let id = path
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .get(..26)
            .unwrap_or_default();
        let Ok(id) = id.parse::<Ulid>() else {
            return false;
        };
        let written = i64::try_from(id.timestamp_ms()).unwrap_or(i64::MAX);
        laravel::now().timestamp().as_millisecond() - written > retention * 1000
    }
}

/// The named parameters of an export's stream, under the request's tenant when it has one.
fn stream_params(slug: String, token: String) -> Vec<(&'static str, String)> {
    tenancy::with_tenant([("resource", slug), ("token", token)])
}
