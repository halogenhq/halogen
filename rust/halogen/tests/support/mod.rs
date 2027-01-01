use std::borrow::Cow;
use std::panic::{AssertUnwindSafe, catch_unwind};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use halogen::testing::assert_panel_boots;
use halogen::{Panel, PanelId, Renderer, Row};
use laravel::Application;
use laravel::auth::{Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use serde::{Deserialize, Serialize};
use serde_json::json;

pub mod access_tokens;
pub mod renderer;
pub mod tenants;

/// The entity tag of `version`, the version of the record whose route key is `key`, as the panel's pages hold it.
pub fn version_tag(key: &str, version: &str) -> String {
    format!("\"{}\"", URL_SAFE_NO_PAD.encode(json!([key, version]).to_string()))
}

pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, Row)]
pub struct User {
    #[row(key)]
    pub id: i64,
    pub name: Cow<'static, str>,
    pub is_editor: bool,
    pub reads_metrics: bool,
    pub reads_reports: bool,
    pub works_for_anvil: bool,
}

impl User {
    pub const fn new(id: i64, name: &'static str) -> Self {
        Self {
            id,
            name: Cow::Borrowed(name),
            is_editor: false,
            reads_metrics: false,
            reads_reports: false,
            works_for_anvil: false,
        }
    }
}

pub const EDITOR: User = {
    let mut editor = User::new(1, "Ann");
    editor.is_editor = true;
    editor.reads_metrics = true;
    editor.reads_reports = true;
    editor
};
pub const WRITER: User = User::new(2, "Bao");

impl Authenticatable for User {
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

/// The session guard's provider, which finds no user: each request is sent `acting_as` its user.
struct Users;

impl UserProvider for Users {
    type User = User;

    async fn find(&self, _id: &i64) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn find_for_login(&self, _login: &str) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn update_password(&self, _user: &User, _password: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _user: &User, _token: &str) -> laravel::Result<()> {
        Ok(())
    }
}

// Like halogen::testing::plugin_app, but the notification and impersonation traits need a local user.
pub fn configure<I: PanelId>(panel: Panel<User, I>) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_providers(|providers| {
            providers.add(panel);
        })
}

pub fn create<I: PanelId>(panel: Panel<User, I>) -> Application {
    configure(panel).create()
}

pub fn boot_report(panel: &Panel<User>) -> String {
    let panic = catch_unwind(AssertUnwindSafe(|| assert_panel_boots(panel))).expect_err("the panel boots");
    *panic.downcast::<String>().expect("the report")
}
