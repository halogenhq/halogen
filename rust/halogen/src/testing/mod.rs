//! Helpers for testing a panel from the host application's feature tests.
//!
//! [`TestPanel`] sends requests to a resource's pages and endpoints, with the input that [`FormData`]
//! types by the model's columns, and writes an import's row or reads an export's rows without a
//! queue; [`AssertableHalogenPage`] asserts on the pages Halogen renders, typed by their resource,
//! and [`AssertsHalogenJson`] reads the JSON that the panel's other endpoints answer. Each helper
//! names a field by its column or its input's key, or by a [`FieldPath`] in a list's items or of a
//! relationship, and an entry by its column or an [`EntryName`].
//! [`assert_panel_boots`] runs the checks of the panel's boot, [`assert_resource_smoke`] walks a
//! resource through every page and write, as an allowed user and as denied ones, and
//! [`assert_nested_resource_smoke`] a nested one under a parent record,
//! [`assert_schema_snapshot`] keeps what each role may see of a resource in a file of its own,
//! [`TestAccessToken`] creates a user's personal access token for a test's requests as an AI client,
//! [`TestMcp`] calls the panel's MCP server as one, [`TestApi`] calls its HTTP API as a script, whose
//! problems [`AssertsApi`] asserts on, and [`HttpCases`] runs the HTTP conformance
//! cases of `conformance/http` against the host. With the `testing` feature, `FakeIdentityProvider`
//! signs the ID-JAGs of enterprise-managed authorization, and with `passkeys` too,
//! `FakeAuthenticator` answers the passkeys' ceremonies. A plugin crate, which has no application of
//! its own, checks its plugin with [`assert_plugin_conforms`], or with [`assert_plugin_conforms_in`] as
//! a panel of any ID and tenant adds it, and runs its feature tests in [`plugin_app`] as a
//! [`FixtureUser`], a theme crate checks its theme with [`assert_theme_conforms`], and an icon set's crate checks
//! its set with [`assert_icon_set_conforms`]. A listener's test builds the event that it hears with [`EventFixture`].
//!
//! The [`prelude`] brings the traits whose methods the tests call, as the framework's own test
//! prelude does, and [`FormData`]; the types and the functions are imported by their path:
//!
//! ```ignore
//! use app::admin::resources::PostResource;
//! use app::models::{Post, User};
//! use halogen::Status;
//! use halogen::table::SortDirection;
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
//!         .acting_as_past_challenge(&admin)
//!         .await
//!         .assert_halogen()
//!         .resource::<PostResource>()
//!         .assert_table_column_exists(Post::title)
//!         .assert_can_see_table_records([post.id]);
//!
//!     app.halogen()
//!         .store::<PostResource>(FormData::new().set(Post::user_id, admin.id).set(Post::title, "Hello"))
//!         .acting_as_past_challenge(&admin)
//!         .follow_redirects()
//!         .await
//!         .assert_halogen()
//!         .assert_notified(Status::Success, "Created");
//!     Ok(())
//! }
//! ```

mod access_tokens;
mod activity_log;
mod api;
mod assistant;
mod batches;
mod boot;
mod broadcast;
mod collaboration;
mod contract;
mod custom_props;
mod database_notifications;
#[cfg(feature = "dev-mcp")]
mod dev_mcp;
mod discussions;
mod email_change;
mod events;
#[cfg(all(any(test, feature = "testing"), feature = "passkeys"))]
mod fake_authenticator;
#[cfg(any(test, feature = "testing"))]
mod fake_identity_provider;
mod field_path;
mod fixture_notification;
mod form_action;
mod form_state;
mod global_search;
mod http_case;
mod icon_set;
mod impersonation;
mod json;
mod mcp;
mod multi_factor_authentication;
mod page;
mod panel;
mod password_confirmation;
mod plugin;
mod plugin_app;
mod plugin_props;
mod precognition;
mod queue;
mod renderer;
mod rows;
mod saved_views;
mod screens;
mod smoke;
mod snapshot;
mod store;
mod tenancy;
mod theme;
mod translations;
mod widgets;

use crate::PanelUser;
use laravel::Application;
use laravel::testing::{TestRequest, TestResponse};

// Its implementors are the framework's types and Halogen's, so that a trait may gain an assertion.
mod sealed {
    pub trait Sealed {}

    impl Sealed for laravel::Application {}
    impl Sealed for laravel::broadcast::BroadcastFake {}
    impl Sealed for laravel::mail::MailFake {}
    impl Sealed for laravel::notification::NotificationFake {}
    impl Sealed for laravel::queue::QueueFake {}
    impl Sealed for laravel::testing::TestRequest {}
    impl Sealed for laravel::testing::TestResponse {}
}

