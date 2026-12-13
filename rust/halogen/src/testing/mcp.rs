use std::ops::Deref;
use std::sync::{Mutex, MutexGuard, PoisonError};

use laravel::queue::QueueFake;
use laravel::testing::{MakesHttpRequests, TestRequest, TestResponse};
use serde_json::{Map, Value, json};

use super::{QueueAssertions, TestAccessToken, TestPanel};
use crate::Resource;
use crate::action::ActionName;
use crate::ai::Scope;
use crate::http::PanelUser;
use crate::mcp::Tool;

/// The protocol version that the client speaks: the newest that the server's SDK knows, which
/// carries it in each request's headers and `_meta`.
const PROTOCOL_VERSION: &str = "2026-07-28";

/// A client of the panel's MCP server for a test, which calls it as `user` would from an AI client,
/// at the panel's URL, or under the tenant that [`tenant`](TestPanel::tenant) names. Its first
/// request creates a read-only personal access token of the user's, unless [`token`](Self::token)
/// hands it one, such as an OAuth access token, and each sends MCP 2026-07-28's headers and `_meta`
/// with the method, declaring form elicitation unless [`capabilities`](Self::capabilities) declares
/// otherwise.
///
/// ```ignore
/// let mcp = app.halogen().tenant(&forge).mcp(&editor).scopes([Scope::Read, Scope::Actions]);
/// mcp.tools().await.assert_listed([Tool::ListRecords, Tool::RunAction]);
/// let asked = mcp
///     .tool(Tool::RunAction, json!({ "resource": "posts", "action": "publish", "keys": [12] }))
///     .await;
/// asked.assert_input_required();
/// mcp.accept(&asked).await.assert_ok();
/// mcp.call("tools/call", json!({ "name": "unknown" })).await.assert_error_code(-32602);
/// ```
///
/// **Experimental:** as the [server](crate::mcp) is.
#[must_use = "a client calls the server only through its methods"]
pub struct TestMcp<'a, U, T> {
    panel: TestPanel<'a, U, T>,
    /// The personal access token that the first request creates.
    pending: Mutex<Option<TestAccessToken<'a, U, T>>>,
    /// The token's plain text, once created or handed in.
    token: Mutex<Option<String>>,
    /// The client's capabilities, which each request declares in its `_meta`.
    capabilities: Value,
}

impl<U, T> std::fmt::Debug for TestMcp<'_, U, T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TestMcp")
            .field("panel", &self.panel)
            .finish_non_exhaustive()
    }
}

impl<'a, U: PanelUser, T> TestPanel<'a, U, T> {
    /// A client of the panel's MCP server that acts as `user` (see [`TestMcp`]).
    pub fn mcp(&self, user: &U) -> TestMcp<'a, U, T> {
        TestMcp {
            panel: self.clone(),
            pending: Mutex::new(Some(self.access_token(user).name("MCP client"))),
            token: Mutex::new(None),
            capabilities: json!({ "elicitation": { "form": {} } }),
        }
    }
}

impl<'a, U: PanelUser, T> TestMcp<'a, U, T> {
    /// Calls the server with `token`, such as an OAuth access token that the test obtained, rather
    /// than a personal access token of its own.
    pub fn token(mut self, token: impl Into<String>) -> Self {
        *self.token.get_mut().unwrap_or_else(PoisonError::into_inner) = Some(token.into());
        self
    }

    /// Declares `capabilities` on each request in place of form elicitation alone, such as
    /// `json!({ "elicitation": { "url": {} } })` for a client that opens URLs alone, `json!({})` for
    /// one that elicits nothing, or with `"extensions": { "io.modelcontextprotocol/tasks": {} }` for
    /// one that polls tasks.
    pub fn capabilities(mut self, capabilities: Value) -> Self {
        self.capabilities = capabilities;
        self
    }

    /// Grants the client's personal access token `scopes` in place of [`Scope::Read`] alone, such
    /// as `[Scope::Read, Scope::Write]`.
    pub fn scopes(self, scopes: impl IntoIterator<Item = Scope>) -> Self {
        self.pending_token(|token| token.scopes(scopes))
    }

    /// Narrows the client's personal access token to the resource `R`, beside any other that `only`
    /// names (see [`TestAccessToken::only`]).
    pub fn only<R: Resource<U> + Default>(self) -> Self {
        self.pending_token(TestAccessToken::only::<R>)
    }

