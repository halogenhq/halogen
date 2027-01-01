pub(crate) mod action_runs;
pub(crate) mod destroy;
pub(crate) mod files;
pub(crate) mod index;
pub(crate) mod panel_actions;
pub(crate) mod relationships;
pub(crate) mod runs;
pub(crate) mod search;
pub(crate) mod show;
pub(crate) mod store;
pub(crate) mod update;

use std::sync::Arc;

use laravel::http::{Method, header};
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::auth;
use super::problem;
use crate::ai::resource_server::AiCaller;
use crate::ai::{self, Operation};
use crate::panel::AnyPanel;
use crate::records::{Interface, UserRecords};
use crate::resource::{Exposure, key_segment};
use crate::version::{IfMatch, etag};
use crate::{Panel, PanelId, PanelUser, Resource};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Place {
    slug: Arc<str>,
    parent: Option<Arc<str>>,
}

impl Place {
    pub(crate) fn new(slug: &str, parent: Option<&str>) -> Self {
        Self {
            slug: slug.into(),
            parent: parent.map(Into::into),
        }
    }

    pub(crate) fn path(&self) -> String {
        match &self.parent {
            Some(parent) => format!("/{parent}/{{parent_key}}/{}", self.slug),
            None => format!("/{}", self.slug),
        }
    }

    fn whole_slug(&self, parent_key: Option<&str>) -> laravel::Result<String> {
        match (&self.parent, parent_key) {
            (None, _) => Ok(self.slug.to_string()),
            (Some(parent), Some(key)) => Ok(format!("{parent}/{}/{}", key_segment(key), self.slug)),
            (Some(_), None) => Err(laravel::abort(404)),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RouteParams {
    parent_key: Option<String>,
    pub(crate) key: Option<String>,
    pub(crate) action: Option<String>,
    pub(crate) relation: Option<String>,
    pub(crate) file: Option<String>,
}

impl RouteParams {
    pub(crate) fn key(&self) -> laravel::Result<&str> {
        self.key.as_deref().ok_or_else(|| laravel::abort(404))
    }
}

pub(crate) async fn collection<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    place: Place,
    params: RouteParams,
    request: Request,
) -> laravel::Result<Response> {
    match *request.method() {
        Method::GET | Method::HEAD => index::index(&panel, &place, params, request).await,
        Method::POST => store::store(&panel, &place, params, request).await,
        _ => Err(not_allowed("GET, HEAD, POST")),
    }
}

pub(crate) async fn record<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    place: Place,
    params: RouteParams,
    request: Request,
) -> laravel::Result<Response> {
    match *request.method() {
        Method::GET | Method::HEAD => show::show(&panel, &place, params, request).await,
        Method::PATCH => update::update(&panel, &place, params, request).await,
        Method::DELETE => destroy::destroy(&panel, &place, params, request).await,
        _ => Err(not_allowed("GET, HEAD, PATCH, DELETE")),
    }
}

pub(crate) async fn actions<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    place: Place,
    params: RouteParams,
    request: Request,
) -> laravel::Result<Response> {
    match *request.method() {
        Method::POST => action_runs::store(&panel, &place, params, request).await,
        _ => Err(not_allowed("POST")),
    }
}

pub(crate) async fn files<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    place: Place,
    params: RouteParams,
    request: Request,
) -> laravel::Result<Response> {
    match *request.method() {
        Method::GET | Method::HEAD => files::show(&panel, &place, params, request).await,
        _ => Err(not_allowed("GET, HEAD")),
    }
}

pub(crate) async fn relationships<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    place: Place,
    params: RouteParams,
    request: Request,
) -> laravel::Result<Response> {
    match *request.method() {
        Method::POST => relationships::store(&panel, &place, params, request).await,
        Method::DELETE => relationships::destroy(&panel, &place, params, request).await,
        _ => Err(not_allowed("POST, DELETE")),
    }
}

