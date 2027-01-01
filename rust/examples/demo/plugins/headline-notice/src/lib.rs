//! The Headline notice plugin of The Forge: under the heading of the post that they edit, a writer reads that a better
//! headline breaks no link, with the old links that the post kept. The editors get a link to the website's Search
//! Console property, which lists the links that readers fail to reach.
//!
//! It builds on the Redirects plugin, `halogen-redirects`, whose [`Redirect::of_key`] gives a post's old links. The
//! application adds both to its panel, and names the resource of its posts:
//!
//! ```ignore
//! Panel::new(ability!(AdminPolicy::view_panel))
//!     .resource::<PostResource>()
//!     .plugin_with(Redirects::default().owner::<Post>())
//!     .plugin::<HeadlineNotice<PostResource>>()
//! ```

use std::marker::PhantomData;

use halogen::i18n::Label;
use halogen::schema::PageComponent;
use halogen::{
    AnyPanel, AssetModule, CustomElements, HookComponent, HookPage, Icon, ModelResource, NavigationItem, Panel,
    PanelId, Plugin, RenderHook, Resource, ability,
};
use halogen_redirects::{HasLink, Redirect, RedirectPolicy, RedirectsUser};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::lang;
use serde::Serialize;
use serde_json::Value;

/// The plugin's settings, which the deploy sets.
#[derive(Clone, Section)]
pub struct HeadlineNoticeConfig {
    /// Where the website serves a post, before its slug.
    #[env("HEADLINE_NOTICE_POST_PATH", default = "/read/")]
    pub post_path: String,
    /// The website's Search Console property, whose crawl errors list the links that readers fail to reach.
    #[env("HEADLINE_NOTICE_SEARCH_CONSOLE_PROPERTY", default = "https://theforge.example/")]
    pub search_console_property: String,
}

/// The plugin's bundle, which the crate embeds, so that the application needs no copy of it in `public`. The panel
/// serves it at `/vendor/headline-notice/`.
const BUNDLE: Embedded = laravel::embed!("dist");

struct HeadlineNoticeServiceProvider;

impl ServiceProvider for HeadlineNoticeServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.translations(laravel::embed!("lang"));
    }
}

/// The plugin, over `R`, the application's resource of its posts.
pub struct HeadlineNotice<R> {
    search_console_group: Option<Label>,
    posts: PhantomData<fn() -> R>,
}

impl<R> Default for HeadlineNotice<R> {
    fn default() -> Self {
        Self {
            search_console_group: None,
            posts: PhantomData,
        }
    }
}

impl<R> HeadlineNotice<R> {
    /// Files the link to Search Console under the application's sidebar `group`.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.search_console_group = Some(group.into());
        self
    }
}

impl<U, P, R> Plugin<U, P> for HeadlineNotice<R>
where
    U: RedirectsUser,
    P: PanelId,
    R: Resource<U> + ModelResource<Model: HasLink>,
{
    const ID: &'static str = "headline-notice";
    // The schema version that the bundle in `dist` was built for, which its module lists too.
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    const MANIFEST_DIR: Option<&'static str> = Some(env!("CARGO_MANIFEST_DIR"));
    type Config = HeadlineNoticeConfig;

    fn providers(&self, providers: &mut Providers) {
        providers.add(HeadlineNoticeServiceProvider);
    }

    fn register(&self, panel: Panel<U, P>, config: &HeadlineNoticeConfig) -> Panel<U, P> {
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
        let search_console = match &self.search_console_group {
            Some(group) => search_console.group(group.clone()),
            None => search_console,
        };
        panel
            .navigation_item(search_console)
            .render_hook_with::<HeadlineBanner>(RenderHook::PageHeaderHeadingAfter, |hook| {
                hook.props_with(move |_writer, page| banner::<R::Model>(post_path.clone(), page))
                    .resource::<R>()
                    .pages([PageComponent::ResourcesEdit])
            })
            .asset_module(
                AssetModule::embedded(CustomElements, "headline-notice", BUNDLE, "headline-notice.js")
                    .components([HeadlineBanner::COMPONENT])
                    .stylesheets(["headline-notice.css"])
                    .schema(1),
            )
    }

    /// Refuses to start with a post path that the banner can't show in front of a slug.
    async fn boot(&self, _panel: &AnyPanel<U>, config: &HeadlineNoticeConfig) -> laravel::Result<()> {
        let path = &config.post_path;
        if !path.starts_with('/') || !path.ends_with('/') || path.contains(['?', '#']) {
            return Err(laravel::Error::msg(format!(
                "HEADLINE_NOTICE_POST_PATH `{path}` isn't a path that ends before a post's slug, such as `/read/`"
            )));
        }
        Ok(())
    }
}

/// What `HeadlineNotice` receives as `props`, which `resources/js/halogen/headline-notice.schema.json` describes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeadlineNoticeProps {
    /// Where the website serves a post, before its slug.
    pub post_path: String,
    /// The old links of the post whose edit page it heads, oldest first, which still lead to it.
    pub old_links: Vec<String>,
    /// That a renamed post keeps its old links, in the user's language, with `:path` for `post_path`.
    pub kept: String,
    /// That the post's old links lead to it, in the user's language, with `:links` for `old_links`.
    pub old_links_lead: String,
}

/// The banner under the heading of a post's edit page.
pub struct HeadlineBanner;

impl HookComponent for HeadlineBanner {
    const COMPONENT: &'static str = "HeadlineNotice";
    type Props = HeadlineNoticeProps;
}

// The page read the post under its policy before it asks for these.
async fn banner<M: HasLink>(post_path: String, page: HookPage) -> laravel::Result<HeadlineNoticeProps> {
    let key = page.record_key().map(|key| match key {
        Value::String(key) => key.clone(),
        key => key.to_string(),
    });
    let kept = match key {
        Some(key) => Redirect::of_key::<M>(&key).await?,
        None => Vec::new(),
    };
    Ok(HeadlineNoticeProps {
        post_path,
        old_links: kept.into_iter().map(|redirect| redirect.from_path).collect(),
        kept: lang::get!("Renamed posts keep their old :path links."),
        old_links_lead: lang::get!("This post's old links lead here: :links."),
    })
}
