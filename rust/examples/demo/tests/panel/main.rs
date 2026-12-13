//! The Forge's panel itself: its routes, login and assets, the shell, the sidebar and its clusters,
//! the languages, the history, the auth pages, the second factor and the GitHub sign-in, the bell,
//! the plugins, the Content Security Policy, the theme and icons, enterprise-managed authorization,
//! the MCP server, the HTTP API, the session's lock, maintenance mode, and the misuse that fails at
//! boot.

#[path = "../support/mod.rs"]
mod support;

mod api;
mod auth_pages;
mod bell_failure;
mod boot_check;
mod clusters;
mod csp;
mod doctor;
mod enterprise_authorization;
mod extension_points;
mod global_search;
mod history;
mod i18n;
mod login;
mod maintenance;
mod mcp;
mod multi_factor_authentication;
mod navigation;
mod notification_store;
mod notifications;
mod plugins;
mod realtime;
mod routes;
mod security_events;
mod session_lock;
mod shell;
mod social_login;
mod theme;
mod timezone;
