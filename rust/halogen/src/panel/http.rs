//! How the panel meets the application: its own routes, boot hook, broadcasting and plugins, its
//! middleware, content security policy, session lock and readiness route.

use std::sync::Arc;
use std::time::Duration;

use laravel::auth::Authenticatable;
use laravel::config::Config;
use laravel::http::{IntoMiddleware, MiddlewareGroup};
use laravel::routing::Router;
use laravel::time::{Span, SpanTotal, Unit};
use serde::Serialize;

use super::{AnyPanel, Panel};
use crate::csp::ContentSecurityPolicy;
use crate::http::middleware::BlockSession;
use crate::panel_id::PanelId;
use crate::plugin::Plugin;
use crate::resource::BoxFuture;

/// Registers the host's routes inside the panel's route group.
pub(crate) type BoxRoutes = Arc<dyn Fn(&mut Router) + Send + Sync>;

#[derive(Clone)]
pub(crate) struct Http {
    /// The host's routes under the panel's middleware.
    pub(crate) routes: Vec<BoxRoutes>,
    /// The host's routes of the panel's logged-in users.
    pub(crate) authenticated_routes: Vec<BoxRoutes>,
    pub(crate) middleware: MiddlewareGroup,
    pub(crate) auth_middleware: MiddlewareGroup,
    pub(crate) content_security_policy: Arc<ContentSecurityPolicy>,
    /// The lock that runs one request of a session at a time, or none.
    pub(crate) session_lock: Option<BlockSession>,
    /// Whether the panel answers `GET {path}/ready` with the outcome of `halogen:doctor`.
    pub(crate) has_readiness_route: bool,
    /// Whether the panel broadcasts its writes.
    pub(crate) broadcasting: bool,
}

impl Default for Http {
    fn default() -> Self {
        Self {
            routes: Vec::new(),
            authenticated_routes: Vec::new(),
            middleware: MiddlewareGroup::new(),
            auth_middleware: MiddlewareGroup::new(),
            content_security_policy: Arc::default(),
            session_lock: Some(BlockSession::default()),
            has_readiness_route: false,
            broadcasting: false,
        }
    }
}

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Mounts the routes that `register` adds under the panel's path and its middleware, the
    /// session, the locale, Inertia, the CSRF check and the Content Security Policy, for guests and
    /// users alike, as Filament's `Panel::routes`:
    ///
    /// ```ignore
    /// panel.routes(|route| {
    ///     route.get("/status", status);
    /// })
    /// ```
    ///
    /// A route answers ahead of the resources' `/{resource}`, so its fixed path wins over a slug.
    pub fn routes(mut self, register: impl Fn(&mut Router) + Send + Sync + 'static) -> Self {
        self.http.routes.push(Arc::new(register));
        self
    }

    /// Mounts the routes that `register` adds under the panel's path for its logged-in users alone:
    /// behind its middleware and its access rule, as its own pages are, with the host's
    /// [`auth_middleware`](Self::auth_middleware), as Filament's `Panel::authenticatedRoutes`. A
    /// guest is sent to the login page, and a user whom the panel denies gets a `403`.
    pub fn authenticated_routes(mut self, register: impl Fn(&mut Router) + Send + Sync + 'static) -> Self {
        self.http.authenticated_routes.push(Arc::new(register));
        self
    }

    /// Runs `boot` once the application boots, after the panel's boot check passed and its plugins
    /// booted, with the panel as its plugins made it, whose getters it reads, as Filament's
    /// `Panel::bootUsing`. An error stops the application's startup:
    ///
    /// ```ignore
    /// panel.on_boot(|panel| Box::pin(async move {
    ///     tracing::info!("The admin panel is up at {}", panel.path());
    ///     Ok(())
    /// }))
    /// ```
    pub fn on_boot<F>(mut self, boot: F) -> Self
    where
        F: for<'a> Fn(&'a AnyPanel<U>) -> BoxFuture<'a, ()> + Send + Sync + 'static,
    {
        self.on_boot.push(Arc::new(boot));
        self
    }

    /// Broadcasts the panel's writes to the other browsers that show what they changed (D28): each
    /// of a resource's lists refreshes as its records change, behind a "N updated · Refresh" pill
    /// unless its table refreshes at once ([`Table::auto_refresh`](crate::table::Table::auto_refresh)),
    /// and the user's notifications sent with
    /// [`Notification::broadcast`](crate::Notification::broadcast) reach each panel they have open.
    ///
    /// The panel's listeners broadcast a [`RecordsChanged`](crate::broadcast::RecordsChanged) after
    /// each write commits, to everyone but the tab that wrote it, through the application's default
    /// broadcast connection, which is Reverb's in production. Each list reloads its records under
    /// its user's own query scope and policy, so the broadcast carries IDs alone. The panel authorizes
    /// its private channels at `POST {path}/broadcasting/auth`, behind its own middleware, and adds the
    /// Reverb server's origin to its Content Security Policy's `connect-src`. Without a Reverb
    /// connection, as with `BROADCAST_CONNECTION=log`, a list polls its records instead.
    pub fn broadcasting(mut self) -> Self {
        self.http.broadcasting = true;
        self
    }

    /// Adds the plugin `P` with its defaults, as in `.plugin::<Redirects>()`: the same as
    /// [`plugin_with`](Self::plugin_with) given `P::default()`.
    pub fn plugin<P: Plugin<U, I> + Default>(self) -> Self {
        self.plugin_with(P::default())
    }

    /// Adds `plugin`, configured in code for this panel through its own builder, as in
    /// `.plugin_with(Redirects::default().navigation_group(&Desk::Administration))`, as Filament's
    /// `$panel->plugin(Plugin::make()->...)`. It registers its resources, pages, navigation items,
    /// render hooks, widgets and asset modules as the panel registers itself, with its section of
    /// the application's configuration, and its pages, handlers, hooks and jobs read this value with
    /// [`halogen::plugin`](crate::plugin()). What the plugin installs in the application, its
    /// migrations, listeners, commands and section, it installs once, whichever panels add it
    /// ([`Plugin::services`]).
    ///
    /// The panel fails to boot, naming the plugin, when another plugin has its ID, when it was built
    /// for another [`schema::VERSION`](crate::schema::VERSION), when its section isn't set, when a
    /// slug of its resources or pages is another's, when one of its asset modules doesn't list a
    /// component that it renders, when it sets a setting of one value that this panel or another
    /// plugin set, and with any problem of what it adds.
    pub fn plugin_with<P: Plugin<U, I>>(mut self, plugin: P) -> Self {
        self.plugins.push(Arc::new(crate::plugin::Registered(Arc::new(plugin))));
        self
    }
}

