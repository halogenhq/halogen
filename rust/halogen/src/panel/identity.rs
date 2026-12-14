//! The panel's identity and its place: its ID type, its path and domain, and its renderer.

use std::borrow::Cow;
use std::sync::Arc;

use laravel::auth::Authenticatable;
use serde::Serialize;

use super::{AnyPanel, LOGIN_PAGE, Panel, root};
use crate::auth::PanelLogin;
use crate::boot::short_name;
use crate::http::PanelUser;
use crate::http::handlers::auth as login;
use crate::panel_id::{PanelId, PanelKey};
use crate::plugin::Target;
use crate::renderer::{PanelRenderer, Renderer};

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Names the panel by the ID type `W`, as Filament's `id('write')`: the container holds it as
    /// `Panel<U, W>`, which its handlers inject, its routes are its own instantiations, and
    /// `url_in::<W>` links into it. Call it right after [`Panel::new`]: the panel fails to boot when
    /// it already registered pages, login pages, plugins or boot callbacks, which are bound to the
    /// ID they were added under.
    ///
    /// ```ignore
    /// pub struct Write;
    ///
    /// impl halogen::PanelId for Write {
    ///     const ID: &'static str = "write";
    /// }
    ///
    /// Panel::new(PortalPolicy::view_portal).id::<Write>().path("/write")
    /// ```
    pub fn id<W: PanelId>(self) -> Panel<U, W> {
        let Self {
            mut any,
            plugins,
            on_boot,
            ..
        } = self;
        let panel = Arc::make_mut(&mut any);
        let mut bound = std::mem::take(&mut panel.bound);
        if !plugins.is_empty() {
            bound.push("its plugins".to_owned());
        }
        if !on_boot.is_empty() {
            bound.push("its `on_boot` callbacks".to_owned());
        }
        if !bound.is_empty() {
            panel.checks.problem(format!(
                "`.id::<{}>()` comes right after `Panel::new`, but {} came before it, bound to the panel `{}`: \
                 call `.id` first",
                short_name::<W>(),
                bound.join(", "),
                panel.id.id,
            ));
        }
        panel.id = PanelKey::of::<W>();
        panel.root = root::<U, W>;
        if panel.auth.login.is_some() && !bound.iter().any(|what| what == LOGIN_PAGE) {
            panel.auth.login = Some(login::routes::<PanelLogin<U>, W>);
        }
        Panel {
            any,
            plugins: Vec::new(),
            registered_plugins: Vec::new(),
            on_boot: Vec::new(),
        }
    }

    /// The panel, its type erased, as the code that outlives the request keeps it.
    pub(crate) fn erased(&self) -> Arc<AnyPanel<U>> {
        Arc::clone(&self.any)
    }

    /// Records that the builder bound `what` to the panel's ID type, which [`id`](Self::id) can't
    /// carry over to another.
    pub(super) fn bind(&mut self, what: impl Into<String>) {
        self.bound.push(what.into());
    }

    /// The URL path the panel serves under, `/admin` unless set.
    pub fn path(mut self, path: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("path");
        self.path = path.into();
        self
    }

    /// Mounts the panel on the host `domain` alone, such as `write.example.com`, at its
    /// [`path`](Self::path), as laravel-rust's domain routing does: its routes answer requests for
    /// that host, and its URLs name it. A domain other than `APP_URL`'s and its subdomains is one of
    /// the application's trusted hosts. The application fails to boot when two panels share a domain
    /// and a path.
    pub fn domain(mut self, domain: impl Into<Cow<'static, str>>) -> Self {
        let domain = domain.into();
        if domain.is_empty() || domain.contains('/') {
            self.checks.problem(format!(
                "its domain `{domain}` isn't a host, such as `write.example.com`"
            ));
        }
        self.checks.sets("domain");
        self.domain = Some(domain);
        self
    }

    /// Draws the panel's pages with the renderer `R`, the type that a renderer crate exports (see
    /// [`Renderer`]). The panel serves `R`'s bundle at `/vendor/halogen-{id}/`, links its script and
    /// stylesheets from every page, and resolves the shared imports of its asset modules to the
    /// bundle's entries.
    ///
    /// The panel fails to boot without a renderer, when `R` was built for another
    /// [`schema::VERSION`](crate::schema::VERSION), and when its bundle lacks a file of the contract (`app.js`, `app.css`,
    /// `fonts.css` and Vite's `manifest.json`) or the entry of a shared module.
    pub fn renderer<R: Renderer>(mut self) -> Self {
        self.checks.sets("renderer");
        self.renderer = Some(PanelRenderer::of::<R>());
        self
    }

    /// Serves the panel without pages: no login, no renderer, no assets, no root view and no
    /// Inertia, only its [HTTP API](Self::api), its [MCP server](Self::mcp) or both, for a panel
    /// that scripts and AI clients call alone. Its resources keep their policies and scopes, and
    /// declare what they answer and take with
    /// [`ApiAccess::representation`](crate::api::ApiAccess::representation) and
    /// [`ApiAccess::input`](crate::api::ApiAccess::input).
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .without_ui()
    ///     .resource::<OrderResource>()
    ///     .access_tokens::<AccessToken>()
    ///     .api(Api::new())
    /// ```
    ///
    /// The panel fails to boot when it serves neither, and with a renderer, a page, a dashboard, a
    /// widget, a navigation item or group, or a login page or another of the pages that a browser
    /// opens.
    pub fn without_ui(mut self) -> Self {
        self.checks.sets("ui");
        self.has_ui = false;
        self.auth.login = None;
        self
    }
}

