//! The Redirects plugin of Halogen panels: renamed posts keep their old links. A post's slug follows
//! its title, so each rename moves the post to a new link, and the plugin keeps the old one as a
//! [`Redirect`] to the new, which [`answer`] gives the website to answer with. Editors manage the
//! redirects, add their own and check where a reader's link leads. A writer reads, under the heading of the post they
//! edit, that a rename keeps the old link working, with the post's own old links, and an editor reads
//! at the end of the sidebar's navigation how many redirects lead to a post that no longer exists,
//! with the list of them to download.
//!
//! The plugin knows nothing of the application's models. The application implements
//! [`RedirectsUser`] for its user, which says who keeps and who reads the links, and [`PostLinks`]
//! for the resource of its posts, which says which field a post's link follows, which posts the
//! website serves and what each is titled; then it adds the plugin to its panel:
//!
//! ```ignore
//! Panel::new(ability!(AdminPolicy::view_panel))
//!     .resource::<PostResource>()
//!     .plugin_with(Redirects::<PostResource>::default().cluster::<WebsiteCluster>())
//! ```
//!
//! The panel brings the plugin's [`RedirectsServiceProvider`], with its migration, the listeners that
//! keep a renamed post's old link, and its settings from the environment. A redirect keeps its
//! post's key in `post_id`, which the plugin's table can't constrain, since it knows no posts table:
//! the application adds the foreign key in a migration of its own, which removes a deleted post's
//! kept links with it.

mod answer;
mod broken_links;
mod model;
mod page;
mod resource;

use std::any::TypeId;
use std::collections::{BTreeMap, HashMap};
use std::marker::PhantomData;
use std::sync::Arc;

use halogen::events::{RecordCreated, RecordUpdated};
use halogen::i18n::Label;
use halogen::schema::PageComponent;
use halogen::{
    AnyPanel, AssetModule, Cluster, CustomElements, HookComponent, HookPage, Icon, NavigationItem, Panel, PanelColumn,
    PanelId, PanelUser, Placement, Plugin, RenderHook, Resource, ability,
};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::event::Event;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::lang;
use laravel::model::{create, update};
use serde::Serialize;
use serde_json::Value;

pub use self::answer::answer;
pub use self::broken_links::{BrokenLinksNotice, BrokenLinksNoticeProps, broken_links, download};
pub use self::model::{Redirect, RedirectFactory, RedirectPolicy, RedirectStatus};
pub use self::page::{CheckLinkPage, LinksOverview, path_of};
pub use self::resource::RedirectResource;

/// What the plugin needs from the application's user: who keeps the website's links and who reads
/// them. The application implements it for its user, as `impl RedirectsUser for User`.
pub trait RedirectsUser: PanelUser {
    /// Whether the user adds, changes and removes redirects.
    fn can_keep_links(&self) -> bool;

    /// Whether the user reads the redirects and checks where a reader's link leads.
    fn can_read_links(&self) -> bool;
}

/// The application's resource of the website's posts, which the website serves at the plugin's
/// post path, each at an ending that follows one of its fields: the plugin keeps a post's old link
/// when a save of the resource changes that field, and lists them in its banner on the post's edit
/// page. The application implements it for its resource, as `impl PostLinks for PostResource`.
pub trait PostLinks: Default + Send + Sync + 'static {
    /// The field that a post's link follows, such as `title`.
    const TITLE_FIELD: &'static str;

    /// What follows the post path in the link of the post whose key is `id` once it is titled `title`,
    /// such as its slug.
    fn link_ending(id: i64, title: &str) -> impl Future<Output = laravel::Result<String>> + Send;

    /// The endings of the links of every post, which the redirects that lead nowhere miss.
    fn link_endings() -> impl Future<Output = laravel::Result<Vec<String>>> + Send;

    /// The titles of the posts whose keys are `ids`, by key, which the list of the redirects shows
    /// beside the links that each post kept.
    fn titles(ids: Vec<i64>) -> impl Future<Output = laravel::Result<HashMap<i64, String>>> + Send;
}