impl<U: Send + Sync + 'static, I: PanelId> Panel<U, I> {
    /// The panel with its plugins registered, in the order they were added, with their sections of
    /// `config`, or their default sections without one. A plugin may add another, which registers
    /// after it. Then what [`resources_with`](Panel::resources_with) adds goes to every resource,
    /// the plugins' among them.
    pub(crate) fn with_plugins(&self, config: Option<&Config>) -> Self {
        let mut panel = self.clone();
        loop {
            let plugins = std::mem::take(&mut panel.plugins);
            if plugins.is_empty() {
                let hooks = std::mem::take(&mut panel.resources_with);
                if !hooks.is_empty() {
                    let any = &mut *panel;
                    for problem in crate::resource::add_to_resources(&mut any.resources, &hooks) {
                        any.checks.problem(problem);
                    }
                }
                return panel;
            }
            for plugin in plugins {
                panel = plugin.register(panel, config);
                panel.registered_plugins.push(plugin);
            }
        }
    }
}

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Adds middleware to every route of the panel, its login page included. It runs after
    /// Halogen's own, inside the session, the locale, Inertia, the CSRF check and the Content Security
    /// Policy, so it can read the request's nonce with `laravel::view::csp_nonce()`.
    pub fn middleware(mut self, middleware: impl IntoMiddleware) -> Self {
        self.http.middleware.append(middleware);
        self
    }

    /// Adds sources to the panel's strict [`ContentSecurityPolicy`], which every response of the
    /// panel carries, such as the CDN that serves the users' avatars:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .content_security_policy(|csp| csp.add(Directive::ImgSrc, ["https://cdn.example.com"]))
    /// ```
    ///
    /// `configure` receives the policy as the calls before it left it, the host's and then its
    /// plugins', so a plugin that allows its CDN keeps the host's sources. The panel fails to boot
    /// when `configure` drops a source that an earlier call allowed, as a policy built anew would,
    /// and when a plugin changes where the reports go, or whether the policy only reports, after the
    /// host set it.
    pub fn content_security_policy(
        mut self,
        configure: impl FnOnce(ContentSecurityPolicy) -> ContentSecurityPolicy,
    ) -> Self {
        let earlier = Arc::clone(&self.http.content_security_policy);
        let policy = configure((*earlier).clone());
        if !policy.keeps_sources_of(&earlier) {
            self.checks.problem(
                "its `content_security_policy` drops a source that an earlier call allowed: add to the policy that \
                 the closure receives, rather than building another"
                    .to_owned(),
            );
        }
        for setting in policy.changed_settings(&earlier) {
            self.checks.sets(setting);
        }
        self.http.content_security_policy = Arc::new(policy);
        self
    }

    /// Adds middleware to the routes of logged-in users, which runs after the panel lets the user
    /// in.
    pub fn auth_middleware(mut self, middleware: impl IntoMiddleware) -> Self {
        self.http.auth_middleware.append(middleware);
        self
    }

    /// Answers `GET {path}/ready` with the checks of `halogen:doctor`: `204 No Content` when they
    /// find no problem, and `503 Service Unavailable` when they find one, which only the command
    /// tells. A deploy's readiness probe reads it. Each request inspects every resource's table and
    /// counts its rows, so a probe asks seldom, and the route allows 6 requests a minute.
    pub fn readiness_route(mut self) -> Self {
        self.http.has_readiness_route = true;
        self
    }

    /// Holds the lock that runs one request of a session at a time for at most `lock`, rather than
    /// 10 seconds, as in `.session_lock(30.seconds())`: a request that runs longer lets the next
    /// request of its session in.
    ///
    /// The panel's requests hold the lock as Laravel's `Route::block()` does, from before the session is
    /// read until after it is written back, so that of two requests of one session, such as a save and
    /// the poll of a list, the second reads what the first wrote rather than writing back what it read
    /// before. The lock lives in the default cache store, which every process of the application must
    /// share: the `memory` store's locks hold within one process, and the `discard` store's never do.
    /// The `cookie` session driver keeps the session in the browser, so its requests take no lock.
    ///
    /// # Panics
    ///
    /// When `lock` is shorter than a second, or counts months or years, whose length varies, so that
    /// the panel fails to build.
    #[track_caller]
    pub fn session_lock(mut self, lock: Span) -> Self {
        let seconds = seconds(lock, "session lock");
        assert!(seconds >= 1.0, "the session lock `{lock}` is shorter than a second");
        self.checks.sets("session_lock");
        self.http.session_lock.get_or_insert_default().lock = Duration::from_secs_f64(seconds);
        self
    }

    /// Lets a request wait at most `wait` for the lock that another request of its session holds,
    /// rather than 10 seconds, as in `.session_lock_wait(5.seconds())`. A request that doesn't get it
    /// in time answers `423 Locked` with `Retry-After: 1`, after which the renderer sends a visit once
    /// more. A wait of zero answers at once.
    ///
    /// # Panics
    ///
    /// When `wait` is negative, or counts months or years, whose length varies, so that the panel
    /// fails to build.
    #[track_caller]
    pub fn session_lock_wait(mut self, wait: Span) -> Self {
        let seconds = seconds(wait, "session lock's wait");
        assert!(seconds >= 0.0, "the session lock's wait `{wait}` is negative");
        self.checks.sets("session_lock_wait");
        self.http.session_lock.get_or_insert_default().wait = Duration::from_secs_f64(seconds);
        self
    }

    /// Lets the requests of one session overlap, as they do outside the panel: each writes back the
    /// whole session it read, so of two that overlap, the one that ends last undoes what the other
    /// wrote, such as a save's toast or a logout.
    pub fn without_session_lock(mut self) -> Self {
        self.checks.sets("without_session_lock");
        self.http.session_lock = None;
        self
    }
}

