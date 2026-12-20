//! The development server, `halogen:mcp` (P57): what a coding agent reads of Halogen's docs and of the application's
//! panels, over the standard input and output of a process on the developer's machine. Its tools are those of
//! `conformance/dev-mcp/server.json`, the same in every implementation, and none of them writes or answers with a
//! record.

mod declaration;
mod panel;
mod server;
mod tools;

pub(crate) use self::declaration::{ComponentAbility, Decides};
pub use self::declaration::{
    JsonSchemas, ModelUsers, OtherUsers, ResourceDeclaration, Users, policy_methods, resource_declaration,
};
pub(crate) use self::panel::DevelopmentPanel;
pub(crate) use self::server::DevServer;
#[cfg(feature = "contract-checks")]
pub(crate) use self::tools::find;
