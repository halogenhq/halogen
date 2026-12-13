//! Helpers for testing a panel from the host application's feature tests.
//!
//! [`TestPanel`] sends requests to a resource's pages and endpoints, with the input that [`FormData`]
//! types by the model's columns, and writes an import's row or reads an export's rows without a
//! queue; [`AssertableHalogenPage`] asserts on the pages Halogen renders, typed by their resource,
//! and [`AssertsHalogenJson`] reads the JSON that the panel's other endpoints answer;
//! [`assert_panel_boots`] runs the checks of the panel's boot, [`assert_resource_smoke`] walks a
//! resource through every page and write, as an allowed user and as denied ones, and
//! [`assert_nested_resource_smoke`] a nested one under a parent record,
//! [`assert_schema_snapshot`] keeps what each role may see of a resource in a file of its own,
//! [`TestAccessToken`] creates a user's personal access token for a test's requests as an AI client,
//! [`TestMcp`] calls the panel's MCP server as one, [`TestApi`] calls its HTTP API as a script, whose
//! problems [`AssertsApi`] asserts on, and [`HttpCases`] runs the HTTP conformance
//! cases of `conformance/http` against the host. A plugin crate, which has no application of its
//! own, checks its plugin with [`assert_plugin_conforms_in`] in a panel of any ID and tenant, and
//! runs its feature tests in [`plugin_app`] as a [`FixtureUser`], and a theme crate checks its theme
//! with [`assert_theme_conforms`].
//! Import them with the framework's own test prelude:
//!
//! ```ignore
//! use app::admin::resources::PostResource;
//! use app::models::{Post, User};
//! use halogen::Status;
//! use halogen::testing::prelude::*;
//! use laravel::testing::prelude::*;
//!
//! #[laravel::test]
//! async fn posts_are_listed(app: Application) -> laravel::Result<()> {
//!     let admin = User::factory().create().await?;
//!     let post = Post::factory().for_(Post::user, &admin).create().await?;
//!
//!     app.halogen()
//!         .search(&post.title)
//!         .sort(Post::title, SortDirection::Desc)
//!         .index::<PostResource>()
//!         .acting_as(&admin)
//!         .await
//!         .assert_halogen()
//!         .resource::<PostResource>()
//!         .assert_table_column_exists(Post::title)
//!         .assert_can_see_table_records([post.id]);
//!
//!     app.halogen()
//!         .store::<PostResource>(FormData::new().set(Post::user_id, admin.id).set(Post::title, "Hello"))
//!         .acting_as(&admin)
//!         .follow_redirects()
//!         .await
//!         .assert_halogen()
//!         .assert_notified(Status::Success, "Created.");
//!     Ok(())
//! }
//! ```

mod access_tokens;
mod activity_log;
mod api;
mod batches;
mod boot;
mod broadcast;
mod collaboration;
mod contract;
#[cfg(feature = "contract-checks")]
mod custom_props;
mod database_notifications;
mod discussions;
mod email_change;
mod events;
mod form_action;
mod form_data;
mod form_state;
mod global_search;
mod http_case;
mod impersonation;
mod json;
mod mcp;
mod multi_factor_authentication;
mod page;
mod panel;
mod password_confirmation;
mod plugin;
mod plugin_app;
#[cfg(feature = "contract-checks")]
mod plugin_props;
mod precognition;
mod queue;
mod renderer;
mod rows;
mod saved_views;
mod smoke;
mod snapshot;
mod store;
mod tenancy;
mod theme;
mod widgets;

use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::testing::{TestRequest, TestResponse};
use serde::Serialize;

pub use self::access_tokens::TestAccessToken;
pub use self::activity_log::{ActivityEvent, ActivityLogAssertions, LoggedActivity};
pub use self::api::{ApiRequest, AssertsApi, TestApi};
pub use self::batches::BatchAssertions;
pub use self::boot::assert_panel_boots;
pub use self::broadcast::BroadcastAssertions;
pub use self::collaboration::CollaborationAssertions;
#[cfg(feature = "contract-checks")]
pub use self::custom_props::assert_custom_props;
pub use self::database_notifications::DatabaseNotificationAssertions;
pub use self::discussions::{
    DiscussionBroadcastAssertions, DiscussionMailAssertions, DiscussionNotificationAssertions, MessageInput,
};
pub use self::email_change::EmailChangeLinks;
pub use self::events::{assert_security_event, assert_write_event};
pub use self::form_action::TestFormAction;
pub use self::form_data::{FormData, IntoInput};
pub use self::form_state::{FormStateResponse, TestFormState};
pub use self::global_search::{
    AssertableGlobalSearch, AssertsGlobalSearch, FakeGlobalSearchProvider, SearchedResource,
};
pub use self::http_case::{HttpCase, HttpCases};
pub use self::impersonation::{AssertsImpersonation, ImpersonatesUsers};
pub use self::json::{AssertsHalogenJson, OptionPage};
pub use self::mcp::{McpResponse, McpToolResult, McpTools, TestMcp};
pub use self::multi_factor_authentication::{
    EmailAuthenticationCodes, FakeMultiFactorAuthenticationProvider, PassesMultiFactorChallenges,
    app_authentication_code,
};
pub use self::page::{AssertableHalogenPage, PageOf};
pub use self::panel::{Of, TableOf, TestPanel, TestRelationManager};
pub use self::password_confirmation::ConfirmsPasswords;
pub use self::plugin::{assert_plugin_conforms, assert_plugin_conforms_in};
pub use self::plugin_app::{FixtureUser, plugin_app};
pub use self::precognition::{AssertsPrecognition, PrecognitiveRequests};
pub use self::queue::{QueueAssertions, RunsImportWorkflows};
pub use self::renderer::assert_renderer_conforms;
pub use self::rows::{ExportChoice, FakeExportFormat, ImportMapping, ImportOutcome};
pub use self::saved_views::SavedViewChoice;
pub use self::smoke::{assert_nested_resource_smoke, assert_resource_smoke};
pub use self::snapshot::assert_schema_snapshot;
pub use self::store::{StoreFixtures, assert_store_conforms};
pub use self::tenancy::{assert_tenant_isolation, assert_tenant_owns};
pub use self::theme::assert_theme_conforms;
pub use self::widgets::{WidgetData, dashboard_schema};

