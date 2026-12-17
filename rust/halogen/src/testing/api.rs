use std::fmt::Display;
use std::future::{Future, IntoFuture};
use std::pin::Pin;
use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::http::Method;
use laravel::testing::{MakesHttpRequests, TestRequest, TestResponse};
use serde_json::Value;

use super::contract::{Wire, assert_contract};
use super::{TestAccessToken, TestPanel};
use crate::action::ActionName;
use crate::ai::Scope;
use crate::api::problem::CONTENT_TYPE;
use crate::{PanelUser, Resource, Tenant};

/// A client of the panel's HTTP API for a test, which calls it as `user` would from a script. Its
/// first request creates a personal access token of the user's, with [`Scope::Read`] unless
/// [`scopes`](Self::scopes) grants others, or uses the one that [`token`](Self::token) hands it,
/// and each request sends it as `Authorization: Bearer ..`.
///
/// ```ignore
/// let api = app.halogen().tenant(&forge).api(&moderator).scopes([Scope::Read, Scope::Actions]);
/// let read = api.get::<PostResource>(post.id).await.assert_ok();
/// api.patch::<PostResource>(post.id, json!({ "title": "" }))
///     .header("if-match", read.header("etag").unwrap())
///     .await
///     .assert_problem(422, "/title");
/// ```
#[must_use = "a client calls the API only through its methods"]
pub struct TestApi<'a, U, T> {
    panel: TestPanel<'a, U, T>,
    pending: Mutex<Option<TestAccessToken<'a, U, T>>>,
    token: Mutex<Option<String>>,
}

impl<U, T> std::fmt::Debug for TestApi<'_, U, T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TestApi")
            .field("panel", &self.panel)
            .finish_non_exhaustive()
    }
}

impl<'a, U: PanelUser, T> TestPanel<'a, U, T> {
    /// A client of the panel's HTTP API that acts as `user` (see [`TestApi`]), under the panel's
    /// tenant when [`tenant`](Self::tenant) set one.
    pub fn api(&self, user: &U) -> TestApi<'a, U, T> {
        TestApi {
            panel: self.clone(),
            pending: Mutex::new(Some(self.access_token(user).name("API client"))),
            token: Mutex::new(None),
        }
    }
}

impl<'a, U: PanelUser, T> TestApi<'a, U, T> {
    /// Grants the client's token `scopes`, such as `[Scope::Read, Scope::Write]`.
    pub fn scopes(self, scopes: impl IntoIterator<Item = Scope>) -> Self {
        self.pending_token(|token| token.scopes(scopes))
    }

    /// Narrows the client's token to the resource `R`, beside any other that `only` names.
    pub fn only<R: Resource<U> + Default>(self) -> Self {
        self.pending_token(TestAccessToken::only::<R>)
    }

