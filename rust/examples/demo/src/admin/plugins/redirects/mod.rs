//! The Redirects plugin: renamed posts keep their old links. A post's slug follows its headline, so
//! each rename moves the post to a new link, and the plugin keeps the old one as a `Redirect` to the
//! new, which the website answers with. Editors manage the redirects, add their own and check where a
//! reader's link leads. A writer reads, under the heading of the post they edit, that a rename keeps
//! the old link working, and an editor reads at the end of the sidebar's navigation how many
//! redirects lead to a post that no longer exists, with the list of them to download.
//!
//! The plugin installs itself as a plugin crate does: the panel that adds it runs its migration,
//! registers its listeners and reads its section from the environment, with no service provider of
//! its own and nothing in the application's `database/migrations`.

mod broken_links;
mod page;
mod resource;

use halogen::events::{RecordCreated, RecordUpdated};
use halogen::schema::PageComponent;
use halogen::{
    AnyPanel, AssetModule, CustomElements, HasLabel, HookComponent, Icon, NavigationItem, Panel, Plugin, RenderHook,
};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::event::Event;
use laravel::model::{create, update};
use laravel::str::Str;
use serde::Serialize;

pub use self::broken_links::{BrokenLinksNotice, BrokenLinksNoticeProps, broken_links};
pub use self::page::{CheckLink, CheckLinkInput, CheckLinkPage};
pub use self::resource::RedirectResource;
use crate::admin::resources::PostResource;
use crate::models::{Redirect, RedirectPolicy, RedirectStatus, User};

/// The plugin's settings, which the deploy sets.
#[derive(Clone, Section)]
pub struct RedirectsConfig {
    /// Where the website serves a post, before its slug.
    #[env("REDIRECTS_POST_PATH", default = "/posts/")]
    pub post_path: String,
    /// The website's Search Console property, whose crawl errors list the links that readers no longer
    /// reach.
    #[env("REDIRECTS_SEARCH_CONSOLE_PROPERTY", default = "https://theforge.example/")]
    pub search_console_property: String,
}

/// The plugin's bundle, which it ships inside its code as a plugin crate does, so that the host needs
/// no copy of it in `public`.
const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/redirects/dist");

laravel::db::migrations!(fn migrations = "src/admin/plugins/redirects/database/migrations");

/// Keeps the old links of renamed posts, with the `Redirect` resource, the Check a link page and a
/// link to Search Console, where editors find the links that readers no longer reach. The host
/// configures it in code for its panel, as
/// `.plugin_with(Redirects::default().navigation_group(&Desk::Administration))`.
#[derive(Default)]
pub struct Redirects {
    navigation_group: Option<&'static (dyn HasLabel + Sync)>,
}

impl Redirects {
    /// Files the link to Search Console under the host's sidebar `group`, which is otherwise among
    /// the items that lead the sidebar.
    pub fn navigation_group(mut self, group: &'static (dyn HasLabel + Sync)) -> Self {
        self.navigation_group = Some(group);
        self
    }
}

impl Plugin<User> for Redirects {
    const ID: &'static str = "redirects";
    // The schema version that the bundle in `dist` was built for, which its module lists too.
    const SCHEMA: u32 = 1;
    type Config = RedirectsConfig;

    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    /// The `redirects` table, and the listeners that keep a renamed post's old link in the save's
    /// transaction.
    fn services(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.events()
            .listen_at_dispatch(keep_old_post_links)
            .listen_at_dispatch(reserve_old_links);
    }

    fn register(&self, panel: Panel<User>, config: &RedirectsConfig) -> Panel<User> {
        let property = config.search_console_property.clone();
        let search_console = NavigationItem::new("Search Console")
            .url_with(move |_| {
                Ok(format!(
                    "https://search.google.com/search-console/index?resource_id={property}"
                ))
            })
            .open_url_in_new_tab()
            .icon(Icon::SearchCheck)
            .visible_for(RedirectPolicy::create);
        let search_console = match self.navigation_group {
            Some(group) => search_console.group(group),
            None => search_console,
        };
        panel
            .resource::<RedirectResource>()
            .page::<CheckLinkPage>()
            .navigation_item(search_console)
            .render_hook_with::<RedirectsNotice>(RenderHook::PageHeaderHeadingAfter, |hook| {
                hook.props(RedirectsNoticeProps {
                    post_path: config.post_path.clone(),
                })
                .resource::<PostResource>()
                .pages([PageComponent::ResourcesEdit])
            })
            .render_hook_with::<BrokenLinksNotice>(RenderHook::SidebarNavEnd, |hook| {
                hook.props_with(|_editor| broken_links::notice())
                    .visible_for(RedirectPolicy::create)
            })
            .authenticated_routes(|route| {
                route.get("/redirects/broken-links", broken_links::download);
            })
            .asset_module(
                AssetModule::embedded::<CustomElements>("redirects", BUNDLE, "redirects.js")
                    .components([RedirectsNotice::COMPONENT, BrokenLinksNotice::COMPONENT])
                    .stylesheets(["redirects.css"])
                    .schema(1),
            )
    }

