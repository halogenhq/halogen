use laravel::Application;
use laravel::config::app::Environment;
use rmcp::handler::server::common::reject_cursor;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation, JsonObject, ListToolsResult,
    PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::Value;

use super::tools::{self, DEFINITION, Failure};

/// The development server over an application, which each implementation's transport and test kit call.
#[derive(Clone)]
pub(crate) struct DevServer {
    app: Application,
    is_open: bool,
}

impl DevServer {
    pub(crate) async fn new(app: &Application) -> Self {
        let is_open = async || matches!(laravel::config().app.env, Environment::Local | Environment::Testing);
        Self {
            app: app.clone(),
            is_open: app.scope(is_open).await,
        }
    }

    pub(crate) fn tools(&self) -> &'static [Tool] {
        if self.is_open { &DEFINITION.tools } else { &[] }
    }

    /// What the tool `name` answers, or what is wrong with the call in words for the agent. None when the server has
    /// no such tool.
    pub(crate) async fn call(&self, name: &str, arguments: &JsonObject) -> Option<Result<Value, String>> {
        let tool = tools::find(name)?;
        if !self.is_open {
            return Some(Err(DEFINITION.closed.clone()));
        }
        // Each call has a context of its own, as a request has, so that a panel's locale and tenant and the values
        // kept for one request end with it.
        let answer = self.app.scope(async || match tools::call(tool, arguments).await {
            Ok(answer) => Ok(answer),
            Err(Failure::Refused(message)) => Err(message),
            Err(Failure::Failed(error)) => {
                laravel::report(error);
                Err("The tool failed. The application's log has the error.".to_owned())
            }
        });
        Some(answer.await)
    }
}

impl ServerHandler for DevServer {
    fn get_info(&self) -> ServerConfig {
        let instructions = if self.is_open {
            &DEFINITION.instructions
        } else {
            &DEFINITION.closed
        };
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(
                Implementation::new("halogen", env!("CARGO_PKG_VERSION"))
                    .with_title("Halogen")
                    .with_website_url("https://halogenhq.dev"),
            )
            .with_instructions(instructions)
    }

    async fn list_tools(
        &self,
        request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        reject_cursor(request.as_ref())?;
        Ok(ListToolsResult::with_all_items(self.tools().to_vec()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let arguments = request.arguments.unwrap_or_default();
        let result = match self.call(&request.name, &arguments).await {
            Some(Ok(answer)) => CallToolResult::structured(answer),
            Some(Err(message)) => CallToolResult::error(vec![ContentBlock::text(message)]),
            None => {
                return Err(ErrorData::invalid_params(
                    format!("Unknown tool: {}", request.name),
                    None,
                ));
            }
        };
        Ok(result.into())
    }
}

#[cfg(test)]
mod tests {
    use rmcp::service::serve_server;
    use serde_json::json;
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    use super::*;

    // Halogen's registry with no panel in it.
    fn create() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_services(|app| {
                app.instance(crate::panel::Panels::default());
            })
            .create()
    }

    fn production() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("APP_ENV", "production")
            .create()
    }

    /// Each request's answer, a line each way, as a client of the 2026-07-28 revision sends them on a pipe.
    async fn answers<const N: usize>(app: &Application, requests: [(&str, Value); N]) -> [Value; N] {
        let (client, server) = tokio::io::duplex(1 << 20);
        let serving = tokio::spawn(serve_server(DevServer::new(app).await, server));
        let (read, mut write) = tokio::io::split(client);
        let mut lines = BufReader::new(read).lines();
        let mut answers = requests.map(|(method, params)| json!({ "method": method, "params": params }));
        for (id, answer) in answers.iter_mut().enumerate() {
            answer["jsonrpc"] = json!("2.0");
            answer["id"] = json!(id);
            answer["params"]["_meta"] = json!({
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientInfo": { "name": "test", "version": "1" },
                "io.modelcontextprotocol/clientCapabilities": {},
            });
            write.write_all(format!("{answer}\n").as_bytes()).await.unwrap();
            let line = lines.next_line().await.unwrap().expect("an answer");
            *answer = serde_json::from_str(&line).expect("a line is one message");
        }
        drop(serving);
        answers
    }

    #[laravel::test(app = create)]
    async fn a_client_discovers_the_server_lists_its_tools_and_calls_one(app: Application) {
        let [server, listed, answer, refusal, unknown] = answers(
            &app,
            [
                ("server/discover", json!({})),
                ("tools/list", json!({})),
                ("tools/call", json!({ "name": "list-resources", "arguments": {} })),
                (
                    "tools/call",
                    json!({ "name": "read-doc", "arguments": { "pages": "forms" } }),
                ),
                ("tools/call", json!({ "name": "drop-table" })),
            ],
        )
        .await;
        assert_eq!(server["result"]["instructions"], json!(DEFINITION.instructions));
        let names: Vec<_> = DEFINITION.tools.iter().map(|tool| json!(tool.name)).collect();
        let tools = listed["result"]["tools"].as_array().expect("the tools");
        assert_eq!(tools.iter().map(|tool| tool["name"].clone()).collect::<Vec<_>>(), names);
        for tool in tools {
            assert_eq!(tool["annotations"]["readOnlyHint"], json!(true), "{tool}");
            assert_eq!(tool["annotations"]["openWorldHint"], json!(false), "{tool}");
        }
        let result = &answer["result"];
        assert_eq!(result["structuredContent"], json!({ "panels": [] }));
        assert_eq!(result["content"][0]["text"], json!(r#"{"panels":[]}"#));
        assert_eq!(refusal["result"]["isError"], json!(true));
        assert_eq!(
            refusal["result"]["content"][0]["text"],
            json!("Unknown argument `pages`.")
        );
        assert_eq!(unknown["error"]["code"], json!(-32602));
    }

    #[laravel::test(app = production)]
    async fn production_lists_no_tool_and_says_why(app: Application) {
        let [server, listed, answer] = answers(
            &app,
            [
                ("server/discover", json!({})),
                ("tools/list", json!({})),
                ("tools/call", json!({ "name": "list-resources", "arguments": {} })),
            ],
        )
        .await;
        assert_eq!(server["result"]["instructions"], json!(DEFINITION.closed));
        assert_eq!(listed["result"]["tools"], json!([]));
        assert_eq!(answer["result"]["isError"], json!(true));
        assert_eq!(answer["result"]["content"][0]["text"], json!(DEFINITION.closed));
    }
}
