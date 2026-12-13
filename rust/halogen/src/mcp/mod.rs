//! The panel's MCP server (D47): `POST {panel}/mcp`, which [`Panel::mcp`](crate::Panel::mcp) turns
//! on, on MCP's streamable HTTP transport in its stateless mode. AI clients call it as a user of the
//! panel, through a personal access token or an OAuth token (see [`ai`](crate::ai)), and reach a
//! resource's records only as far as its [`McpAccess`], the credential's scopes and the user's
//! policies allow, through the [`Tool`]s, each a door into the panel's own reads and writes, within
//! the panel's [rate limits](crate::ai::Mcp::rate_limit) and in a `halogen.mcp` span that names the
//! tool and the resource.
//!
//! **Experimental:** the server runs on rmcp until laravel-rust ships its own MCP, and stays outside
//! 1.0's compatibility promise until it moves onto it (D60).

mod access;
mod confirmation;
mod context;
mod limits;
mod server;
mod tasks;
mod tools;
mod transport;

pub use self::access::McpAccess;
pub use self::tools::Tool;
pub(crate) use self::transport::serve;
