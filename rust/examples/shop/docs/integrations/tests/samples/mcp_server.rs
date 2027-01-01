//! The test samples of docs/ai-and-api/mcp-server.md.

mod tool_called {
    //#region integrations/mcp-server/tool-called
    use halogen::events::{AiToolCalled, Origin};
    use laravel::event::{Event, listener};

    #[listener]
    pub async fn report_large_read(event: Event<AiToolCalled>) {
        let Origin::Mcp { client, .. } = &event.origin else {
            return;
        };
        if event.resource.as_deref() == Some("orders") && event.records > 20 {
            laravel::report(laravel::Error::msg(format!(
                "{client} reached {} orders in one call",
                event.records
            )));
        }
    }
    //#endregion integrations/mcp-server/tool-called
}