/// The traits that give an `Application`, a `TestRequest`, a `TestResponse`, the notification, mail
/// and broadcast fakes their Halogen methods, the forms' typed input, the messages of discussions,
/// the codes of multi-factor authentication, the links of an email change, the impersonations and
/// the assertions of write and security events.
pub mod prelude {
    pub use super::AssertsHalogenJson;
    pub use super::StoreFixtures;
    pub use super::TestAccessToken;
    pub use super::TestMcp;
    #[cfg(feature = "contract-checks")]
    pub use super::assert_custom_props;
    pub use super::{ActivityEvent, ActivityLogAssertions};
    pub use super::{AssertableGlobalSearch, AssertsGlobalSearch};
    pub use super::{
        AssertableHalogenPage, AssertsHalogenPages, BatchAssertions, BroadcastAssertions, ConfirmsPasswords,
        DatabaseNotificationAssertions, EmailAuthenticationCodes, ExportChoice, FormData, FormStateResponse,
        ImportMapping, ImportOutcome, InteractsWithHalogen, PassesMultiFactorChallenges, SavedViewChoice,
        SubmitsHalogenForms, TestFormAction, TestFormState, TestPanel, TestRelationManager, app_authentication_code,
        assert_nested_resource_smoke, assert_panel_boots, assert_plugin_conforms, assert_plugin_conforms_in,
        assert_resource_smoke, assert_schema_snapshot, assert_security_event, assert_store_conforms,
        assert_tenant_isolation, assert_tenant_owns, assert_write_event,
    };
    pub use super::{AssertsApi, TestApi};
    pub use super::{AssertsImpersonation, EmailChangeLinks, ImpersonatesUsers};
    pub use super::{AssertsPrecognition, PrecognitiveRequests};
    pub use super::{
        CollaborationAssertions, DiscussionBroadcastAssertions, DiscussionMailAssertions,
        DiscussionNotificationAssertions, MessageInput,
    };
    pub use super::{QueueAssertions, RunsImportWorkflows};
    pub use crate::action::Outcome;
    pub use crate::table::SortDirection;
}

/// Sends requests to a panel: `app.halogen().index::<PostResource>()`.
pub trait InteractsWithHalogen {
    /// The panel [`Admin`](crate::Admin), at the path that it registered. Call
    /// [`TestPanel::panel`] for another, as in `app.halogen().panel::<Write>()`.
    fn halogen<U: Authenticatable + Serialize>(&self) -> TestPanel<'_, U>;
}

impl InteractsWithHalogen for Application {
    fn halogen<U: Authenticatable + Serialize>(&self) -> TestPanel<'_, U> {
        TestPanel::new(self)
    }
}

/// Asserts on a Halogen page: `response.assert_halogen().resource::<PostResource>()`.
pub trait AssertsHalogenPages {
    /// Reads the response's Inertia page, as `assert_inertia` does, for Halogen's assertions. Its
    /// [`component`](AssertableHalogenPage::component) needn't have a page file in the host's
    /// `resources/js/pages`, because Halogen's pages are in its own bundle.
    ///
    /// # Panics
    ///
    /// Panics when the response doesn't contain an Inertia page, such as a redirect that the request
    /// didn't follow, naming its status and where it leads.
    fn assert_halogen(&self) -> AssertableHalogenPage;

    /// Reads the response to a partial reload, a request with the `X-Inertia-Partial-Component`
    /// and `X-Inertia-Partial-Data` headers, as [`assert_halogen`](Self::assert_halogen) reads a
    /// full visit's: its page holds the props that the reload asked for, without the shared ones.
    ///
    /// # Panics
    ///
    /// Panics as [`assert_halogen`](Self::assert_halogen) does.
    fn assert_halogen_partial_reload(&self) -> AssertableHalogenPage;
}

impl AssertsHalogenPages for TestResponse {
    #[track_caller]
    fn assert_halogen(&self) -> AssertableHalogenPage {
        halogen_page(self, false)
    }

    #[track_caller]
    fn assert_halogen_partial_reload(&self) -> AssertableHalogenPage {
        halogen_page(self, true)
    }
}

#[track_caller]
fn halogen_page(response: &TestResponse, is_partial: bool) -> AssertableHalogenPage {
    let status = response.status();
    if status.is_redirection() {
        panic!(
            "expected a Halogen page, but the response is a {status} redirect to {}: send the request with \
             `follow_redirects()`",
            response.header("location").unwrap_or_default()
        );
    }
    AssertableHalogenPage::new(response.assert_inertia(), status, is_partial)
}

/// Sends a write as the panel's forms do.
pub trait SubmitsHalogenForms {
    /// Sends the request as an Inertia form submission from `page`, such as `/admin/posts/create`.
    /// A validation error then redirects back to `page` with the error bag, instead of answering
    /// with `422` and the errors as JSON. Call it after the request's body is set.
    fn submitted_from(self, page: &str) -> Self;
}

impl SubmitsHalogenForms for TestRequest {
    #[track_caller]
    fn submitted_from(self, page: &str) -> Self {
        self.header("x-inertia", "true")
            .header("accept", "text/html, application/xhtml+xml")
            .from(page)
    }
}
