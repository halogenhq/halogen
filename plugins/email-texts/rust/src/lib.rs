//! The words of the emails that the application sends, which the team writes in a Halogen panel, in each language.
//!
//! The application says which emails it sends: the tags that each fills, its default text and a sample. The mailable
//! implements [`EmailText`] and builds its message from a [`Text`], and the panel adds the plugin with it:
//!
//! ```ignore
//! Panel::new(AdminPolicy::view_panel).plugin_with(
//!     EmailTexts::default()
//!         .email::<OrderShipped>()
//!         .locale("en", "English")
//!         .locale("vi", "Tiếng Việt"),
//! )
//! ```
//!
//! Each email has a page of its texts, one a language, which shows the draft as the email and sends a test. The code's
//! text goes out until the team changes it, and in place of a text that names a tag that is gone.
//! [`EmailTextsUser`] says who reads the texts, who changes them and who sends a test. The plugin brings the table's
//! migration, which `migrate` runs with the application's, and speaks English and Vietnamese.

mod actions;
mod email;
mod faults;
mod policy;
mod preview;
mod resource;
mod settings;
mod state;
mod stored;
mod text;
mod texts;

use std::marker::PhantomData;

use halogen::i18n::Label;
use halogen::{Admin, AnyPanel, AssetModule, Cluster, CustomElements, Icon, Panel, PanelId, Placement, Plugin};
use laravel::auth::Authenticatable;
use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::hash::PasswordHash;
use serde::{Deserialize, Serialize};

pub use self::actions::{ResetText, SendTest, TestInput};
pub use self::email::{DefaultText, EmailText, button};
pub use self::policy::{EmailTextsPolicy, EmailTextsUser};
pub use self::resource::{EmailPage, EmailTextResource};
use self::settings::{Panels, Settings};
pub use self::state::State;
pub use self::text::Text;
pub use self::texts::{Details, LanguageText, Texts};

laravel::db::migrations!(fn migrations = "database/migrations");

const BUNDLE: Embedded = laravel::embed!("dist");

const PREVIEW: &str = "EmailTextsPreview";

/// The Email texts plugin in the panel `P` of the users `U`. Each email that [`email`](Self::email) names has a page of
/// its texts, in the plugin's cluster unless the application names a place.
pub struct EmailTexts<U, P: PanelId = Admin> {
    emails: Vec<Email<U, P>>,
    locales: Vec<(String, Label)>,
    tenant_texts: bool,
    placement: Placement,
}

struct Email<U, P: PanelId> {
    name: &'static str,
    add: fn(Panel<U, P>, Placement) -> Panel<U, P>,
    provide: fn(&mut Providers),
}

impl<U, P: PanelId> Default for EmailTexts<U, P> {
    fn default() -> Self {
        Self {
            emails: Vec::new(),
            locales: Vec::new(),
            tenant_texts: false,
            placement: Placement::default().cluster::<EmailTextsCluster>(),
        }
    }
}

impl<U: EmailTextsUser, P: PanelId> EmailTexts<U, P> {
    /// Adds the page of the email `E`, in the order of the calls.
    pub fn email<E: EmailText>(mut self) -> Self {
        self.emails.push(Email {
            name: E::NAME,
            add: |panel, placement| {
                panel.configured_resource(EmailTextResource::<U, E>::with_configuration(EmailPage::of::<E>(
                    placement,
                )))
            },
            provide: |providers| {
                providers.add(EmailServiceProvider::<E>(PhantomData));
            },
        });
        self
    }

    /// Adds a language that the emails go out in, by its tag and its own name, as in `locale("vi", "Tiếng Việt")`.
    /// Without any, the texts are in the panel's [`content_locale`](Panel::content_locale)s, or in the languages that
    /// the panel speaks, each by its tag.
    pub fn locale(mut self, tag: impl Into<String>, name: impl Into<Label>) -> Self {
        self.locales.push((tag.into(), name.into()));
        self
    }