/// What keeps the panel's pages from drawing: no renderer, or one in a panel without UI, a host's
/// module for another renderer than the panel's, and what a panel without UI has that only a browser
/// opens.
pub(crate) fn problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    match &panel.renderer {
        Some(_) if !panel.has_ui => problems
            .push("it has no UI, so no renderer draws it: drop `.renderer::<R>()`, or drop `without_ui()`".to_owned()),
        None if !panel.has_ui => {}
        Some(renderer) => {
            problems.extend(renderer.problems());
            for module in panel.assets.modules.iter().filter(|module| module.plugin.is_none()) {
                if let Target::Renderer { id, name } = module.target
                    && id != renderer.id()
                {
                    problems.push(format!(
                        "the asset module `{}` is written for the renderer `{id}` ({name}), but the panel's \
                         renderer is `{}` ({}): build it for the panel's renderer, as \
                         `AssetModule::new::<{}>(url)`, or as custom elements",
                        module.name(),
                        renderer.id(),
                        renderer.name(),
                        renderer.name(),
                    ));
                }
            }
        }
        None => problems.push(
            "no renderer draws its pages: choose one with `.renderer::<R>()`, where `R` is the type that a \
             renderer crate exports"
                .to_owned(),
        ),
    }
    problems.extend(ui_problems(panel));
    problems
}

/// What a panel [without UI](crate::Panel::without_ui) has that only a browser opens, and whether it
/// serves anything at all.
fn ui_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    if panel.has_ui {
        return Vec::new();
    }
    let mut problems = Vec::new();
    if panel.ai.api.is_none() && panel.ai.mcp.is_none() {
        problems.push(
            "it has no UI and serves neither an API nor an MCP server: add `.api(Api::new())` or \
             `.mcp(Mcp::new())`, or drop `without_ui()`"
                .to_owned(),
        );
    }
    let pages: Vec<String> = panel
        .pages
        .iter()
        .filter(|page| page.as_cluster().is_none())
        .map(|page| format!("`{}`", page.slug()))
        .collect();
    if !pages.is_empty() {
        problems.push(format!(
            "it has no UI, where its pages {} would show: drop them, or drop `without_ui()`",
            pages.join(", ")
        ));
    }
    let browser_parts = [
        (!panel.widgets.is_empty(), "widgets"),
        (
            !panel.navigation.items.is_empty()
                || !panel.navigation.groups.is_empty()
                || panel.navigation.builder.is_some(),
            "a navigation",
        ),
        (!panel.navigation.user_menu_groups.is_empty(), "user menu items"),
        (panel.auth.login.is_some(), "a login page"),
        (panel.auth.password_reset.is_some(), "a password reset"),
        (panel.auth.registration.is_some(), "a sign-up page"),
        (panel.auth.social_login.is_some(), "a social login"),
        (panel.auth.verification.is_some(), "an email verification"),
        (panel.auth.email_change.is_some(), "an email change verification"),
        (panel.auth.impersonation.is_some(), "an impersonation"),
        (
            panel.auth.multi_factor_authentication.is_some(),
            "a multi-factor authentication",
        ),
        (panel.auth.guest_access, "guest access"),
        (panel.http.broadcasting, "broadcasting to the browser"),
    ];
    for (has, part) in browser_parts {
        if has {
            problems.push(format!(
                "it has no UI, but has {part}, which only a browser opens: drop it, or drop `without_ui()`"
            ));
        }
    }
    problems
}
