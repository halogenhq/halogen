//! What the panel loads beside its renderer's bundle: the host's modules and stylesheets, and the
//! components that render in its hooks.

use std::borrow::Cow;

use laravel::auth::Authenticatable;
use laravel::config::Config;
use serde::Serialize;

use super::{AnyPanel, Panel};
use crate::http::PanelUser;
use crate::panel_id::PanelId;
use crate::plugin::{AssetModule, Stylesheet};
use crate::render_hook::{HookComponent, HookRegistration, RegisteredHook};
use crate::schema::{self, RenderHook};

pub(crate) struct Assets<U> {
    pub(crate) modules: Vec<AssetModule>,
    pub(crate) render_hooks: Vec<RegisteredHook<U>>,
    /// The stylesheets that the page links after Halogen's own.
    pub(crate) stylesheets: Vec<Stylesheet>,
}

impl<U> Default for Assets<U> {
    fn default() -> Self {
        Self {
            modules: Vec::new(),
            render_hooks: Vec::new(),
            stylesheets: Vec::new(),
        }
    }
}

impl<U> Clone for Assets<U> {
    fn clone(&self) -> Self {
        Self {
            modules: self.modules.clone(),
            render_hooks: self.render_hooks.clone(),
            stylesheets: self.stylesheets.clone(),
        }
    }
}

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Loads the host's ES module, such as `AssetModule::new::<R>("/build/halogen-extensions/extensions.js")` for the
    /// renderer `R`, before the first page of the panel's layout. The module registers the components of the
    /// host's [`custom`](crate::custom) fields, columns, entries and pages:
    ///
    /// ```js
    /// import { registerHalogenPage } from '@halogenhq/core/registry';
    ///
    /// registerHalogenPage('Reports', () => import('./reports'));
    /// ```
    ///
    /// The page's import map resolves Halogen's specifiers, `@halogenhq/core`,
    /// `@halogenhq/core/registry` and `@inertiajs/core`, and those of the panel's
    /// [`renderer`](Self::renderer) to the entries of its bundle, so the host builds the module with
    /// those left external, and its components share the panel's framework, Inertia router and
    /// registry.
    ///
    /// The module's file is in the application's `public` directory, with the Vite manifest of its
    /// build beside it, whose hash the page loads it with, as `?id=`, and which a deploy that changes
    /// it or a chunk reloads the open pages for. A
    /// [`Plugin`] embeds its bundle with [`AssetModule::embedded`] instead, and lists what its module
    /// registers, which its boot checks:
    /// `AssetModule::embedded::<CustomElements>("redirects", laravel::embed!("dist"), "redirects.js").components(["RedirectsNotice"])`.
    ///
    /// The panel fails to boot when the module's file isn't in the public directory or the bundle, or
    /// the manifest beside it has no entry of it, when the host's module is written for another
    /// renderer than the panel's, and when two modules
    /// that it loads list one name. A plugin's module for another renderer is left out, and so is its
    /// custom-element module when it has a module of the panel's renderer.
    ///
    /// [`Plugin`]: crate::Plugin
    pub fn asset_module(mut self, mut module: AssetModule) -> Self {
        self.checks.asset_module(&mut module);
        for problem in module.problems() {
            self.checks.problem(problem);
        }
        self.assets.modules.push(module);
        self
    }

    /// Links the stylesheet at `url` from every page, after Halogen's own stylesheet, so that its
    /// rules win over the panel's at equal specificity, as Filament's `Panel::assets` does with a
    /// `Css` asset: a path of the public directory, such as `/build/print.css`, which the page loads
    /// at its content hash, or a URL on another origin, such as a web font's, which the panel's
    /// [`content_security_policy`](Self::content_security_policy) must allow in `style-src`. A
    /// plugin's stylesheets come with its asset module ([`AssetModule::stylesheets`]).
    ///
    /// The panel fails to boot when the URL is neither, when the policy doesn't allow its origin,
    /// and when the public directory doesn't have the file.
    pub fn stylesheet(mut self, url: impl Into<Cow<'static, str>>) -> Self {
        self.assets.stylesheets.push(Stylesheet::new(url.into()));
        self
    }

    /// Renders the component `C` with `props` in `hook`, after the components that the hook already
    /// renders. Every page of the layout renders it, for every user that the hook shows to: the hooks
    /// of the document and of the guest pages' forms show to guests too, so their props are public.
    ///
    /// The panel fails to boot when `C`'s `COMPONENT` is empty or `props` doesn't serialize to JSON,
    /// and, for a plugin's hook, when none of the plugin's asset modules lists the component.
    pub fn render_hook<C: HookComponent>(self, hook: RenderHook, props: C::Props) -> Self {
        self.render_hook_with::<C>(hook, |registration| registration.props(props))
    }

    /// Renders the component `C` in `hook` as `configure` sets it up: its props, set once with
    /// [`props`](HookRegistration::props) or computed for the user on each visit with
    /// [`props_with`](HookRegistration::props_with), who sees it, with
    /// [`visible_for`](HookRegistration::visible_for), and the resources and pages it renders on, with
    /// [`resource`](HookRegistration::resource) and [`pages`](HookRegistration::pages):
    ///
    /// ```ignore
    /// panel.render_hook_with::<RedirectsBanner>(RenderHook::PageHeaderHeadingAfter, |hook| {
    ///     hook.props(RedirectsBannerProps { post_path: "/posts/".into() })
    ///         .resource::<PostResource>()
    ///         .pages([PageComponent::ResourcesEdit])
    /// })
    /// ```
    ///
    /// The panel fails to boot as for [`render_hook`](Self::render_hook), and when the component has
    /// no props.
    pub fn render_hook_with<C: HookComponent>(
        mut self,
        hook: RenderHook,
        configure: impl FnOnce(HookRegistration<U, C>) -> HookRegistration<U, C>,
    ) -> Self {
        let (owner, mut registered, problems) = crate::render_hook::configured(hook, configure);
        for problem in problems {
            self.checks.problem(problem);
        }
        let props = registered.props_with.is_none().then_some(&registered.item.props);
        self.checks.component(owner, C::COMPONENT, props);
        if registered.props_with.is_some() {
            registered.item.props_key = Some(self.assets.render_hooks.len().to_string());
        }
        self.assets.render_hooks.push(registered);
        self
    }
}