    /// Limits the client's token to `tenants` (see [`TestAccessToken::only_tenants`]).
    pub fn only_tenants<'t, M: Tenant>(self, tenants: impl IntoIterator<Item = &'t M>) -> Self {
        self.pending_token(|token| token.only_tenants(tenants))
    }

    /// Calls the API with `token`, such as one that the test revoked, rather than a personal access
    /// token of its own.
    pub fn token(mut self, token: impl Into<String>) -> Self {
        *self.token.get_mut().unwrap_or_else(PoisonError::into_inner) = Some(token.into());
        self
    }

    fn pending_token(mut self, change: impl FnOnce(TestAccessToken<'a, U, T>) -> TestAccessToken<'a, U, T>) -> Self {
        let pending = self.pending.get_mut().unwrap_or_else(PoisonError::into_inner);
        *pending = pending.take().map(change);
        self
    }

    /// Lists the records of `R`, `GET {api}/{resource}`.
    pub fn index<R: Resource<U> + Default>(&self) -> ApiRequest<'_, 'a, U, T> {
        self.request(Method::GET, &format!("/{}", slug::<U, R>()))
            .answers(Wire::RecordPage)
    }

    /// Reads the record of `R` whose key is `key`, `GET {api}/{resource}/{key}`.
    pub fn get<R: Resource<U> + Default>(&self, key: impl Display) -> ApiRequest<'_, 'a, U, T> {
        self.request(Method::GET, &format!("/{}/{key}", slug::<U, R>()))
    }

    /// Creates a record of `R` with `body`, `POST {api}/{resource}`.
    pub fn post<R: Resource<U> + Default>(&self, body: Value) -> ApiRequest<'_, 'a, U, T> {
        self.request(Method::POST, &format!("/{}", slug::<U, R>())).json(body)
    }

    /// Updates the record of `R` whose key is `key` with `body`, `PATCH {api}/{resource}/{key}`,
    /// which needs the record's `ETag` in `If-Match`.
    pub fn patch<R: Resource<U> + Default>(&self, key: impl Display, body: Value) -> ApiRequest<'_, 'a, U, T> {
        self.request(Method::PATCH, &format!("/{}/{key}", slug::<U, R>()))
            .json(body)
    }

    /// Deletes the record of `R` whose key is `key`, `DELETE {api}/{resource}/{key}`, which needs
    /// the record's `ETag` in `If-Match`.
    pub fn delete<R: Resource<U> + Default>(&self, key: impl Display) -> ApiRequest<'_, 'a, U, T> {
        self.request(Method::DELETE, &format!("/{}/{key}", slug::<U, R>()))
    }

    /// Runs the action `A` with `body`, its `selection` and its `input`: at
    /// `POST {api}/{resource}/actions/{action}` on the one resource whose `ApiAccess` opens it, or
    /// at `POST {api}/actions/{action}` when the panel's `Api` serves it as a page's or its own.
    ///
    /// # Panics
    ///
    /// When neither, or more than one resource, opens `A`.
    pub fn action<A: ActionName>(&self, body: Value) -> ApiRequest<'_, 'a, U, T> {
        let mut request = self.request(Method::POST, "").json(body);
        request.path = Path::Action(A::NAME);
        request
    }

    /// Searches the records the panel's API lets the client read, `GET {api}/search?search=..`.
    pub fn search(&self, search: &str) -> ApiRequest<'_, 'a, U, T> {
        let query: String = form_urlencoded::Serializer::new(String::new())
            .append_pair("search", search)
            .finish();
        self.request(Method::GET, &format!("/search?{query}"))
            .answers(Wire::GlobalSearch)
    }

    /// Reads the API's OpenAPI document, `GET {api}/openapi.json`.
    pub fn openapi(&self) -> ApiRequest<'_, 'a, U, T> {
        self.request(Method::GET, "/openapi.json")
    }

    /// Reads a queued run at `location`, the `Location` of its `202`.
    pub fn run(&self, location: &str) -> ApiRequest<'_, 'a, U, T> {
        let mut request = self.request(Method::GET, "");
        request.path = Path::Absolute(location.to_owned());
        request.answers(Wire::RunStatus)
    }

    /// A request of `method` to `path` under the API, such as `/posts?per_page=5`.
    pub fn request(&self, method: Method, path: &str) -> ApiRequest<'_, 'a, U, T> {
        ApiRequest {
            api: self,
            method,
            path: Path::Api(path.to_owned()),
            body: None,
            headers: Vec::new(),
            answers: None,
        }
    }

    async fn credential(&self) -> laravel::Result<String> {
        if let Some(token) = lock(&self.token).clone() {
            return Ok(token);
        }
        let pending = lock(&self.pending)
            .take()
            .ok_or_else(|| laravel::Error::msg("the client's token failed to be created before"))?;
        let token = pending.create().await?;
        *lock(&self.token) = Some(token.clone());
        Ok(token)
    }

    async fn url(&self, path: &Path) -> laravel::Result<String> {
        let panel = self.panel.registered().await?;
        let path = match path {
            Path::Absolute(url) => return Ok(url.clone()),
            Path::Api(path) => path.clone(),
            Path::Action(name) => {
                let opening: Vec<&str> = panel
                    .resources
                    .iter()
                    .filter(|resource| {
                        let access = resource.schema().api_access();
                        access.actions().contains(name) || access.bulk_actions().contains(name)
                    })
                    .map(|resource| resource.identity().slug())
                    .collect();
                let is_panel_action = panel.ai.api.as_ref().is_some_and(|api| api.actions.contains(name));
                match (opening.as_slice(), is_panel_action) {
                    ([slug], false) => format!("/{slug}/actions/{name}"),
                    ([], true) => format!("/actions/{name}"),
                    ([], false) => {
                        panic!("no resource's `ApiAccess` opens the action `{name}`, nor does the panel's `Api`")
                    }
                    _ => panic!(
                        "the action `{name}` opens to the API in several places ({}): call its URL with `request`",
                        opening.join(", ")
                    ),
                }
            }
        };
        self.panel
            .scope(async || Ok(format!("{}{path}", panel.url("/api"))))
            .await
    }
}

fn slug<U, R: Resource<U> + Default>() -> String {
    R::default().identity().slug().to_owned()
}

enum Path {
    Api(String),
    Action(&'static str),
    Absolute(String),
}

/// A request of a [`TestApi`], with its bearer token: await it for the response, after the headers
/// that it needs, such as `If-Match`. With `contract-checks`, a page of records, a search, an action's
/// answer and a run are validated against Halogen's contract.
#[must_use = "a request is sent only when awaited"]
pub struct ApiRequest<'r, 'a, U, T> {
    api: &'r TestApi<'a, U, T>,
    method: Method,
    path: Path,
    body: Option<Value>,
    headers: Vec<(String, String)>,
    // What the contract calls the body of a `200`, where the method knows it.
    answers: Option<Wire>,
}

impl<U, T> std::fmt::Debug for ApiRequest<'_, '_, U, T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ApiRequest")
            .field("method", &self.method)
            .finish_non_exhaustive()
    }
}

impl<'r, 'a, U: PanelUser, T> ApiRequest<'r, 'a, U, T> {
    fn answers(mut self, wire: Wire) -> Self {
        self.answers = Some(wire);
        self
    }

