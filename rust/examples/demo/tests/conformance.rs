//! The HTTP conformance cases of `conformance/http`, which every language's Forge passes: each one a
//! test of its own, on The Forge's seed in a database of its own, acting as the persona that the
//! case names, a seeded staff member of that `Role`. Shop runs the cases of `smoke/`.

mod support;

use std::path::PathBuf;

use app::models::{Role, Subscriber, User};
use halogen::testing::HttpCases;
use laravel::Application;
use laravel::testing::TestRequest;
use serde_json::Value;

use crate::support::ActingAsStaff;

fn cases() -> HttpCases {
    HttpCases::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/http"))
}

/// The Forge, seeded as a visitor of the demo finds it: seeded once for each copy of the database, so
/// that its records keep the keys that the cases name, and with a key of its own, which encrypts the
/// seed's secrets the same in every run that reads them.
fn seeded() -> Application {
    app::testing::configure()
        .with_env("APP_KEY", "base64:dGhlLWZvcmdlLWNvbmZvcm1hbmNlLWNhc2VzLWtleSE=")
        .seed_once(app::seeders::database)
        .create()
}

/// The seeded Forge as it runs with Reverb, for the cases that subscribe to its channels.
fn with_reverb() -> Application {
    app::testing::configure()
        .with_env("APP_KEY", "base64:dGhlLWZvcmdlLWNvbmZvcm1hbmNlLWNhc2VzLWtleSE=")
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "forge"),
            ("REVERB_APP_KEY", "forge-key"),
            ("REVERB_APP_SECRET", "forge-secret"),
            ("REVERB_HOST", "ws.theforge.test"),
            ("REVERB_PORT", "443"),
            ("REVERB_SCHEME", "https"),
        ])
        .seed_once(app::seeders::database)
        .create()
}

/// The seeded staff member who first took `persona`, a `Role`, such as `editor`.
async fn member(persona: &str) -> User {
    let role: Role = serde_json::from_value(Value::String(persona.to_owned()))
        .unwrap_or_else(|_| panic!("the persona {persona} isn't a role of The Forge's"));
    User::query()
        .filter(User::role.eq(role))
        .order_by(User::id)
        .first_or_fail()
        .await
        .unwrap_or_else(|error| panic!("the seed has no {persona}: {error}"))
}

async fn passes(app: &Application, name: &str) {
    if name == "lists/query-builder" {
        // The regular seed rolls forward daily. Exercise both boundaries of the year in Hanoi.
        for (first, last, joined) in [
            (1, 14, "2025-01-01T00:00:00+07:00"),
            (15, 28, "2025-12-31T23:59:00+07:00"),
            (29, 500, "2026-01-01T00:00:00+07:00"),
        ] {
            Subscriber::query()
                .filter(Subscriber::id.ge(first) & Subscriber::id.le(last))
                .update()
                .created_at(joined.parse::<laravel::time::Timestamp>().unwrap())
                .await
                .unwrap();
        }
    }
    if matches!(name, "authentication/recovery-code" | "accounts/impersonation") {
        halogen::auth::AppAuthentication::new()
            .recoverable()
            .save_recovery_codes(&mut member("admin").await, &["forgeadmin-singlecode".to_owned()])
            .await
            .unwrap();
    }
    cases()
        .case(name)
        .assert_passes(app, async |request: TestRequest, persona: &str| {
            request.acting_as_staff(&member(persona).await)
        })
        .await;
}

/// A test for each case, by its name under `conformance/http`, on the app that `on` names or else
/// `seeded`, and a check that the list names them all but Shop's.
macro_rules! cases {
    (@case $test:ident $name:literal) => {
        cases!(@case $test $name seeded);
    };
    (@case $test:ident $name:literal $app:ident) => {
        #[laravel::test(app = $app)]
        async fn $test(app: Application) {
            passes(&app, $name).await;
        }
    };
    ($($test:ident => $name:literal $(on $app:ident)?,)*) => {
        $(cases!(@case $test $name $($app)?);)*

        #[test]
        fn every_case_runs() {
            let listed = [$($name),*];
            let cases = cases();
            let missing: Vec<&str> = cases
                .names()
                .filter(|name| !name.starts_with("smoke/") && !listed.contains(name))
                .collect();
            assert!(missing.is_empty(), "add a test for each of these cases: {missing:?}");
        }
    };
}

