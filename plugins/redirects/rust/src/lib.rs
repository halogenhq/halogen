//! The website's redirects in a Halogen panel. A renamed record keeps its old address, editors add redirects by hand,
//! for one address or a whole section such as `/blog/*`, and the Missing pages list the addresses that visitors asked
//! for and that the website has no page at.
//!
//! The application says who manages the redirects with [`RedirectsUser`], and which of its models have a page with
//! [`HasLink`]:
//!
//! ```ignore
//! impl RedirectsUser for User {
//!     fn can_manage_redirects(&self) -> bool {
//!         self.is_editor
//!     }
//! }
//!
//! impl HasLink for Post {
//!     const COLUMN: Column<Self, String> = Self::slug;
//!
//!     async fn link(&self, slug: &str) -> laravel::Result<Option<String>> {
//!         Ok(Some(format!("/blog/{slug}")))
//!     }
//! }
//!
//! Panel::new(AdminPolicy::view_panel).plugin_with(Redirects::default().owner::<Post>().missing_pages())
//! ```
//!
//! The plugin brings its two tables, which `migrate` runs with the application's, and the middleware
//! [`answer_old_links`], which looks only at what the website answers with a `404`. It speaks English and Vietnamese.

mod middleware;
mod missing;
mod model;
mod paths;
mod renames;
mod resource;
mod rules;

use std::any::TypeId;
use std::sync::{Mutex, PoisonError};

use halogen::i18n::Label;
use halogen::{AnyPanel, Cluster, Panel, PanelColumn, PanelId, PanelUser, Placement, Plugin};
use laravel::auth::Authenticatable;
use laravel::container::Registrar;
use laravel::event::Dispatcher;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::hash::PasswordHash;
use laravel::time::{Dates, ToSpan};
use serde::{Deserialize, Serialize};

pub use self::middleware::answer_old_links;
pub use self::missing::{AddRedirect, AddRedirectInput, AddRedirects, IgnorePage, MissingPageResource, ShowPageAgain};
pub use self::model::{
    MissingPage, MissingPageFactory, MissingPagePolicy, Redirect, RedirectFactory, RedirectPolicy, RedirectStatus,
};
pub use self::paths::path_of;
pub use self::renames::HasLink;
pub use self::resource::{CheckLink, CheckLinkInput, RedirectResource};

laravel::db::migrations!(fn migrations = "database/migrations");

/// What the Missing pages leave out unless [`ignored_paths`](Redirects::ignored_paths) says otherwise: what a scanner
/// asks for, files whose name starts with a dot, and an API's routes.
const IGNORED_PATHS: &[&str] = &["/wp-*", "*.php", "*/.*", "/api/*"];

/// What the plugin asks of the application's user, as `impl RedirectsUser for User`.
pub trait RedirectsUser: PanelUser {
    /// Whether the user adds, changes and deletes redirects, and answers the missing pages.
    fn can_manage_redirects(&self) -> bool;

    /// Whether the user sees the redirects and the missing pages. Whoever manages them does, by default.
    fn can_view_redirects(&self) -> bool {
        self.can_manage_redirects()
    }
}

/// The paths of the panels that have the plugin, whose own `404`s are no missing pages of the website.
#[derive(Default)]
pub(crate) struct Panels(Mutex<Vec<(Option<String>, String)>>);

impl Panels {
    fn add<U>(&self, panel: &AnyPanel<U>) {
        let path = panel.path().trim_end_matches('/').to_owned();
        let domain = panel.domain().map(str::to_owned);
        // A panel at the root of the website's own host shares every path with the website.
        if domain.is_some() || !path.is_empty() {
            let mut panels = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            panels.push((domain, path));
        }
    }

    pub(crate) fn has(&self, host: &str, path: &str) -> bool {
        let panels = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        panels.iter().any(|(domain, panel)| {
            domain.as_deref().is_none_or(|domain| domain == host)
                && path
                    .strip_prefix(panel.as_str())
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        })
    }
}

/// What the plugin's setters say of the website, which the provider registers once for the application.
#[derive(Clone, PartialEq)]
pub(crate) struct Settings {
    owners: Vec<TypeId>,
    pub(crate) external_origins: Vec<String>,
    pub(crate) missing_pages: bool,
    pub(crate) ignored_paths: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            owners: Vec::new(),
            external_origins: Vec::new(),
            missing_pages: false,
            ignored_paths: IGNORED_PATHS.iter().map(|path| (*path).to_owned()).collect(),
        }
    }
}

impl Settings {
    pub(crate) async fn current() -> Self {
        match laravel::resolve::<Self>().await {
            Ok(settings) => Self::clone(&settings),
            Err(_) => Self::default(),
        }
    }
}

type Listen = fn(&mut Dispatcher);

/// The plugin, which an application configures in code for its panel, as
/// `.plugin_with(Redirects::default().owner::<Post>())`.
#[derive(Clone, Default)]
pub struct Redirects {
    settings: Settings,
    listeners: Vec<Listen>,
    placement: Placement,
    across_tenants: bool,
}