/// The plugin's settings, which the deploy sets.
#[derive(Clone, Section)]
pub struct RedirectsConfig {
    /// Where the website serves a post, before its ending.
    #[env("REDIRECTS_POST_PATH", default = "/read/")]
    pub post_path: String,
    /// The website's Search Console property, whose crawl errors list the links that readers no longer
    /// reach.
    #[env("REDIRECTS_SEARCH_CONSOLE_PROPERTY", default = "https://theforge.example/")]
    pub search_console_property: String,
}

/// The plugin's bundle, which the crate embeds, so that the application needs no copy of it in
/// `public`. The panel serves it at `/vendor/redirects/`.
const BUNDLE: Embedded = laravel::embed!("dist");

laravel::db::migrations!(fn migrations = "database/migrations");

/// The plugin's settings, its `redirects` table, and the listeners that keep a renamed post's old link
/// in the save's transaction, for the posts of the application's resource `R`.
pub struct RedirectsServiceProvider<R> {
    // Read once: a write event can run deep in a request, as a sync queue's import chunk does.
    posts: Arc<str>,
    resource: PhantomData<fn() -> R>,
}

impl<R: PostLinks> ServiceProvider for RedirectsServiceProvider<R> {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.translations(laravel::embed!("lang"));
        let (renamed, created) = (self.posts.clone(), self.posts.clone());
        app.events()
            .listen_at_dispatch(move |event: Event<RecordUpdated>| keep_old_post_links::<R>(renamed.clone(), event))
            .listen_at_dispatch(move |event: Event<RecordCreated>| reserve_old_links::<R>(created.clone(), event));
    }
}

/// Keeps the old links of the posts of the application's resource `R`, with the `Redirect`
/// resource, the Check a link page and a link to Search Console, where editors find the links that
/// readers fail to reach. The application configures it in code for its panel, as
/// `.plugin_with(Redirects::<PostResource>::default().cluster::<WebsiteCluster>())`.
pub struct Redirects<R> {
    placement: Placement,
    posts: PhantomData<fn() -> R>,
}

impl<R> Default for Redirects<R> {
    fn default() -> Self {
        Self {
            placement: Placement::default(),
            posts: PhantomData,
        }
    }
}

impl<R> Redirects<R> {
    /// Files the redirects and Check a link in the application's cluster `C`, under its path and in its
    /// sub-navigation, and the link to Search Console under the cluster's sidebar group.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.placement = self.placement.cluster::<C>();
        self
    }

    /// Files the redirects, Check a link and the link to Search Console under the application's
    /// sidebar `group`, which are otherwise among the items that lead the sidebar.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.placement = self.placement.navigation_group(group);
        self
    }
}