    fn pending_token(mut self, change: impl FnOnce(TestAccessToken<'a, U, T>) -> TestAccessToken<'a, U, T>) -> Self {
        let pending = self.pending.get_mut().unwrap_or_else(PoisonError::into_inner);
        *pending = pending.take().map(change);
        self
    }

    /// Calls `tool` with `arguments`, `tools/call`, and reads its result.
    pub async fn tool(&self, tool: Tool, arguments: Value) -> McpToolResult {
        let params = json!({ "name": tool.name(), "arguments": arguments });
        McpToolResult {
            response: self.call("tools/call", params.clone()).await,
            params,
        }
    }

    /// Calls the tool of `asked`, which answered `input_required`, again with the same arguments,
    /// the state that it asked the client to echo, and the user's `accept` of its confirmation.
    pub async fn accept(&self, asked: &McpToolResult) -> McpToolResult {
        self.answer(asked, json!({ "action": "accept", "content": { "confirm": true } }))
            .await
    }

    /// Calls the tool of `asked` again, as [`accept`](Self::accept) does, with the user's `decline`.
    pub async fn decline(&self, asked: &McpToolResult) -> McpToolResult {
        self.answer(asked, json!({ "action": "decline" })).await
    }

    /// Calls the tool of `asked` again, as [`accept`](Self::accept) does, with the user's `cancel`.
    pub async fn cancel(&self, asked: &McpToolResult) -> McpToolResult {
        self.answer(asked, json!({ "action": "cancel" })).await
    }

    /// Calls the tool of `asked` again with `answer`, an elicitation's result, as the answer to its
    /// confirmation, and the state that it asked the client to echo.
    ///
    /// # Panics
    ///
    /// Panics when `asked` didn't answer `input_required`.
    pub async fn answer(&self, asked: &McpToolResult, answer: Value) -> McpToolResult {
        let state = asked.request_state();
        let mut params = asked.params.clone();
        params["inputResponses"] = json!({ "confirm": answer });
        params["requestState"] = Value::String(state);
        McpToolResult {
            response: self.call("tools/call", params.clone()).await,
            params,
        }
    }

    /// Reads the task `id`, as a client polls it, `tasks/get`.
    pub async fn get_task(&self, id: &str) -> McpResponse {
        self.call("tasks/get", json!({ "taskId": id })).await
    }

    /// Cancels the task `id`, `tasks/cancel`.
    pub async fn cancel_task(&self, id: &str) -> McpResponse {
        self.call("tasks/cancel", json!({ "taskId": id })).await
    }

    /// The JSON-RPC request of `method` with `params`, with MCP's headers, the client's token and
    /// `_meta`, for a test to change before it sends it, as with a header that disagrees with the
    /// body.
    ///
    /// # Errors
    ///
    /// Fails when the client's token can't be created (see [`TestAccessToken::create`]).
    ///
    /// [`TestAccessToken::create`]: super::TestAccessToken::create
    pub async fn request(&self, method: &str, params: Value) -> laravel::Result<TestRequest> {
        let token = self.credential().await?;
        let url = self.url().await?;
        let mut params = match params {
            Value::Object(params) => params,
            Value::Null => Map::new(),
            other => {
                return Err(laravel::Error::msg(format!(
                    "an MCP request's params are an object, not {other}"
                )));
            }
        };
        let name = ["name", "uri", "taskId"]
            .into_iter()
            .find_map(|key| params.get(key).and_then(Value::as_str).map(str::to_owned));
        if let Some(meta) = params.entry("_meta").or_insert_with(|| json!({})).as_object_mut() {
            meta.entry("io.modelcontextprotocol/protocolVersion")
                .or_insert_with(|| json!(PROTOCOL_VERSION));
            meta.entry("io.modelcontextprotocol/clientCapabilities")
                .or_insert_with(|| self.capabilities.clone());
        }
        let mut request = self
            .panel
            .app()
            .post(url)
            .token(token)
            .json(json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }))
            .header("accept", "application/json, text/event-stream")
            .header("mcp-protocol-version", PROTOCOL_VERSION)
            .header("mcp-method", method);
        if let Some(name) = name {
            request = request.header("mcp-name", name);
        }
        Ok(request)
    }

    /// Calls `method` with `params` and reads the server's answer.
    ///
    /// # Panics
    ///
    /// Panics when the client's token can't be created.
    pub async fn call(&self, method: &str, params: Value) -> McpResponse {
        let request = match self.request(method, params).await {
            Ok(request) => request,
            Err(error) => panic!("the MCP request `{method}` can't be sent: {error}"),
        };
        McpResponse {
            response: request.await,
        }
    }

    /// Asks the server what it is and what it offers, `server/discover`.
    pub async fn discover(&self) -> McpResponse {
        self.call("server/discover", json!({})).await
    }

    /// Lists the tools that the client reaches, `tools/list`.
    ///
    /// # Panics
    ///
    /// Panics when the server doesn't list them.
    pub async fn tools(&self) -> McpTools {
        let response = self.call("tools/list", json!({})).await;
        let names = response
            .assert_ok()
            .result()
            .get("tools")
            .and_then(Value::as_array)
            .unwrap_or_else(|| panic!("`tools/list` answered no tools: {}", response.text()))
            .iter()
            .filter_map(|tool| tool.get("name").and_then(Value::as_str).map(str::to_owned))
            .collect();
        McpTools { response, names }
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

    async fn url(&self) -> laravel::Result<String> {
        let panel = self.panel.registered().await?;
        self.panel.scope(async || Ok(panel.url("/mcp"))).await
    }
}