    /// Refuses to start with a post path that the website can't serve a post under, which would keep
    /// every rename's old link as a redirect that leads nowhere: one that doesn't end before a slug,
    /// or one under the panel's own path on the website's host, where the panel answers instead.
    async fn boot(&self, panel: &AnyPanel<User>, config: &RedirectsConfig) -> laravel::Result<()> {
        let path = &config.post_path;
        if !path.starts_with('/') || !path.ends_with('/') || path.contains(['?', '#']) {
            return Err(laravel::Error::msg(format!(
                "REDIRECTS_POST_PATH `{path}` isn't a path that ends before a post's slug, such as `/posts/`"
            )));
        }
        let panel_path = panel.path().trim_end_matches('/');
        if panel.domain().is_none() && path.starts_with(&format!("{panel_path}/")) {
            return Err(laravel::Error::msg(format!(
                "REDIRECTS_POST_PATH `{path}` is under the panel's path `{}`, where the panel answers rather \
                 than the website: choose a path outside it, such as `/posts/`",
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
    /// Where the website serves a post, before its slug.
    pub post_path: String,
}

/// The banner under the heading of a post's edit page that a renamed post keeps its old link, which
/// tells a writer that a better headline breaks no link.
pub struct RedirectsNotice;

impl HookComponent for RedirectsNotice {
    const COMPONENT: &'static str = "RedirectsNotice";
    type Props = RedirectsNoticeProps;
}

/// Keeps the old link of a post whose headline, and with it its slug, a save of the panel changed, in
/// the save's transaction.
pub async fn keep_old_post_links(event: Event<RecordUpdated>) -> laravel::Result<()> {
    let Some(title) = event.change("title").filter(|_| event.resource == "posts") else {
        return Ok(());
    };
    let (Some(old), Some(new)) = (title.old.as_str(), title.new.as_str()) else {
        return Ok(());
    };
    let (from, to) = (post_link(old), post_link(new));
    if from != to {
        keep(event.key.as_i64(), &from, &to).await?;
    }
    Ok(())
}

/// Refuses a new post a link that leads elsewhere, in the save's transaction.
pub async fn reserve_old_links(event: Event<RecordCreated>) -> laravel::Result<()> {
    let title = event.change("title").filter(|_| event.resource == "posts");
    match title.and_then(|title| title.new.as_str()) {
        Some(title) => claim(event.key.as_i64(), &post_link(title)).await,
        None => Ok(()),
    }
}

/// Where the website serves the post titled `title`.
fn post_link(title: &str) -> String {
    let config = laravel::config();
    format!("{}{}", config.section::<RedirectsConfig>().post_path, title.slug())
}

/// Leads `from` to `to`: the links that led to `from` lead to `to` directly, so that a reader takes
/// one redirect, and `to`, a live link again, leads nowhere else. An editor's redirect of `from`
/// stays as the editor set it.
async fn keep(post_id: Option<i64>, from: &str, to: &str) -> laravel::Result<()> {
    claim(post_id, to).await?;
    update!(Redirect::query().filter(Redirect::to_path.eq(from)) { to_path: to }).await?;
    if !Redirect::query().filter(Redirect::from_path.eq(from)).exists().await? {
        create!(Redirect {
            post_id,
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
async fn claim(post_id: Option<i64>, path: &str) -> laravel::Result<()> {
    let Some(redirect) = Redirect::query().filter(Redirect::from_path.eq(path)).first().await? else {
        return Ok(());
    };
    if redirect.post_id.is_none() || redirect.post_id != post_id {
        return Err(laravel::abort_with(
            409,
            format!(
                "The address \"{path}\" is an old link that leads to {}. Choose another title.",
                redirect.to_path
            ),
        ));
    }
    Redirect::query().filter(Redirect::id.eq(redirect.id)).delete().await?;
    Ok(())
}
