use laravel::inertia;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::validation::InvalidInput;
use laravel::{cache, url};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::action::followed;
use crate::dialog_options::choose;
use crate::export::{ExportRequest, owner};
use crate::form::translatable::asked_locale;
use crate::hash::sha256_hex;
use crate::http::throttle;
use crate::macro_support::boxed;
use crate::relation_manager::bind_for;
use crate::relation_manager::{Managed, scoped_query};
use crate::resource::pages::refuse_read_only;
use crate::resource::{ResourceAbility, RunsOn, TableQuery};
use crate::schema::{BuiltinActionName, Status};
use crate::tenancy::{self, Segments};
use crate::{Notification, Panel, Resource};
use crate::{PanelId, PanelUser};

pub(super) const START_LIMIT: Limit = Limit::per_minute(10);

pub(super) const STREAM_LIFETIME_MINUTES: i64 = 5;

// Of two clicks on Export at once, or this many seconds apart, the first alone queues the list.
const START_LOCK_SECONDS: i64 = 10;

#[derive(Serialize, Deserialize)]
struct PendingStream {
    owner: String,
    resource: String,
    #[serde(default)]
    manager: Option<Managed>,
    request: ExportRequest,
}

#[derive(Deserialize)]
struct StoreExport {
    query: Option<String>,
    columns: Option<Vec<String>>,
    format: Option<String>,
    keys: Option<Vec<String>>,
    #[serde(default)]
    except: Vec<String>,
    options: Option<Map<String, Value>>,
}

// A `POST`, since `PreventRequestForgery` lets every `GET` through and a cross-site page could start one. Counting may
// take long enough for the panel's access rule to change, so it is checked again before the batch.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments(slug)): Params<Segments<String>>,
    request: Request,
) -> laravel::Result<Response> {
    let resource = &panel.list_at(&user, &slug).await?;
    // A cluster's resource answers under the cluster's prefix, and its links carry its whole slug.
    let slug = resource.identity().list_path().into_owned();
    boxed(|| start(&panel, &user, &**resource, slug, None, request)).await
}

// The manager binds to the owner as the owner's edit page binds it.
pub(crate) async fn store_related<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    Params(Segments((slug, key, relation))): Params<Segments<(String, String, String)>>,
    request: Request,
) -> laravel::Result<Response> {
    let manager = bind_for(
        &panel,
        &user,
        &slug,
        (&key, &relation),
        BuiltinActionName::Export.as_str(),
    )
    .await?;
    let managed = Managed::new(&key, &relation);
    boxed(|| start(&panel, &user, &*manager, slug, Some(managed), request)).await
}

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
    refuse_read_only(resource, user, "export", RunsOn::NoRecord).await?;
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
        query: TableQuery {
            locale: asked_locale(&page_query),
            ..TableQuery::parse(&query_string).apply_defaults(&resource.schema().declared().table, &query_string)
        },
        columns: input.columns,
        format: input.format,
        keys: input.keys,
        except: input.except,
        options: choose(exports.options_form(), user, input.options).await?,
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
    let place = panel.url(&format!("/{slug}"));
    let started = sha256_hex(serde_json::to_vec(&(owner(user), place, &manager, &export_request))?);
    let lock = cache::lock(
        &format!("halogen.exports.start:{started}"),
        START_LOCK_SECONDS.seconds(),
    )?;
    if lock.acquire().await? {
        let queued = export.into_queued(&slug, user, panel.files.disk.as_deref(), manager);
        let label = resource.schema().declared().navigation_label;
        let label = panel.trans("exports.dialog.heading", &[("label", &label)]);
        let run = queued.followed();
        let started = followed::start::<U, _>(&run, label, 0, exports.queue_export(user, queued), |()| None);
        if let Err(error) = started.await {
            lock.release().await?;
            return Err(error);
        }
    }
    Ok(to_page.into_response())
}

fn stream_key(token: &str) -> String {
    format!("halogen.exports.stream:{token}")
}

pub(crate) mod streams {
    use crate::tenancy::Segments;
    use crate::{PanelId, PanelUser};
    use laravel::cache;
    use laravel::prelude::*;

    use super::{PendingStream, stream_key};
    use crate::Panel;
    use crate::events::{ExportDownloaded, dispatch_security};
    use crate::export::{owner, place};
    use crate::relation_manager::reach;
    use crate::schema::BuiltinActionName;

    // The records are read again in the user's scope, and the panel's access rule checked, before the first byte.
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
        let resource = reach(
            &panel,
            &user,
            &slug,
            pending.manager.as_ref(),
            BuiltinActionName::Export.as_str(),
        )
        .await?;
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
    use crate::panel::AnyPanel;
    use crate::tenancy::Segments;
    use crate::{PanelId, PanelUser};
    use laravel::inertia::{self, Props};
    use laravel::prelude::*;
    use laravel::storage::FileResponse;
    use laravel::str::Ulid;

    use crate::events::{ExportDownloaded, dispatch_security};
    use crate::export::{file_path, owner, place, workplace_owner};
    use crate::form::disk;
    use crate::relation_manager::Managed;
    use crate::relation_manager::bind_for;
    use crate::resource::ResourceAbility;
    use crate::schema::props::PageError;
    use crate::schema::{BuiltinActionName, PageComponent};
    use crate::workplace::Workplace;
    use crate::{Panel, Resource};

    // Another user's file is a `404`, as is one of a resource whose records the user may no longer export, even through
    // another resource's URL.
    pub(crate) async fn show<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, file))): Params<Segments<(String, String)>>,
    ) -> laravel::Result<Response> {
        let resource = &panel.list_at(&user, &slug).await?;
        let place = resource.identity().list_path();
        let name = slug.rsplit('/').next().unwrap_or(&slug);
        file_download(&panel, &user, &**resource, &place, name, file).await
    }

    pub(crate) async fn show_related<U: PanelUser, I: PanelId>(
        panel: Inject<Panel<U, I>>,
        Authenticated(user): Authenticated<U>,
        Params(Segments((slug, key, relation, file))): Params<Segments<(String, String, String, String)>>,
    ) -> laravel::Result<Response> {
        let manager = bind_for(
            &panel,
            &user,
            &slug,
            (&key, &relation),
            BuiltinActionName::Export.as_str(),
        )
        .await?;
        let place = place(&slug, Some(&Managed::new(&key, &relation)));
        file_download(&panel, &user, &*manager, &place, &relation, file).await
    }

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
        // A file of a format that the export no longer offers takes the media type that its disk gives it.
        let content_type = resource
            .exports()
            .and_then(|exports| exports.export_content_type(&extension));
        Ok(match content_type {
            Some(content_type) => download.content_type(content_type).into_response(),
            None => download.into_response(),
        })
    }

    fn is_extension(extension: &str) -> bool {
        !extension.is_empty()
            && extension
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    }

    pub(crate) fn is_id(id: &str) -> bool {
        id.len() == 26 && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
    }

    // The framework's error pages tell a `410` by its reason alone, so the panel renders its own.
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

    pub(crate) async fn download(files: Option<&str>, path: &str, name: String) -> laravel::Result<FileResponse> {
        let disk = disk(files)?;
        if !disk.exists(path).await? {
            return Err(laravel::abort(404));
        }
        Ok(disk.download(path)?.name(name))
    }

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

fn stream_params(slug: String, token: String) -> Vec<(&'static str, String)> {
    tenancy::with_tenant([("resource", slug), ("token", token)])
}