/// The problems of the asset modules and the stylesheets: a module's manifest, a stylesheet that the
/// Content Security Policy doesn't allow, and with the application's final `config`, a file that the
/// public directory doesn't have.
pub(crate) fn problems<U: PanelUser>(panel: &AnyPanel<U>, config: Option<&Config>) -> Vec<String> {
    let mut problems = manifest_problems(panel);
    let stylesheets = panel.stylesheets();
    problems.extend(
        stylesheets
            .iter()
            .filter_map(|stylesheet| stylesheet.problem(&panel.http.content_security_policy)),
    );
    if let Some(config) = config {
        problems.extend(
            stylesheets
                .iter()
                .filter_map(|stylesheet| stylesheet.file_problem(&config.app)),
        );
        problems.extend(
            panel
                .loaded_modules()
                .filter_map(|module| module.file_problem(&config.app)),
        );
    }
    problems
}

/// The problems of the asset modules' manifests: a host's module that lists another schema
/// version, each component that the host renders and that no module that the panel loads lists,
/// and each name that two of the modules it loads list, which the page would register twice.
/// Without a renderer, which is a problem of its own, every module counts.
fn manifest_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    for module in panel.assets.modules.iter().filter(|module| module.plugin.is_none()) {
        if let Some(built) = module.schema.filter(|built| *built != schema::VERSION) {
            problems.push(format!(
                "the asset module `{}` lists schema version {built}, but this Halogen's is version {}: rebuild \
                 it with the `@halogenhq/core` of this Halogen",
                module.name(),
                schema::VERSION,
            ));
        }
    }
    let loaded: Vec<&AssetModule> = match panel.renderer {
        Some(_) => panel.loaded_modules().collect(),
        None => panel.assets.modules.iter().collect(),
    };
    if panel.renderer.is_some() {
        problems.extend(listed_twice(&loaded));
    }
    for (owner, component, is_page) in &panel.checks.renders {
        let listed = loaded.iter().any(|module| match is_page {
            true => module.pages.contains(&component.as_str()),
            false => module.components.contains(&component.as_str()),
        });
        if listed {
            continue;
        }
        let method = if *is_page { "pages" } else { "components" };
        problems.push(format!(
            "{owner} renders the component `{component}`, which none of the panel's asset modules lists: \
             register it in one, and list it, as in `AssetModule::new::<R>(url).{method}([\"{component}\"])`"
        ));
    }
    problems
}

/// The names that two of the `loaded` modules list, as components or pages, which share one
/// registry in the browser, so that the second registration would throw.
fn listed_twice(loaded: &[&AssetModule]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut listed: Vec<(&str, &AssetModule)> = Vec::new();
    for module in loaded {
        for name in module.components.iter().chain(&module.pages) {
            match listed.iter().find(|(other, _)| other == name) {
                Some((_, first)) if !std::ptr::eq(*first, *module) => problems.push(format!(
                    "{} and {} both list `{name}`, which the page loads and would register twice: list it in one \
                     of them",
                    module_owner(first),
                    module_owner(module),
                )),
                Some(_) => {}
                None => listed.push((name, module)),
            }
        }
    }
    problems
}

/// The asset module `module`, with the plugin that added it, if any.
fn module_owner(module: &AssetModule) -> String {
    match module.plugin {
        Some(plugin) => format!("the `{plugin}` plugin's asset module `{}`", module.name()),
        None => format!("the asset module `{}`", module.name()),
    }
}
