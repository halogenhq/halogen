use laravel::Application;
use laravel::config::logging::Destination;
use laravel::console::command;
use rmcp::service::{ServerInitializeError, serve_server};
use rmcp::transport::stdio_pipes;

use crate::dev_mcp::DevServer;

/// Serve Halogen's docs and the panels' declarations to a coding agent, over the standard input and output. It reads
/// and never writes, and answers only where `APP_ENV` is `local` or `testing`.
#[command("halogen:mcp")]
pub(crate) async fn mcp(app: &Application) -> laravel::Result<()> {
    let logs_to_stdout = laravel::config()
        .logging
        .channels
        .iter()
        .any(|channel| channel.destination == Destination::Stdout);
    if logs_to_stdout {
        return Err(laravel::Error::msg(
            "`halogen:mcp` answers on the standard output, where the application writes its log: start it with \
             `LOG_CHANNEL=stderr`",
        ));
    }
    match serve_server(DevServer::new(app).await, stdio_pipes()).await {
        Ok(server) => {
            server.waiting().await?;
            Ok(())
        }
        // The client closed the standard input before its first message.
        Err(ServerInitializeError::ConnectionClosed(_)) => Ok(()),
        Err(error) => Err(error.into()),
    }
}