impl<U, P, R> Plugin<U, P> for Redirects<R>
where
    U: RedirectsUser,
    P: PanelId,
    R: PostLinks + Resource<U>,
{
    const ID: &'static str = "redirects";
    // The schema version that the bundle in `dist` was built for, which its module lists too.
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    const MANIFEST_DIR: Option<&'static str> = Some(env!("CARGO_MANIFEST_DIR"));
    type Config = RedirectsConfig;

    fn providers(&self, providers: &mut Providers) {
        providers.add(RedirectsServiceProvider::<R> {
            posts: R::default().identity().slug().into(),
            resource: PhantomData,
        });
    }

    fn register(&self, panel: Panel<U, P>, config: &RedirectsConfig) -> Panel<U, P> {
        let (property, post_path) = (config.search_console_property.clone(), config.post_path.clone());
        let search_console = NavigationItem::new("Search Console")
            .url_with(move |_| {
                Ok(format!(
                    "https://search.google.com/search-console/index?resource_id={property}"
                ))
            })
            .open_url_in_new_tab()
            .icon(Icon::SearchCheck)
            .visible_for(ability!(RedirectPolicy::create::<U>));
        let search_console = match self.placement.sidebar_group() {
            Some(group) => search_console.group(group),
            None => search_console,
        };
        let placement = self.placement.clone();
        panel
            .configured_resource(RedirectResource::<U>::with_configuration(self.placement.clone()))
            // Only the application reads its posts' titles, so the list gets their column here.
            .resources_with(|resource, additions| {
                if resource.model() != TypeId::of::<Redirect>() {
                    return additions;
                }
                additions.add_column(
                    PanelColumn::new("post", post_titles::<U, R>)
                        .label("Post")
                        .placeholder("Added by an editor")
                        .toggleable_hidden_by_default(),
                )
            })
            .page_with::<CheckLinkPage<U>>(move |page| page.placement(&placement))
            .navigation_item(search_console)
            .render_hook_with::<RedirectsNotice>(RenderHook::PageHeaderHeadingAfter, |hook| {
                hook.props_with(move |_writer, page| notice(post_path.clone(), page))
                    .resource::<R>()
                    .pages([PageComponent::ResourcesEdit])
            })
            .render_hook_with::<BrokenLinksNotice>(RenderHook::SidebarNavEnd, |hook| {
                hook.props_with(|_editor, _page| broken_links::notice::<U, R>())
                    .visible_for(ability!(RedirectPolicy::create::<U>))
            })
            .authenticated_routes(|route| {
                route.get("/redirects/broken-links", download::<U, R>);
            })
            .asset_module(
                AssetModule::embedded(CustomElements, "redirects", BUNDLE, "redirects.js")
                    .components([RedirectsNotice::COMPONENT, BrokenLinksNotice::COMPONENT])
                    .stylesheets(["redirects.css"])
                    .schema(1),
            )
    }

    /// Refuses to start with a post path that the website can't serve a post under, which would keep
    /// every rename's old link as a redirect that leads nowhere: one that doesn't end before a slug,
    /// or one under the panel's own path on the website's host, where the panel answers instead.
    async fn boot(&self, panel: &AnyPanel<U>, config: &RedirectsConfig) -> laravel::Result<()> {
        let path = &config.post_path;
        if !path.starts_with('/') || !path.ends_with('/') || path.contains(['?', '#']) {
            return Err(laravel::Error::msg(format!(
                "REDIRECTS_POST_PATH `{path}` isn't a path that ends before a post's slug, such as `/read/`"
            )));
        }
        let panel_path = panel.path().trim_end_matches('/');
        if panel.domain().is_none() && path.starts_with(&format!("{panel_path}/")) {
            return Err(laravel::Error::msg(format!(
                "REDIRECTS_POST_PATH `{path}` is under the panel's path `{}`, where the panel answers rather \
                 than the website: choose a path outside it, such as `/read/`",
                panel.path(),
            )));
        }
        Ok(())
    }
}

/// What `RedirectsNotice` receives as `props`, which
/// `resources/js/halogen/redirects-notice.schema.json` describes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RedirectsNoticeProps {
    /// Where the website serves a post, before its ending.
    pub post_path: String,
    /// The old links of the post whose edit page it heads, oldest first, which still lead to it.
    pub old_links: Vec<String>,
    /// That a renamed post keeps its old links, in the user's language, with `:path` for `post_path`.
    pub kept: String,
    /// That the post's old links lead to it, in the user's language, with `:links` for `old_links`.
    pub old_links_lead: String,
}

/// The banner under the heading of a post's edit page that a renamed post keeps its old link, with
/// the old links that the post kept, which tells a writer that a better title breaks no link.
pub struct RedirectsNotice;

/// The banner's props on `page`, a post's edit page, which each visit computes: the old links that
/// the post kept, read once the page read the post under its policy.
async fn notice(post_path: String, page: HookPage) -> laravel::Result<RedirectsNoticeProps> {
    let old_links = match page.record_key().and_then(Value::as_i64) {
        Some(post_id) => {
            Redirect::query()
                .filter(Redirect::post_id.eq(post_id))
                .order_by(Redirect::id.asc())
                .pluck(Redirect::from_path)
                .await?
        }
        None => Vec::new(),
    };
    Ok(RedirectsNoticeProps {
        post_path,
        old_links,
        kept: lang::get!("Renamed posts keep their old :path links."),
        old_links_lead: lang::get!("This post's old links lead here: :links."),
    })
}

impl HookComponent for RedirectsNotice {
    const COMPONENT: &'static str = "RedirectsNotice";
    type Props = RedirectsNoticeProps;
}