/// The server's answer to a [`TestMcp`] call, a JSON-RPC response, which derefs to the HTTP response
/// for its status and headers.
#[derive(Debug)]
pub struct McpResponse {
    response: TestResponse,
}

impl McpResponse {
    /// Asserts that the call succeeded: a `200` with a JSON-RPC result.
    #[track_caller]
    pub fn assert_ok(&self) -> &Self {
        self.response.assert_status(200);
        let body = self.response.json();
        assert!(
            body.get("error").is_none() && body.get("result").is_some(),
            "expected a JSON-RPC result, got {body}"
        );
        self
    }

    /// Asserts that the server refused the call with the JSON-RPC error `code`, such as `-32602` for
    /// an unknown tool.
    #[track_caller]
    pub fn assert_error_code(&self, code: i64) -> &Self {
        let body = self.response.json();
        assert_eq!(
            body.pointer("/error/code").and_then(Value::as_i64),
            Some(code),
            "expected the JSON-RPC error {code}, got {body}"
        );
        self
    }

    /// The JSON-RPC result.
    ///
    /// # Panics
    ///
    /// Panics when the answer holds none.
    #[track_caller]
    pub fn result(&self) -> Value {
        let mut body = self.response.json();
        match body.get_mut("result") {
            Some(result) => result.take(),
            None => panic!("expected a JSON-RPC result, got {body}"),
        }
    }
}

impl Deref for McpResponse {
    type Target = TestResponse;

    fn deref(&self) -> &TestResponse {
        &self.response
    }
}

/// The tools that the server lists to a [`TestMcp`] client.
#[derive(Debug)]
pub struct McpTools {
    response: McpResponse,
    names: Vec<String>,
}

impl McpTools {
    /// The tools' names, in the server's order.
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// Asserts that the server lists each of `tools`.
    #[track_caller]
    pub fn assert_listed(&self, tools: impl IntoIterator<Item = Tool>) -> &Self {
        for tool in tools {
            assert!(
                self.names.iter().any(|name| name == tool.name()),
                "expected `{}` among the tools, got {:?}",
                tool.name(),
                self.names
            );
        }
        self
    }

    /// Asserts that the server lists none of `tools`.
    #[track_caller]
    pub fn assert_not_listed(&self, tools: impl IntoIterator<Item = Tool>) -> &Self {
        for tool in tools {
            assert!(
                !self.names.iter().any(|name| name == tool.name()),
                "expected no `{}` among the tools, got {:?}",
                tool.name(),
                self.names
            );
        }
        self
    }

    /// The definition of `tool` as the server lists it, with its input and output schemas.
    ///
    /// # Panics
    ///
    /// Panics when the server doesn't list it.
    #[track_caller]
    pub fn definition(&self, tool: Tool) -> Value {
        self.result()
            .get("tools")
            .and_then(Value::as_array)
            .and_then(|tools| tools.iter().find(|listed| listed["name"] == tool.name()).cloned())
            .unwrap_or_else(|| panic!("the server lists no `{}`: {:?}", tool.name(), self.names))
    }
}

/// The result of a [`TestMcp`] tool call, which derefs to the JSON-RPC response.
#[derive(Debug)]
pub struct McpToolResult {
    response: McpResponse,
    /// The call's params, which a retry sends again.
    params: Value,
}

impl McpToolResult {
    /// Asserts that the tool answered without an error.
    #[track_caller]
    pub fn assert_ok(&self) -> &Self {
        self.response.assert_ok();
        let result = self.response.result();
        assert_eq!(
            result.get("isError"),
            Some(&Value::Bool(false)),
            "expected the tool's answer, got {result}"
        );
        self
    }

