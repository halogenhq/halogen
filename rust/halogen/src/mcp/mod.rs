//! The panel's MCP server (D47): AI clients call it as a user of the panel, through a personal
//! access token or an OAuth token (see [`ai`](crate::ai)), and reach a resource's records only as
//! far as its [`McpAccess`], the credential's scopes and the user's policies allow.
//!
//! **Experimental:** stays outside 1.0's compatibility promise until the server moves onto
//! laravel-rust's own MCP (D60).

mod access;

pub use self::access::McpAccess;
