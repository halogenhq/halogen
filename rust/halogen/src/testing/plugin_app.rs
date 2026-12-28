use std::marker::PhantomData;
use std::path::Path;

use laravel::Application;
use laravel::auth::{Authenticatable, UserProvider};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use serde::{Deserialize, Serialize};

use super::fixture_notification::fixture_migrations;
use crate::{Panel, PanelId, PanelUser};

/// A user of a plugin crate's tests, for a plugin that asks nothing of its users beyond [`PanelUser`]:
/// each request is sent [`acting_as`](laravel::testing::TestRequest::acting_as) one. A plugin with a
/// user trait of its own tests with users of a type that its tests declare, which implement the trait
/// beside it under `tests/`, as Rust's orphan rule allows for a type of the test's own. It serializes
/// and deserializes, so a job that carries the user, as a resource's queued work may, runs with it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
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

// The test kit's notifications keep the user's by their key.
impl laravel::notification::Receives<crate::Database> for FixtureUser {
    fn route(&self) -> Option<crate::NotifiableKey> {
        Some(crate::NotifiableKey::new(self.id))
    }
}

// A test signs its user in with `acting_as`, so the guard looks nobody up.
struct FixtureUsers<U>(PhantomData<fn() -> U>);

impl<U: PanelUser> UserProvider for FixtureUsers<U> {
    type User = U;

    async fn find(&self, _id: &U::Id) -> laravel::Result<Option<U>> {
        Ok(None)
    }

    async fn find_for_login(&self, _login: &str) -> laravel::Result<Option<U>> {
        Ok(None)
    }

    async fn update_password(&self, _user: &U, _password: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _user: &U, _token: &str) -> laravel::Result<()> {
        Ok(())
    }
}

/// The application of a plugin crate's feature tests, as laravel-rust's packages guide builds a
/// package's: the `testing` environment at `base_path`, `panel` registered as its provider, the
/// session guard over the panel's users, whom each request signs in with
/// [`acting_as`](laravel::testing::TestRequest::acting_as), and
/// [`refresh_database`](ApplicationBuilder::refresh_database) on an in-memory SQLite database, which
/// each test migrates afresh. The panel brings the plugin's service providers
/// ([`Plugin::providers`](crate::Plugin::providers)), and with them its migrations, as a host's panel
/// does, and the plugin's crate enables laravel-rust's `database-sqlite` in its dev-dependencies. The
/// application migrates the table of [`FixtureNotification`](super::FixtureNotification) too, for a
/// panel that shows database notifications.
///
/// The users are [`FixtureUser`]s for a plugin that asks nothing more of them, and of a type that the
/// tests declare for a plugin with a user trait, such as an editor whom it lets publish and one whom it
/// doesn't.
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
pub fn plugin_app<U: PanelUser, I: PanelId>(base_path: impl AsRef<Path>, panel: Panel<U, I>) -> ApplicationBuilder {
    Application::configure()
        .for_testing(base_path)
        .with_env("DATABASE_URL", "sqlite::memory:")
        .refresh_database()
        .with_migrations(fixture_migrations())
        .with_services(|app| {
            app.instance(FixtureUsers::<U>(PhantomData));
        })
        .with_auth(|auth, _| {
            auth.session::<FixtureUsers<U>>();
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