    /// Asserts that the call asks the user first, `resultType: "input_required"`, with a form
    /// elicitation of one required boolean and a state to echo, and gives the form's message.
    #[track_caller]
    pub fn assert_input_required(&self) -> String {
        self.response.assert_ok();
        let result = self.response.result();
        let request = result.pointer("/inputRequests/confirm").cloned().unwrap_or_default();
        assert!(
            result["resultType"] == "input_required"
                && result["requestState"].is_string()
                && request["method"] == "elicitation/create"
                && request["params"]["mode"] == "form"
                && request["params"]["requestedSchema"]["required"] == json!(["confirm"])
                && request["params"]["requestedSchema"]["properties"]["confirm"]["type"] == "boolean",
            "expected a form that asks the user to confirm, got {result}"
        );
        request["params"]["message"].as_str().unwrap_or_default().to_owned()
    }

    /// Asserts that the call asks the user to open `url`, a page of the panel, as a URL elicitation.
    #[track_caller]
    pub fn assert_input_required_at(&self, url: &str) -> &Self {
        self.response.assert_ok();
        let result = self.response.result();
        let request = result.pointer("/inputRequests/confirm").cloned().unwrap_or_default();
        assert!(
            result["resultType"] == "input_required"
                && request["params"]["mode"] == "url"
                && request["params"]["url"] == url,
            "expected a URL elicitation of {url}, got {result}"
        );
        self
    }

    /// The state that an `input_required` answer asks the client to echo.
    ///
    /// # Panics
    ///
    /// Panics when the call answered no state.
    #[track_caller]
    pub fn request_state(&self) -> String {
        let result = self.response.result();
        result["requestState"]
            .as_str()
            .unwrap_or_else(|| panic!("expected a requestState, got {result}"))
            .to_owned()
    }

    /// Asserts that the call started a task, `resultType: "task"`, whose run of the action `A`
    /// `queue`, a `queue::fake()`, recorded, and gives the task's ID.
    #[track_caller]
    pub fn assert_task_started<A: ActionName>(&self, queue: &QueueFake) -> String {
        self.response.assert_ok();
        let result = self.response.result();
        assert!(
            result["resultType"] == "task" && result["status"] == "working",
            "expected a task that started, got {result}"
        );
        queue.assert_action_queued::<A>();
        result["taskId"].as_str().unwrap_or_default().to_owned()
    }

    /// Asserts that the tool answered the tool error `code`, such as `not_found`, `forbidden`,
    /// `invalid`, `stale` or `rate_limited`, which the model reads and corrects itself from.
    #[track_caller]
    pub fn assert_tool_error(&self, code: &str) -> &Self {
        self.response.assert_ok();
        let result = self.response.result();
        assert!(
            result.get("isError") == Some(&Value::Bool(true))
                && result.pointer("/structuredContent/error").and_then(Value::as_str) == Some(code),
            "expected the tool error `{code}`, got {result}"
        );
        self
    }

    /// Asserts that the result's `structuredContent` holds `expected`, with any other keys, as
    /// `assert_json` reads a body.
    #[track_caller]
    pub fn assert_structured(&self, expected: Value) -> &Self {
        self.response
            .assert_json(json!({ "result": { "structuredContent": expected } }));
        self
    }

    /// Asserts that `text`, such as a record's value, comes in the result's text block only within
    /// the boundary that marks the application's untrusted data.
    #[track_caller]
    pub fn assert_untrusted(&self, text: &str) -> &Self {
        let content = self.text();
        let inside = content
            .lines()
            .skip_while(|line| !line.starts_with("<untrusted-data-"))
            .skip(1)
            .take_while(|line| !line.starts_with("</untrusted-data-"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            inside.contains(text),
            "expected `{text}` within the untrusted data, got {content}"
        );
        assert_eq!(
            content.matches(text).count(),
            inside.matches(text).count(),
            "expected `{text}` nowhere but within the untrusted data, got {content}"
        );
        self
    }

    /// The result's `structuredContent`.
    #[track_caller]
    pub fn structured(&self) -> Value {
        let mut result = self.response.result();
        result["structuredContent"].take()
    }

    /// The result's text block.
    #[track_caller]
    pub fn text(&self) -> String {
        let result = self.response.result();
        result
            .pointer("/content/0/text")
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("expected a text block, got {result}"))
            .to_owned()
    }
}

impl Deref for McpToolResult {
    type Target = McpResponse;

    fn deref(&self) -> &McpResponse {
        &self.response
    }
}

impl Deref for McpTools {
    type Target = McpResponse;

    fn deref(&self) -> &McpResponse {
        &self.response
    }
}

fn lock<V>(value: &Mutex<V>) -> MutexGuard<'_, V> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}
