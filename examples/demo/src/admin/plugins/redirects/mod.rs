//! The Redirects plugin: renamed posts keep their old links. A post's slug follows its headline, so
//! each rename moves the post to a new link, and the plugin keeps the old one as a `Redirect` to the
//! new, which the website answers with. Editors manage the redirects, add their own and check where a
//! reader's link leads, and every staff member reads, at the end of the sidebar's navigation, that a
//! rename keeps the old link working.

mod page;
mod resource;

use halogen::events::{RecordCreated, RecordUpdated};
use halogen::{AssetModule, CustomElements, HookComponent, Icon, NavigationItem, Panel, Plugin, RenderHook};
use laravel::config::Section;
use laravel::embed::Embedded;
use laravel::event::{Event, listener};
use laravel::model::{create, update};
use laravel::str::Str;
use serde::Serialize;

pub use self::page::{CheckLink, CheckLinkInput, CheckLinkPage};
pub use self::resource::RedirectResource;
use crate::admin::navigation::Desk;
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

/// Keeps the old links of renamed posts, with the `Redirect` resource, the Check a link page and a
/// link to Search Console, where editors find the links that readers no longer reach.
#[derive(Default)]
pub struct Redirects;

impl Plugin<User> for Redirects {
    const ID: &'static str = "redirects";
    const SCHEMA: u32 = halogen::schema::VERSION;
    type Config = RedirectsConfig;

    fn register(&self, panel: Panel<User>, config: &RedirectsConfig) -> Panel<User> {
        let property = config.search_console_property.clone();
        panel
            .resource::<RedirectResource>()
            .page::<CheckLinkPage>()
            .navigation_item(
                NavigationItem::new("Search Console")
                    .url_using(move |_| {
                        Ok(format!(
                            "https://search.google.com/search-console/index?resource_id={property}"
                        ))
                    })
                    .open_url_in_new_tab()
                    .icon(Icon::SearchCheck)
                    .group(Desk::Administration)
                    .visible(RedirectPolicy::create),
            )
            .render_hook::<RedirectsNotice>(
                RenderHook::SidebarNavEnd,
                RedirectsNoticeProps {
                    post_path: config.post_path.clone(),
                },
            )
            .asset_module(
                AssetModule::embedded::<CustomElements>("redirects", BUNDLE, "redirects.js")
                    .components([RedirectsNotice::COMPONENT]),
            )
    }
}

/// What `RedirectsNotice` receives as `props`, which `cargo test` exports to
/// `resources/js/halogen/redirects-notice.gen.ts`.
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/redirects-notice.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct RedirectsNoticeProps {
    /// Where the website serves a post, before its slug.
    pub post_path: String,
}

/// The notice at the end of the sidebar's navigation that a renamed post keeps its old link, which
/// tells a writer that a better headline breaks no link.
pub struct RedirectsNotice;

impl HookComponent for RedirectsNotice {
    const COMPONENT: &'static str = "RedirectsNotice";
    type Props = RedirectsNoticeProps;
}

/// Keeps the old link of a post whose headline, and with it its slug, a save of the panel changed, in
/// the save's transaction.
#[listener(at_dispatch)]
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
#[listener(at_dispatch)]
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
