//! The panel's MCP server (D47): `POST {panel}/mcp`, which [`Panel::mcp`](crate::Panel::mcp) turns
//! on, on MCP's streamable HTTP transport in its stateless mode. AI clients call it as a user of the
//! panel, through a personal access token or an OAuth token (see [`ai`](crate::ai)), and reach a
//! resource's records only as far as its [`McpAccess`], the credential's scopes and the user's
//! policies allow.
//!
//! **Experimental:** the server runs on rmcp until laravel-rust ships its own MCP, and stays outside
//! 1.0's compatibility promise until it moves onto it (D60).

mod access;
mod server;
mod transport;

pub use self::access::McpAccess;
pub(crate) use self::transport::serve;