cases! {
    accounts_registration => "accounts/registration",
    accounts_guest_list => "accounts/guest-list",
    accounts_confirmation => "accounts/confirmation",
    accounts_impersonation => "accounts/impersonation",
    activity_log_tenant => "activity-log/tenant",
    global_search_staff_by_role => "global-search/staff-by-role",
    authentication_challenge => "authentication/challenge",
    authentication_recovery_code => "authentication/recovery-code",
    authentication_login => "authentication/login",
    authentication_logout => "authentication/logout",
    authentication_throttle => "authentication/throttle",
    authentication_password_reset_throttle => "authentication/password-reset-throttle",
    authentication_password_update => "authentication/password-update",
    authentication_csrf_token_mismatch => "authentication/csrf-token-mismatch",
    lists_media => "lists/media",
    lists_search => "lists/search",
    lists_sort_and_pages => "lists/sort-and-pages",
    lists_per_page => "lists/per-page",
    lists_filters => "lists/filters",
    lists_summaries => "lists/summaries",
    lists_query_filters => "lists/query-filters",
    lists_tab_counts => "lists/tab-counts",
    lists_scroll => "lists/scroll",
    lists_copy_category => "lists/copy-category",
    editable_category => "editable-columns/category",
    lists_cursor => "lists/cursor",
    lists_date_filter => "lists/date-filter",
    lists_group => "lists/group",
    lists_query_builder => "lists/query-builder",
    lists_saved_view_of_another_owner => "lists/saved-view-of-another-owner",
    writes_create => "writes/create",
    writes_validation => "writes/validation",
    writes_edit => "writes/edit",
    writes_conflict => "writes/conflict",
    writes_rich_content_sanitized => "writes/rich-content-sanitized",
    writes_repeater_item_error => "writes/repeater-item-error",
    writes_toggle_value => "writes/toggle-value",
    visits_partial_reload => "visits/partial-reload",
    visits_stale_asset_version => "visits/stale-asset-version",
    uploads_cover => "uploads/cover",
    uploads_private_cover => "uploads/private-cover",
    precognition_validate_only => "precognition/validate-only",
    tenancy_tenant_url => "tenancy/tenant-url",
    tenancy_forged_tenant_key => "tenancy/forged-tenant-key",
    tenancy_portal_drafts => "tenancy/portal-drafts",
    discussions_mention_of_a_non_reader => "discussions/mention-of-a-non-reader",
    discussions_collaborative_draft_sync => "discussions/collaborative-draft-sync",
    protected_state_forged_values => "protected-state/forged-values",
    protected_state_hidden_by_expression => "protected-state/hidden-by-expression",
    protected_state_relationship_scope => "protected-state/relationship-scope",
    exports_forbidden => "exports/forbidden",
    exports_queued => "exports/queued",
    imports_example => "imports/example",
    imports_import => "imports/import",
    imports_refused => "imports/refused",
    actions_queued_collection => "actions/queued-collection",
    actions_record_action => "actions/record-action",
    actions_denied_action => "actions/denied-action",
    actions_bulk_action => "actions/bulk-action",
    actions_url_action => "actions/url-action",
    actions_resource_action => "actions/resource-action",
    relation_managers_owner_policy => "relation-managers/owner-policy",
    relation_managers_owner_scope => "relation-managers/owner-scope",
    relation_managers_related_scope => "relation-managers/related-scope",
    widgets_deferred_reload => "widgets/deferred-reload",
    widgets_refused_widget => "widgets/refused-widget",
    notifications_mark_read => "notifications/mark-read",
    pages_schema_page_submit => "pages/schema-page-submit",
    security_content_security_policy => "security/content-security-policy",
    security_mcp_transport => "security/mcp-transport",
    api_unauthenticated => "api/unauthenticated",
    security_oversized_body => "security/oversized-body",
    security_throttled_action => "security/throttled-action",
    pages_custom_page_handler => "pages/custom-page-handler",
    pages_plugin_resource_in_cluster => "pages/plugin-resource-in-cluster",
    nested_saved_views => "nested/saved-views",
    nested_bulk_action => "nested/bulk-action",
    nested_cell_write => "nested/cell-write",
    nested_other_parent => "nested/other-parent",
    resources_related_trash => "resources/related-trash",
    resources_record_page_unique => "resources/record-page-unique",
    resources_soft_deletes => "resources/soft-deletes",
    resources_undo => "resources/undo",
    resources_access => "resources/access",
    resources_parent_badges => "resources/parent-badges",
    resources_record_pages => "resources/record-pages",
    lists_select_column_relationship => "lists/select-column-relationship",
    lists_cell_write_row => "lists/cell-write-row",
    lists_reorderings => "lists/reorderings",
    editable_columns_cell_write => "editable-columns/cell-write",
    editable_columns_cell_refused => "editable-columns/cell-refused",
    realtime_record_channel_allowed => "realtime/record-channel-allowed" on with_reverb,
    realtime_record_channel_refused => "realtime/record-channel-refused" on with_reverb,
}