impl Redirects {
    /// Keeps the old address of a renamed `M`, and forgets it with the record. The plugin hears each write that fires
    /// the model's events, in the panel or anywhere else. A bulk update of a query fires none.
    pub fn owner<M: HasLink>(mut self) -> Self {
        self.settings.owners.push(TypeId::of::<M>());
        self.listeners.push(|events| {
            events
                .listen_at_dispatch(renames::keep_old_link::<M>)
                .listen_at_dispatch(renames::forget_old_links::<M>);
        });
        self
    }

    /// Lets a redirect lead to another website, each named by its scheme and host, such as `https://shop.example`. None
    /// by default, so that nobody sends the website's visitors to a stranger's.
    pub fn external_origins<O: Into<String>>(mut self, origins: impl IntoIterator<Item = O>) -> Self {
        self.settings.external_origins = origins.into_iter().map(Into::into).collect();
        self
    }

    /// Lists the addresses that visitors asked for and that the website has no page at. Each visit writes to the
    /// database, within limits: at most 10 new addresses and 300 visits a minute, and 10,000 addresses in all.
    pub fn missing_pages(mut self) -> Self {
        self.settings.missing_pages = true;
        self
    }

    /// Leaves the addresses that match one of `paths` out of the missing pages, in which `*` stands for any
    /// characters. They replace the plugin's own: `/wp-*`, `*.php`, `*/.*` and `/api/*`.
    pub fn ignored_paths<I: Into<String>>(mut self, paths: impl IntoIterator<Item = I>) -> Self {
        self.settings.ignored_paths = paths.into_iter().map(Into::into).collect();
        self
    }

    /// Takes one list for every tenant, on a panel that has tenants: whoever sees the pages sees them all.
    pub fn across_tenants(mut self) -> Self {
        self.across_tenants = true;
        self
    }

    /// Files the pages in the application's cluster `C`, under its path and in its sub-navigation.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.placement = self.placement.cluster::<C>();
        self
    }

    /// Files the pages under the application's sidebar `group`.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.placement = self.placement.navigation_group(group);
        self
    }
}

impl<U: RedirectsUser, P: PanelId> Plugin<U, P> for Redirects {
    const ID: &'static str = "redirects";
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(RedirectsServiceProvider {
            settings: self.settings.clone(),
            listeners: self.listeners.clone(),
        });
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        let panel = panel
            .configured_resource(RedirectResource::<U>::with_configuration(self.placement.clone()))
            // A column's own closure has no user, whose policies say which records they may see.
            .resources_with(|resource, additions| {
                if resource.model() != TypeId::of::<Redirect>() {
                    return additions;
                }
                additions.add_column(
                    PanelColumn::new("record", resource::owners::<U>)
                        .label("Record")
                        .placeholder("Added by hand"),
                )
            });
        if !self.settings.missing_pages {
            return panel;
        }
        panel
            .configured_resource(MissingPageResource::<U>::with_configuration(self.placement.clone()))
            .on_prune("missing pages", || async {
                MissingPage::query()
                    .filter(MissingPage::ignored_at.is_null())
                    .filter(MissingPage::last_seen_at.lt(laravel::now().minus(30.days()).timestamp()))
                    .delete()
                    .await
            })
    }

    async fn boot(&self, panel: &AnyPanel<U>, _config: &()) -> laravel::Result<()> {
        if let Some(origin) = self
            .settings
            .external_origins
            .iter()
            .find(|origin| !paths::is_origin(origin))
        {
            return Err(laravel::Error::msg(format!(
                "its `external_origins` names `{origin}`, which isn't a scheme and a host alone, such as \
                 `https://shop.example`"
            )));
        }
        if panel.has_tenancy() && !self.across_tenants {
            return Err(laravel::Error::msg(format!(
                "the panel `{}` has tenants, and the redirects are one list for all of them: add the plugin with \
                 `Redirects::default().across_tenants()` where whoever sees the page may see every tenant's, or leave \
                 it off this panel",
                panel.id()
            )));
        }
        if *laravel::resolve::<Settings>().await? != self.settings {
            return Err(laravel::Error::msg(
                "another panel adds the plugin with other settings, and the website has one list of redirects: give \
                 both the same `owner`, `external_origins`, `missing_pages` and `ignored_paths`",
            ));
        }
        laravel::resolve::<Panels>().await?.add(panel);
        Ok(())
    }
}

struct RedirectsServiceProvider {
    settings: Settings,
    listeners: Vec<Listen>,
}

impl ServiceProvider for RedirectsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.instance(self.settings.clone());
        app.instance(Panels::default());
        app.migrations().add(migrations());
        app.translations(laravel::embed!("lang"));
        app.middleware().append(answer_old_links);
        for listen in &self.listeners {
            listen(app.events());
        }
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

impl RedirectsUser for CheckUser {
    fn can_manage_redirects(&self) -> bool {
        true
    }
}
