use std::path::Path;

use laravel::Application;
use laravel::auth::{Authenticatable, UserProvider};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use serde::{Deserialize, Serialize};

use crate::{Panel, PanelId};

/// The user of a plugin crate's tests, which has no user model of its own: a plugin generic over the
/// host's user implements its user trait for it, as a host does for its own `User`, and each request
/// is sent [`acting_as`](laravel::testing::TestRequest::acting_as) one. The implementation lives in
/// the crate's unit tests, under `src/`: Rust's orphan rule refuses it in `tests/`, where both the
/// trait and the type belong to other crates. It serializes and deserializes, so a job that carries
/// the user, as a resource's queued work may, runs with it.
///
/// ```ignore
/// impl announcements::AnnouncementsUser for FixtureUser {
///     fn can_publish_announcements(&self) -> bool {
///         self.id == 1
///     }
/// }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FixtureUser {
    /// The user's key, which the session holds.
    pub id: i64,
    /// The user's name, which the panel's user menu shows.
    pub name: String,
}

impl FixtureUser {
    /// A user with the key `id` and the name `name`.
    pub fn new(id: i64, name: impl Into<String>) -> Self {
        Self { id, name: name.into() }
    }
}

impl Authenticatable for FixtureUser {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

struct FixtureUsers;

impl UserProvider for FixtureUsers {
    type User = FixtureUser;

    async fn find(&self, _id: &i64) -> laravel::Result<Option<FixtureUser>> {
        Ok(None)
    }

    async fn find_for_login(&self, _login: &str) -> laravel::Result<Option<FixtureUser>> {
        Ok(None)
    }

    async fn update_password(&self, _user: &FixtureUser, _password: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _user: &FixtureUser, _token: &str) -> laravel::Result<()> {
        Ok(())
    }
}

/// The application of a plugin crate's feature tests, as laravel-rust's packages guide builds a
/// package's: the `testing` environment at `base_path`, `panel` registered as its provider, the
/// session guard over [`FixtureUser`]s, and [`refresh_database`](ApplicationBuilder::refresh_database)
/// on an in-memory SQLite database, which each test migrates afresh. The panel brings the plugin's
/// service providers ([`Plugin::providers`](crate::Plugin::providers)), and with them its migrations,
/// as a host's panel does, and the plugin's crate enables laravel-rust's `database-sqlite` in its
/// dev-dependencies.
///
/// The result is the builder, so a test adds what its plugin needs, and a crate that tests on
/// PostgreSQL as well sets its own `DATABASE_URL` with [`with_env`](ApplicationBuilder::with_env):
///
/// ```ignore
/// use halogen::testing::{FixtureUser, plugin_app};
/// use halogen::{Panel, any_user};
/// use laravel::foundation::ApplicationBuilder;
/// use laravel::testing::prelude::*;
///
/// fn configure() -> ApplicationBuilder {
///     let panel = Panel::new(any_user::<FixtureUser>)
///         .renderer::<my_renderer::MyRenderer>()
///         .plugin::<announcements::Announcements>();
///     plugin_app(env!("CARGO_MANIFEST_DIR"), panel)
/// }
///
/// fn create() -> Application {
///     configure().create()
/// }
///
/// #[laravel::test(app = create)]
/// async fn the_board_lists_its_announcements(app: Application) {
///     app.halogen()
///         .index::<announcements::AnnouncementResource<FixtureUser>>()
///         .acting_as(&FixtureUser::new(1, "Ada"))
///         .await
///         .assert_ok();
/// }
/// ```
pub fn plugin_app<I: PanelId>(base_path: impl AsRef<Path>, panel: Panel<FixtureUser, I>) -> ApplicationBuilder {
    Application::configure()
        .for_testing(base_path)
        .with_env("DATABASE_URL", "sqlite::memory:")
        .refresh_database()
        .with_services(|app| {
            app.instance(FixtureUsers);
        })
        .with_auth(|auth, _| {
            auth.session::<FixtureUsers>();
        })
        .with_providers(|providers| {
            providers.add(panel);
        })
}

#[cfg(test)]
mod tests {
    use super::FixtureUser;

    #[test]
    fn a_fixture_user_comes_back_from_a_jobs_payload() {
        let user = FixtureUser::new(7, "Ada");
        let payload = serde_json::to_string(&user).unwrap();
        assert_eq!(payload, r#"{"id":7,"name":"Ada"}"#);
        assert_eq!(serde_json::from_str::<FixtureUser>(&payload).unwrap(), user);
    }
}
