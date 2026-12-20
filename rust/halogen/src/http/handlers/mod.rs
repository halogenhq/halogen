pub(crate) mod access_tokens;
pub(crate) mod action_runs;
pub(crate) mod activity;
pub(crate) mod ai_clients;
pub(crate) mod app_authentication;
pub(crate) mod assets;
pub(crate) mod auth;
pub(crate) mod authorization_server;
pub(crate) mod bulk_action_runs;
pub(crate) mod column_updates;
pub(crate) mod conversations;
pub(crate) mod dashboard;
pub(crate) mod database_notifications;
pub(crate) mod discussions;
pub(crate) mod email_authentication;
pub(crate) mod email_authentication_codes;
pub(crate) mod email_changes;
pub(crate) mod exports;
pub(crate) mod field_options;
pub(crate) mod filter_options;
pub(crate) mod form_action_runs;
pub(crate) mod form_states;
pub(crate) mod global_search;
pub(crate) mod impersonations;
pub(crate) mod imports;
pub(crate) mod locales;
pub(crate) mod manifest;
pub(crate) mod modal_forms;
pub(crate) mod multi_factor_challenge;
pub(crate) mod multi_factor_provider_actions;
pub(crate) mod multi_factor_set_up;
pub(crate) mod oauth_clients;
pub(crate) mod oauth_consents;
pub(crate) mod oauth_tokens;
pub(crate) mod page_action_runs;
pub(crate) mod pages;
#[cfg(feature = "passkeys")]
pub(crate) mod passkeys;
pub(crate) mod password_confirmations;
pub(crate) mod password_resets;
pub(crate) mod passwords;
pub(crate) mod protected_resource;
mod record_navigation;
pub(crate) mod recovery_codes;
pub(crate) mod registrations;
pub(crate) mod relation_managers;
pub(crate) mod relation_pages;
pub(crate) mod reorderings;
pub(crate) mod resource_action_runs;
pub(crate) mod resources;
pub(crate) mod saved_views;
pub(crate) mod screen_calls;
pub(crate) mod screen_parts;
pub(crate) mod screens;
pub(crate) mod select_tables;
pub(crate) mod social_logins;
pub(crate) mod tenant_menu_actions;
pub(crate) mod undo;
pub(crate) mod uploads;
pub(crate) mod user_menu_actions;
pub(crate) mod verification;

fn uncached(value: impl serde::Serialize) -> laravel::http::Response {
    use laravel::prelude::*;

    ([(laravel::http::header::CACHE_CONTROL, "no-store")], Json(value)).into_response()
}
