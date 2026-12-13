//! The handlers of the panel's API, each behind [`AuthenticateApi`](super::auth::AuthenticateApi),
//! whose caller they read with [`caller`](super::auth::caller).
//!
//! A resource answers under its own fixed path, which [`Place`] names, and each of its paths takes
//! every method, which [`collection`], [`record`], [`actions`] and [`relationships`] hand to the
//! operation's handler: an operation that the resource's `ApiAccess` doesn't open is the same `404`
//! as a resource that opens nothing, past the credential's check, and a method that no resource takes
//! on such a path a `405`.

pub(crate) mod action_runs;
pub(crate) mod destroy;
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
use super::etag::{IfMatch, etag};
use super::problem;
use crate::ai::resource_server::AiCaller;
use crate::ai::{self, Operation};
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::exposed::{Exposed, Interface};
use crate::resource::{Exposure, RecordPage, key_segment};
use crate::{Panel, PanelId, Resource};

/// Where a resource answers under the API: at its slug, or a nested resource under its parent's
/// records, `/{parent}/{parent_key}/{slug}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Place {
    slug: Arc<str>,
    parent: Option<Arc<str>>,
}

impl Place {
    /// The place of the resource at `slug`, under the records of the resource at `parent`, if any.
    pub(crate) fn new(slug: &str, parent: Option<&str>) -> Self {
        Self {
            slug: slug.into(),
            parent: parent.map(Into::into),
        }
    }

    /// The path of the resource's records under the API.
    pub(crate) fn path(&self) -> String {
        match &self.parent {
            Some(parent) => format!("/{parent}/{{parent_key}}/{}", self.slug),
            None => format!("/{}", self.slug),
        }
    }

    /// The resource's whole slug under the parent record whose route key is `parent_key`, as
    /// [`AnyPanel::resource_at`] binds it.
    fn whole_slug(&self, parent_key: Option<&str>) -> laravel::Result<String> {
        match (&self.parent, parent_key) {
            (None, _) => Ok(self.slug.to_string()),
            (Some(parent), Some(key)) => Ok(format!("{parent}/{}/{}", key_segment(key), self.slug)),
            (Some(_), None) => Err(laravel::abort(404)),
        }
    }
}

/// The parameters of a resource's routes, past the tenant's.
#[derive(Debug, Clone, Default, Deserialize)]
pub(crate) struct RouteParams {
    parent_key: Option<String>,
    pub(crate) key: Option<String>,
    pub(crate) action: Option<String>,
    pub(crate) relation: Option<String>,
}

impl RouteParams {
    /// The record's route key, which the record's routes hold.
    pub(crate) fn key(&self) -> laravel::Result<&str> {
        self.key.as_deref().ok_or_else(|| laravel::abort(404))
    }
}

/// `GET` and `POST` on a resource's records: its list and its create.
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

/// `GET`, `PATCH` and `DELETE` on one of a resource's records: its read, its update and its delete.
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

/// `POST` on one of a resource's actions: its run.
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

/// `POST` and `DELETE` on the records that one of a record's relation managers relates: linking
/// and unlinking them.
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

/// The `405` of a method that the path never takes, with the methods that it does.
pub(crate) fn not_allowed(methods: &'static str) -> laravel::Error {
    laravel::abort(405).with_header(header::ALLOW, methods)
}

/// One call to a resource through the API: the panel, the caller, and the resource, bound under its
/// parent record when it is nested.
pub(crate) struct Call<'a, U> {
    pub(crate) panel: &'a AnyPanel<U>,
    pub(crate) caller: Arc<AiCaller<U>>,
    pub(crate) resource: Arc<dyn Resource<U>>,
}

impl<'a, U: PanelUser> Call<'a, U> {
    /// The resource at `place` for the request's caller, once [`ai::can`] lets them ask `operation`
    /// of it: a nested resource under the parent record that `params` names, which the parent's
    /// scope and `view` reach first, so that a record under another parent is a `404`.
    ///
    /// # Errors
    ///
    /// A `404` for a parent record outside the user's scope or an operation that the resource's
    /// `ApiAccess` doesn't open, and a `403` for a scope that the credential lacks or a policy that
    /// denies the user (see [`auth::authorize`]).
    pub(crate) async fn new(
        panel: &'a AnyPanel<U>,
        request: &Request,
        place: &Place,
        params: &RouteParams,
        operation: Operation<'_>,
    ) -> laravel::Result<Self> {
        Self::with(panel, request, place, params, |_| operation).await
    }

