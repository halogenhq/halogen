//! The Redirects plugin: renamed posts keep their old links. A post's slug follows its headline, so
//! each rename moves the post to a new link, and the plugin keeps the old one as a `Redirect` to the
//! new, which the website answers with. Editors manage the redirects, add their own and check where a
//! reader's link leads, and every staff member reads, at the end of the sidebar's navigation, that a
//! rename keeps the old link working.

mod page;
mod resource;

use halogen::events::RecordUpdated;
use halogen::{AssetModule, HookComponent, Icon, NavigationItem, Panel, Plugin, RenderHook};
use laravel::config::Section;
use laravel::event::{Event, listener};
use laravel::model::{create, update};
use laravel::str::Str;
use serde::Serialize;

pub use self::page::{CheckLink, CheckLinkInput, CheckLinkPage};
pub use self::resource::RedirectResource;
use crate::models::{Redirect, RedirectPolicy, RedirectStatus, User};

/// The plugin's settings, which the deploy sets.
#[derive(Clone, Section)]
pub struct RedirectsConfig {
    /// Where the website serves a post, before its slug.
    #[env("REDIRECTS_POST_PATH", default = "/posts/")]
    pub post_path: String,
}

/// Keeps the old links of renamed posts, with the `Redirect` resource, the Check a link page and a
/// link to Search Console, where editors find the links that readers no longer reach.
pub struct Redirects;

impl Plugin<User> for Redirects {
    const ID: &'static str = "redirects";
    const SCHEMA: u32 = halogen::schema::VERSION;
    type Config = RedirectsConfig;

    fn register(&self, panel: Panel<User>, config: &RedirectsConfig) -> Panel<User> {
        panel
            .resource(RedirectResource::new())
            .page::<CheckLinkPage>()
            .navigation_item(
                NavigationItem::new("Search Console")
                    .url("https://search.google.com/search-console")
                    .icon(Icon::SearchCheck)
                    .group("Administration")
                    .visible(RedirectPolicy::create),
            )
            .render_hook::<RedirectsNotice>(
                RenderHook::SidebarNavEnd,
                RedirectsNoticeProps {
                    post_path: config.post_path.clone(),
                },
            )
            .asset_module(AssetModule::new("/build/redirects.js").components([RedirectsNotice::COMPONENT]))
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
    let config = laravel::config();
    let path = &config.section::<RedirectsConfig>().post_path;
    let (from, to) = (format!("{path}{}", old.slug()), format!("{path}{}", new.slug()));
    if from != to {
        keep(event.key.as_i64(), &from, &to).await?;
    }
    Ok(())
}

/// Leads `from` to `to`: the links that led to `from` lead to `to` directly, so that a reader takes
/// one redirect, and `to`, a live link again, leads nowhere else.
pub async fn keep(post_id: Option<i64>, from: &str, to: &str) -> laravel::Result<()> {
    Redirect::query().filter(Redirect::from_path.eq(to)).delete().await?;
    update!(Redirect::query().filter(Redirect::to_path.eq(from)) { to_path: to }).await?;
    Redirect::update_or_create(
        Redirect::from_path.eq(from),
        create!(Redirect {
            post_id,
            to_path: to,
            status: RedirectStatus::MovedPermanently,
            ..
        }),
    )
    .await?;
    Ok(())
}