/// The channels of the host's events that the resources' lists follow and that the panel can't
/// listen on.
pub(crate) fn problems<U>(panel: &AnyPanel<U>) -> Vec<String> {
    let has_tenants = panel.tenancy.is_enabled();
    panel
        .checks
        .live_channels
        .iter()
        .filter_map(|(owner, channel)| {
            let problem = crate::broadcast::live_channel_problem(channel, has_tenants)?;
            Some(format!("{owner}'s list follows the channel `{channel}`, {problem}"))
        })
        .collect()
}

/// The seconds of `span`, whose days are 24 hours long.
#[track_caller]
fn seconds(span: Span, what: &str) -> f64 {
    span.total(SpanTotal::from(Unit::Second).days_are_24_hours())
        .unwrap_or_else(|error| panic!("the {what} `{span}` has no fixed length: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::tests::User;

    #[test]
    fn a_followed_channel_is_one_that_the_panel_can_listen_on() {
        let mut panel = Panel::new(crate::any_user::<User>);
        panel.checks.live_channels = vec![
            ("CommentResource".to_owned(), "comments.{tenant}"),
            ("OrderResource".to_owned(), "storefront.orders"),
        ];
        assert_eq!(
            problems(&panel),
            [
                "CommentResource's list follows the channel `comments.{tenant}`, whose `{tenant}` a panel without \
              tenants has none of: drop it"
            ]
        );
    }
}
