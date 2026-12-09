//! The panel's OAuth 2.1 authorization server, as MCP's authorization spec profiles it.
//!
//! - [`client_metadata`] reads the Client ID Metadata Documents that clients register by, through a
//!   client hardened against server-side request forgery.

pub mod client_metadata;