    /// The resource at `place` for the request's caller, as [`new`](Self::new) finds it, once
    /// [`ai::can`] lets them ask the operation that `operation` tells from what the resource opens.
    ///
    /// # Errors
    ///
    /// As [`new`](Self::new).
    pub(crate) async fn with<'o>(
        panel: &'a AnyPanel<U>,
        request: &Request,
        place: &Place,
        params: &RouteParams,
        operation: impl FnOnce(&Exposure) -> Operation<'o>,
    ) -> laravel::Result<Self> {
        let caller = auth::caller::<U>(request)?;
        let slug = place.whole_slug(params.parent_key.as_deref())?;
        let resource = panel.resource_at(&caller.user, &slug).await?;
        crate::resource::bind_registration(&*resource);
        let access = resource.schema().api_access();
        let operation = operation(access);
        let decision = ai::can(&caller.user, &caller.grant, &*resource, access, operation, None).await?;
        auth::authorize(panel, request, decision)?;
        Ok(Self {
            panel,
            caller,
            resource,
        })
    }

    /// The resource's records as the caller reaches them through the API.
    pub(crate) fn exposed(&self) -> Exposed<'_, U> {
        Exposed::new(self.panel, &self.caller.user, &*self.resource, Interface::Api)
    }

    /// The URL of the record whose route key is `key`, under the API and the request's tenant.
    pub(crate) fn record_url(&self, place: &Place, params: &RouteParams, key: &str) -> String {
        let path = match params.parent_key.as_deref() {
            Some(parent) => place.path().replace("{parent_key}", &key_segment(parent)),
            None => place.path(),
        };
        self.panel.url(&format!("/api{path}/{}", key_segment(key)))
    }

    /// The version of the record whose route key is `key` that the request's `If-Match` names, with
    /// the record's version now: the request may write when the two are equal. None for a resource
    /// that checks no version (D24), which takes no `If-Match`.
    ///
    /// # Errors
    ///
    /// A `428` without `If-Match`, a `404` for a key outside the user's scope, and a `403` when the
    /// resource's policy doesn't let the user view the record.
    pub(crate) async fn precondition(&self, request: &Request, key: &str) -> laravel::Result<Option<Precondition>> {
        let owner = self
            .resource
            .authorization()
            .owner(&self.caller.user, key, RecordPage::View)
            .await?;
        let Some(current) = self.resource.reads().record_version(owner.record())? else {
            return Ok(None);
        };
        let header = request.header("if-match").ok_or_else(problem::precondition_required)?;
        let sent = IfMatch::parse(header).version_of(key, &current);
        Ok(Some(Precondition { sent, current }))
    }

    /// The `412` of a write to the record whose route key is `key` whose `If-Match` names an older
    /// version: the record as the user reads it now, with its `ETag`.
    ///
    /// # Errors
    ///
    /// Fails when the record can't be read.
    pub(crate) async fn stale(&self, key: &str) -> laravel::Result<Response> {
        let record = self.exposed().read(key).await?;
        let tag = record.version.as_ref().map(|version| etag(&record.key, version));
        problem::precondition_failed(Value::Object(record.attributes), tag.as_deref())
    }
}

/// The version that a write's `If-Match` sent of a record, beside the record's own.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Precondition {
    /// The version that a tag of `If-Match` names, or none when no tag names the record.
    pub(crate) sent: Option<Value>,
    pub(crate) current: Value,
}

impl Precondition {
    /// Whether the record is still at the version that the request read.
    pub(crate) fn holds(&self) -> bool {
        self.sent.as_ref() == Some(&self.current)
    }
}

/// The request's JSON body, an object, or an empty one for a request without a body.
///
/// # Errors
///
/// A `400` for a body that isn't JSON, and a `422` for JSON that isn't an object.
pub(crate) async fn body(request: &mut Request) -> laravel::Result<Map<String, Value>> {
    request.load_input().await?;
    if request.content().is_none_or(|content| content.is_empty()) {
        return Ok(Map::new());
    }
    request.json()
}