/// The title of the post that kept each of the redirects whose keys are `keys`.
async fn post_titles<U, R: PostLinks>(
    _slug: &str,
    keys: &[String],
    _user: Option<&U>,
) -> laravel::Result<BTreeMap<String, Value>> {
    let ids: Vec<i64> = keys.iter().filter_map(|key| key.parse().ok()).collect();
    let kept: Vec<(i64, i64)> = Redirect::query()
        .filter(Redirect::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .filter_map(|redirect| Some((redirect.id, redirect.post_id?)))
        .collect();
    let titles = R::titles(kept.iter().map(|(_, post)| *post).collect()).await?;
    Ok(kept
        .into_iter()
        .filter_map(|(redirect, post)| Some((redirect.to_string(), titles.get(&post)?.as_str().into())))
        .collect())
}

/// Keeps the old link of a post whose title, and with it its slug, a save of the panel changed, in
/// the save's transaction. `posts` is the slug of the posts' resource.
pub async fn keep_old_post_links<R: PostLinks>(posts: Arc<str>, event: Event<RecordUpdated>) -> laravel::Result<()> {
    if event.resource != *posts {
        return Ok(());
    }
    let Some(title) = event.change(R::TITLE_FIELD) else {
        return Ok(());
    };
    let (Some(post_id), Some(old), Some(new)) = (event.key.as_i64(), title.old.as_str(), title.new.as_str()) else {
        return Ok(());
    };
    let (from, to) = (post_link::<R>(post_id, old).await?, post_link::<R>(post_id, new).await?);
    if from != to {
        keep(post_id, &from, &to).await?;
    }
    Ok(())
}

/// Refuses a new post a link that leads elsewhere, in the save's transaction. `posts` is the slug of
/// the posts' resource.
pub async fn reserve_old_links<R: PostLinks>(posts: Arc<str>, event: Event<RecordCreated>) -> laravel::Result<()> {
    if event.resource != *posts {
        return Ok(());
    }
    let title = event.change(R::TITLE_FIELD).and_then(|title| title.new.as_str());
    let (Some(post_id), Some(title)) = (event.key.as_i64(), title) else {
        return Ok(());
    };
    claim(post_id, &post_link::<R>(post_id, title).await?).await
}

/// Where the website serves the post `post_id` once it is titled `title`.
async fn post_link<R: PostLinks>(post_id: i64, title: &str) -> laravel::Result<String> {
    let ending = R::link_ending(post_id, title).await?;
    let config = laravel::config();
    Ok(format!("{}{ending}", config.section::<RedirectsConfig>().post_path))
}

/// Leads `from` to `to`: the links that led to `from` lead to `to` directly, so that a reader takes
/// one redirect, and `to`, a live link again, leads nowhere else. An editor's redirect of `from`
/// stays as the editor set it.
async fn keep(post_id: i64, from: &str, to: &str) -> laravel::Result<()> {
    claim(post_id, to).await?;
    update!(Redirect::query().filter(Redirect::to_path.eq(from)) { to_path: to }).await?;
    if !Redirect::query().filter(Redirect::from_path.eq(from)).exists().await? {
        create!(Redirect {
            post_id: Some(post_id),
            from_path: from,
            to_path: to,
            status: RedirectStatus::MovedPermanently,
        })
        .await?;
    }
    Ok(())
}

/// Gives the post `post_id` the link `path`, which stops leading elsewhere when it is the post's own
/// old link. Another post's old link, or an editor's redirect, refuses it: its readers would land on
/// this post, and only an editor changes where a link leads.
async fn claim(post_id: i64, path: &str) -> laravel::Result<()> {
    let Some(redirect) = Redirect::query().filter(Redirect::from_path.eq(path)).first().await? else {
        return Ok(());
    };
    if redirect.post_id != Some(post_id) {
        return Err(laravel::abort_with(
            409,
            lang::get!(
                "The address \":path\" is an old link that leads to :to. Choose another title.",
                path = path,
                to = redirect.to_path
            ),
        ));
    }
    Redirect::query().filter(Redirect::id.eq(redirect.id)).delete().await?;
    Ok(())
}
