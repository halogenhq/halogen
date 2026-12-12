//! The panel's HTTP API: one more door into the panel's own handlers, beside its pages and its MCP
//! server, which a resource opens to scripts with [`ApiAccess`].

mod access;

pub use self::access::ApiAccess;