pub use self::access_tokens::TestAccessToken;
pub use self::activity_log::{ActivityEvent, LoggedActivity};
pub use self::api::{ApiRequest, AssertsApi, TestApi};
pub use self::assistant::{AssistantAnswer, CalledTool, FakeAssistant, FakesAssistant, Reply, SentStep, TestAssistant};
pub use self::batches::AssertsQueuedExports;
pub use self::boot::assert_panel_boots;
pub use self::broadcast::AssertsHalogenBroadcasts;
pub use self::collaboration::AssertsCollaboration;
pub use self::custom_props::assert_custom_props;
pub use self::database_notifications::AssertsDatabaseNotifications;
#[cfg(feature = "dev-mcp")]
pub use self::dev_mcp::DevMcp;
pub use self::discussions::{
    AssertsDiscussionAnswers, AssertsDiscussionBroadcasts, AssertsDiscussionMail, AssertsDiscussionNotifications,
    MessageInput,
};
pub use self::email_change::ReadsEmailChangeLinks;
pub use self::events::{EventFixture, assert_security_event, assert_write_event};
#[cfg(all(any(test, feature = "testing"), feature = "passkeys"))]
pub use self::fake_authenticator::FakeAuthenticator;
#[cfg(any(test, feature = "testing"))]
pub use self::fake_identity_provider::FakeIdentityProvider;
pub use self::field_path::{EntryName, FieldPath, IntoEntryName, IntoFieldPath};
pub use self::fixture_notification::FixtureNotification;
pub use self::form_action::TestFormAction;
pub use self::form_state::{FormStateResponse, TestFormState};
pub use self::global_search::{
    AssertableGlobalSearch, AssertsGlobalSearch, FakeGlobalSearchProvider, SearchedResource,
};
pub use self::http_case::HttpCases;
pub use self::icon_set::assert_icon_set_conforms;
pub use self::impersonation::{AssertsImpersonation, ImpersonatesUsers};
pub use self::json::{AssertsHalogenJson, OptionPage};
pub use self::mcp::{McpResponse, McpToolResult, McpTools, TestMcp};
pub use self::multi_factor_authentication::{
    FakeMultiFactorAuthenticationProvider, PassesMultiFactorChallenges, ReadsEmailAuthenticationCodes,
    app_authentication_code,
};
pub use self::page::{AssertableHalogenPage, PageOf};
pub use self::panel::{Of, TableOf, TestPanel, TestRelationManager};
pub use self::password_confirmation::ConfirmsPasswords;
pub use self::plugin::{assert_plugin_conforms, assert_plugin_conforms_in};
pub use self::plugin_app::{FixtureUser, plugin_app};
pub use self::precognition::{AssertsPrecognition, MakesPrecognitiveRequests};
pub use self::queue::{AssertsQueuedActions, RunsImportWorkflows};
pub use self::renderer::assert_renderer_conforms;
pub use self::rows::{ExportChoice, FakeExportFormat, ImportMapping, ImportOutcome};
pub use self::saved_views::SavedViewChoice;
pub use self::screens::{ScreenFault, ScreenResolution};
pub use self::smoke::{assert_nested_resource_smoke, assert_resource_smoke};
pub use self::snapshot::assert_schema_snapshot;
pub use self::store::{StoreFixtures, assert_store_conforms};
pub use self::tenancy::{assert_tenant_isolation, assert_tenant_owns};
pub use self::theme::assert_theme_conforms;
pub use self::translations::FakeTranslations;
pub use self::widgets::{WidgetData, dashboard_schema};
pub use crate::form::{FormData, IntoInput};

/// The traits whose methods the tests call, on the framework's `Application`, `TestRequest`,
/// `TestResponse` and fakes, and [`FormData`], the forms' typed input that nearly every test builds.
pub mod prelude {
    pub use super::FormData;
    pub use super::{
        AssertsApi, AssertsCollaboration, AssertsDatabaseNotifications, AssertsDiscussionAnswers,
        AssertsDiscussionBroadcasts, AssertsDiscussionMail, AssertsDiscussionNotifications, AssertsGlobalSearch,
        AssertsHalogenBroadcasts, AssertsHalogenJson, AssertsHalogenPages, AssertsImpersonation, AssertsPrecognition,
        AssertsQueuedActions, AssertsQueuedExports, ConfirmsPasswords, EventFixture, FakesAssistant, ImpersonatesUsers,
        InteractsWithHalogen, MakesPrecognitiveRequests, PassesMultiFactorChallenges, ReadsEmailAuthenticationCodes,
        ReadsEmailChangeLinks, RunsImportWorkflows, SubmitsHalogenForms,
    };
}

/// Sends requests to a panel: `app.halogen().index::<PostResource>()`.
pub trait InteractsWithHalogen: sealed::Sealed {
    /// The panel [`Admin`](crate::Admin), at the path that it registered. Call
    /// [`TestPanel::panel`] for another, as in `app.halogen().panel::<Write>()`.
    fn halogen<U: PanelUser>(&self) -> TestPanel<'_, U>;
}

impl InteractsWithHalogen for Application {
    fn halogen<U: PanelUser>(&self) -> TestPanel<'_, U> {
        TestPanel::new(self)
    }
}

/// Asserts on a Halogen page: `response.assert_halogen().resource::<PostResource>()`.
pub trait AssertsHalogenPages: sealed::Sealed {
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
pub trait SubmitsHalogenForms: sealed::Sealed {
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