pub(crate) fn not_allowed(methods: &'static str) -> laravel::Error {
    laravel::abort(405).with_header(header::ALLOW, methods)
}

pub(crate) struct Call<'a, U> {
    pub(crate) panel: &'a AnyPanel<U>,
    pub(crate) caller: Arc<AiCaller<U>>,
    pub(crate) resource: Arc<dyn Resource<U>>,
    /// The address of the resource's records.
    url: String,
}

impl<'a, U: PanelUser> Call<'a, U> {
    // A nested resource's parent is reached first, by its scope and `view`, so that a record under another parent is a
    // `404`.
    pub(crate) async fn new(
        panel: &'a AnyPanel<U>,
        request: &Request,
        place: &Place,
        params: &RouteParams,
        operation: Operation<'_>,
    ) -> laravel::Result<Self> {
        Self::with(panel, request, place, params, |_| operation).await
    }

    pub(crate) async fn with<'o>(
        panel: &'a AnyPanel<U>,
        request: &Request,
        place: &Place,
        params: &RouteParams,
        operation: impl FnOnce(&Exposure) -> Operation<'o>,
    ) -> laravel::Result<Self> {
        let caller = auth::caller::<U>(request)?;
        let slug = place.whole_slug(params.parent_key.as_deref())?;
        let resource = panel.reached(&caller.user, &slug).await?;
        crate::resource::bind_registration(&*resource);
        let access = resource.schema().api_access();
        let operation = operation(access);
        let decision = ai::can(panel, &caller.user, &caller.grant, &*resource, access, operation, None).await?;
        auth::authorize(panel, request, decision)?;
        let path = match params.parent_key.as_deref() {
            Some(parent) => place.path().replace("{parent_key}", &key_segment(parent)),
            None => place.path(),
        };
        Ok(Self {
            panel,
            caller,
            resource,
            url: panel.url(&format!("/api{path}")),
        })
    }

    // One that reads no record is given no file's address either, so its write takes none.
    pub(crate) fn records(&self) -> UserRecords<'_, U> {
        let records = UserRecords::through(self.panel, &self.caller.user, &*self.resource, Interface::Api);
        if self.reads() { records.at(&self.url) } else { records }
    }

    // Whether the credential reads the resource's records, which an answer to a write otherwise leaves out.
    pub(crate) fn reads(&self) -> bool {
        let slug = self.resource.identity().slug();
        ai::reads(&self.caller.grant, slug, self.resource.schema().api_access())
    }

    pub(crate) fn record_url(&self, key: &str) -> String {
        format!("{}/{}", self.url, key_segment(key))
    }

    pub(crate) async fn precondition(&self, request: &Request, key: &str) -> laravel::Result<Option<Precondition>> {
        let owner = self
            .resource
            .authorization()
            .owner(&self.caller.user, crate::ResourcePage::View(key))
            .await?;
        let Some(current) = self.resource.reads().page_version(&owner).await? else {
            return Ok(None);
        };
        let header = request.header("if-match").ok_or_else(problem::precondition_required)?;
        let sent = IfMatch::parse(header).version_of(key, &current);
        Ok(Some(Precondition { sent, current }))
    }

    pub(crate) async fn stale(&self, key: &str) -> laravel::Result<Response> {
        let record = self.records().read(key).await?;
        let tag = record.version.as_ref().map(|version| etag(&record.key, version));
        let shown = self.reads().then_some(Value::Object(record.attributes));
        problem::precondition_failed(shown, tag.as_deref())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Precondition {
    pub(crate) sent: Option<Value>,
    pub(crate) current: Value,
}

impl Precondition {
    pub(crate) fn holds(&self) -> bool {
        self.sent.as_ref() == Some(&self.current)
    }
}

pub(crate) async fn body(request: &mut Request) -> laravel::Result<Map<String, Value>> {
    request.load_input().await?;
    if request.content().is_none_or(|content| content.is_empty()) {
        return Ok(Map::new());
    }
    request.json()
}