    /// Sends `value` in the header `name`, such as `if-match` with a record's `ETag`.
    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    /// Sends `body` as the request's JSON.
    pub fn json(mut self, body: Value) -> Self {
        self.body = Some(body);
        self
    }

    /// The request as the framework's test kit sends it, for a test to change further.
    ///
    /// # Errors
    ///
    /// Fails when the client's token can't be created (see [`TestAccessToken::create`]).
    pub async fn build(self) -> laravel::Result<TestRequest> {
        Ok(self.url_and_build().await?.1)
    }

    async fn url_and_build(self) -> laravel::Result<(String, TestRequest)> {
        let token = self.api.credential().await?;
        let url = self.api.url(&self.path).await?;
        let mut request = self
            .api
            .panel
            .app()
            .request(self.method, url.clone())
            .token(token)
            .header("accept", "application/json");
        if let Some(body) = self.body {
            request = request.json(body);
        }
        for (name, value) in self.headers {
            request = request.header(&name, value);
        }
        Ok((url, request))
    }
}

impl<'r, 'a: 'r, U: PanelUser, T: 'r> IntoFuture for ApiRequest<'r, 'a, U, T> {
    type Output = TestResponse;
    type IntoFuture = Pin<Box<dyn Future<Output = TestResponse> + 'r>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let (answers, is_action) = (self.answers.clone(), matches!(self.path, Path::Action(_)));
            let (response, url) = match self.url_and_build().await {
                Ok((url, request)) => (request.await, url),
                Err(error) => panic!("the API request can't be sent: {error}"),
            };
            let wire = match (response.status().as_u16(), answers) {
                (202, _) => Some(Wire::AcceptedRun),
                (200, Some(wire)) => Some(wire),
                (200, None) if is_action && url.contains("/api/actions/") => Some(Wire::PanelActionResult),
                (200, None) if is_action => Some(Wire::ActionRunResult),
                _ => None,
            };
            if let Some(wire) = wire {
                assert_contract(wire, &format!("the answer of `{url}`"), &response.json());
            }
            response
        })
    }
}

/// Assertions on the answers of the panel's HTTP API, whose errors are RFC 9457's problem details.
/// Each validates the problem against Halogen's contract with `contract-checks`.
pub trait AssertsApi {
    /// Asserts that the answer is a problem of `status`, `application/problem+json`, whose
    /// `errors` name the input at `pointer`, such as `/title` or an action's `/input/note`.
    fn assert_problem(&self, status: u16, pointer: &str) -> &Self;

    /// Asserts that the answer is a problem of `status`, whatever its inputs.
    fn assert_problem_status(&self, status: u16) -> &Self;

    /// Asserts that the write needs the record's version: a `428` problem.
    fn assert_precondition_required(&self) -> &Self;

    /// Asserts that the write's `If-Match` names an older version: a `412` problem with the record as
    /// it is now, and its `ETag`.
    fn assert_precondition_failed(&self) -> &Self;

    /// Asserts that the action is queued: a `202` whose `Location` is the run's, under `/api/runs/`.
    fn assert_accepted(&self) -> &Self;
}

impl AssertsApi for TestResponse {
    #[track_caller]
    fn assert_problem(&self, status: u16, pointer: &str) -> &Self {
        let problem = problem(self, status);
        let pointers: Vec<&str> = problem["errors"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|error| error["pointer"].as_str())
            .collect();
        assert!(
            pointers.contains(&pointer),
            "expected the problem to name the input `{pointer}`, but it names {pointers:?}: {problem}"
        );
        self
    }

    #[track_caller]
    fn assert_problem_status(&self, status: u16) -> &Self {
        problem(self, status);
        self
    }

    #[track_caller]
    fn assert_precondition_required(&self) -> &Self {
        problem(self, 428);
        self
    }

    #[track_caller]
    fn assert_precondition_failed(&self) -> &Self {
        let problem = problem(self, 412);
        assert!(
            problem["record"].is_object(),
            "expected a 412 with the record as it is now: {problem}"
        );
        assert!(self.header("etag").is_some(), "expected a 412 with the record's ETag");
        self
    }

    #[track_caller]
    fn assert_accepted(&self) -> &Self {
        self.assert_status(202);
        let location = self.header("location").unwrap_or_default();
        assert!(
            location.contains("/api/runs/"),
            "expected a 202 whose Location is a run under `/api/runs/`, got `{location}`"
        );
        self
    }
}

#[track_caller]
fn problem(response: &TestResponse, status: u16) -> Value {
    let body = response.text();
    assert_eq!(
        response.status().as_u16(),
        status,
        "expected a {status} problem, got a {}: {body}",
        response.status()
    );
    let content_type = response.header("content-type").unwrap_or_default();
    assert!(
        content_type.starts_with(CONTENT_TYPE),
        "expected `{CONTENT_TYPE}`, got `{content_type}`: {body}"
    );
    let problem = response.json();
    assert_contract(Wire::Problem, &format!("the problem of a {status}"), &problem);
    problem
}

fn lock<V>(value: &Mutex<V>) -> MutexGuard<'_, V> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}