    /// Gives each of the panel's tenants texts of its own, over the application's, which then go out where a tenant
    /// has none. The mailable loads them with [`Text::load_tenant`].
    pub fn tenant_texts(mut self) -> Self {
        self.tenant_texts = true;
        self
    }

    /// Files the pages in the application's cluster `C`, under its path and in its sub-navigation.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.placement = Placement::default().cluster::<C>();
        self
    }

    /// Files the pages under the application's sidebar `group`, out of the plugin's cluster.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.placement = Placement::default().navigation_group(group);
        self
    }
}

impl<U: EmailTextsUser, P: PanelId> Plugin<U, P> for EmailTexts<U, P> {
    const ID: &'static str = "email-texts";
    // The schema version that the bundle in `dist` was built for, which its asset module lists too.
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    const MANIFEST_DIR: Option<&'static str> = Some(env!("CARGO_MANIFEST_DIR"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(EmailTextsServiceProvider);
        for email in &self.emails {
            (email.provide)(providers);
        }
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        let panel = panel.asset_module(
            AssetModule::embedded(CustomElements, "email-texts-panel", BUNDLE, "email-texts.js")
                .components([PREVIEW])
                .stylesheets(["email-texts.css"])
                .schema(1),
        );
        self.emails
            .iter()
            .fold(panel, |panel, email| (email.add)(panel, self.placement.clone()))
    }

    async fn boot(&self, panel: &AnyPanel<U>, _config: &()) -> laravel::Result<()> {
        let refused = |problem: String| Err(laravel::Error::msg(problem));
        for (at, email) in self.emails.iter().enumerate() {
            if self.emails[..at].iter().any(|before| before.name == email.name) {
                return refused(format!(
                    "two emails of the panel `{}` have the name `{}`: give each its own `NAME`",
                    panel.id(),
                    email.name
                ));
            }
        }
        if self.tenant_texts && !panel.has_tenancy() {
            return refused(format!(
                "`tenant_texts` needs the panel `{}` to have tenants: add `Panel::tenant`, or leave `tenant_texts` out",
                panel.id()
            ));
        }
        let mut locales = self.locales.clone();
        if locales.is_empty() {
            let content = panel.content_locales().into_iter();
            locales = content.map(|(tag, name)| (tag.to_owned(), name.clone())).collect();
        }
        if locales.is_empty() {
            let spoken = panel.locales().into_iter();
            locales = spoken.map(|tag| (tag.to_owned(), tag.into())).collect();
        }
        laravel::resolve::<Panels>().await?.insert::<U>(
            panel.id(),
            Settings {
                locales,
                tenant_texts: self.tenant_texts,
            },
        );
        Ok(())
    }
}

/// The cluster of the emails' pages.
struct EmailTextsCluster;

impl Cluster for EmailTextsCluster {
    const SLUG: &'static str = "email-texts";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::Mail);

    fn title() -> Label {
        "Email texts".into()
    }
}

struct EmailTextsServiceProvider;

impl ServiceProvider for EmailTextsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.instance(Panels::default());
        app.translations(laravel::embed!("lang"));
        app.views()
            .namespace("halogen-email-texts", laravel::embed!("resources/views"));
    }
}

// One for each email, since Laravel registers a provider of a type once.
struct EmailServiceProvider<E>(PhantomData<fn() -> E>);

impl<E: EmailText> ServiceProvider for EmailServiceProvider<E> {
    fn register(&self, app: &mut Registrar) {
        app.instance(Texts::<E>::default());
    }
}

/// The user whom the plugin directory's check signs in, who may do everything.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CheckUser {
    pub id: i64,
}

impl Authenticatable for CheckUser {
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

impl EmailTextsUser for CheckUser {
    fn can_view_email_texts(&self) -> bool {
        true
    }

    fn can_manage_email_texts(&self) -> bool {
        true
    }
}
