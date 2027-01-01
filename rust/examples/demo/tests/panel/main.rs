//! The Forge's panel itself: its routes, login and assets, the shell, the sidebar and its clusters,
//! the languages, the history, the auth pages, the second factor and the GitHub sign-in, the bell,
//! the plugins, Backup's, Operations', Webhooks' and Feature flags' pages, the Content Security Policy, the theme and
//! icons, enterprise-managed authorization,
//! a roles plugin's grants over the panel's own abilities,
//! the MCP server, the development server, the HTTP API, the session, maintenance mode, and the misuse that fails at
//! boot.

#[path = "../support/mod.rs"]
mod support;

mod api;
mod auth_pages;
mod backup;
mod badges;
mod boot_check;
mod csp;
mod dev_mcp;
mod devices;
mod doctor;
mod enterprise_authorization;
mod extension_points;
mod feature_flags;
mod global_search;
mod grants;
mod guests;
mod health;
mod history;
mod i18n;
mod login;
mod maintenance;
mod mcp;
mod multi_factor_authentication;
mod navigation;
mod notifications;
mod operations;
mod plugins;
mod realtime;
mod root_path;
mod routes;
mod schema_keys;
mod security_events;
mod sessions;
mod shell;
mod social_login;
mod webhooks;
