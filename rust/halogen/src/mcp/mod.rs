//! The panel's MCP server (D47): `POST {panel}/mcp`, which [`Panel::mcp`](crate::Panel::mcp) turns
//! on, on MCP's streamable HTTP transport in its stateless mode. AI clients call it as a user of the
//! panel, through a personal access token or an OAuth token (see [`ai`](crate::ai)), and reach a
//! resource's records only as far as its [`AiAccess`](crate::ai::AiAccess), the credential's scopes and
//! the user's policies allow, through the [`Tool`](crate::ai::Tool)s, each a door into the panel's own
//! reads and writes, within the panel's [rate limits](crate::ai::Mcp::rate_limit) and in a
//! `halogen.mcp` span that names the tool and the resource.

mod confirmation;
mod context;
mod screens;
mod server;
mod tasks;
mod transport;

pub(crate) use self::screens::ScreenDocuments;
pub(crate) use self::transport::serve;
