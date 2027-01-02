use std::sync::Arc;
use std::time::Duration;

use laravel::config::Config;
use laravel::http::{IntoMiddleware, MiddlewareGroup};
use laravel::routing::Router;
use laravel::time::ExactDuration;

use super::{AnyPanel, Panel};
use crate::PanelUser;
use crate::console::doctor::readiness::Readiness;
use crate::csp::{ContentSecurityPolicy, Directive};
use crate::http::middleware::BlockSession;
use crate::panel_id::PanelId;
use crate::plugin::Plugin;
use crate::resource::BoxFuture;

pub(crate) type BoxRoutes = Arc<dyn Fn(&mut Router) + Send + Sync>;

#[derive(Clone)]
pub(crate) struct Http {
    pub(crate) routes: Vec<BoxRoutes>,
    pub(crate) authenticated_routes: Vec<BoxRoutes>,
    pub(crate) middleware: MiddlewareGroup,
    // None until a host or a plugin adds one, so that the account gates take the user in themselves.
    pub(crate) auth_middleware: Option<MiddlewareGroup>,
    pub(crate) content_security_policy: Arc<ContentSecurityPolicy>,
    pub(crate) session_lock: Option<BlockSession>,
    pub(crate) readiness: Option<Arc<Readiness>>,
    pub(crate) broadcasting: bool,
    pub(crate) ssr: bool,
}

impl Default for Http {
    fn default() -> Self {
        Self {
            routes: Vec::new(),
            authenticated_routes: Vec::new(),
            middleware: MiddlewareGroup::new(),
            auth_middleware: None,
            content_security_policy: Arc::default(),
            session_lock: Some(BlockSession::default()),
            readiness: None,
            broadcasting: false,
            ssr: false,
        }
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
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
    /// `.plugin_with(Redirects::default().navigation_group(Desk::Administration))`, as Filament's
    /// `$panel->plugin(Plugin::make()->...)`. It registers its resources, pages, navigation items,
    /// render hooks, widgets and asset modules as the panel registers itself, with its section of
    /// the application's configuration, and its pages, handlers, hooks and jobs read this value with
    /// [`halogen::plugin`](crate::plugin()). The plugin's service providers, with its migrations,
    /// listeners, commands and section, register once, whichever panels add it
    /// ([`Plugin::providers`]).
    ///
    /// The panel fails to boot, naming the plugin, when another plugin has its ID, when it was built
    /// for another [`schema::VERSION`](crate::schema::VERSION), when its section isn't set or its
    /// service provider isn't registered, when a slug of its resources or pages is another's, when one of its asset modules doesn't list a
    /// component that it renders, when it sets a setting of one value that this panel or another
    /// plugin set, and with any problem of what it adds.
    pub fn plugin_with<P: Plugin<U, I>>(mut self, plugin: P) -> Self {
        self.plugins.push(Arc::new(crate::plugin::Registered(Arc::new(plugin))));
        self
    }
}

impl<U: Send + Sync + 'static, I: PanelId> Panel<U, I> {
    pub(crate) fn with_plugins(&self, config: Option<&Config>) -> Self {
        let mut panel = self.clone();
        loop {
            let plugins = std::mem::take(&mut panel.plugins);
            if plugins.is_empty() {
                let hooks = std::mem::take(&mut panel.resources_with);
                let offered = std::mem::take(&mut panel.checks.plugin_resources);
                if !hooks.is_empty() || !offered.is_empty() {
                    let any = &mut *panel;
                    for problem in crate::resource::add_to_resources(&mut any.resources, &hooks, &offered) {
                        any.checks.problem(problem);
                    }
                }
                if let Some(driver) = &panel.localization.translation_driver {
                    for resource in &panel.resources {
                        resource.identity().translate_with(driver);
                    }
                }
                for resource in &panel.resources {
                    if let Some(parents) = panel.parent_of(&**resource) {
                        resource.identity().reach_through(parents);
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

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Adds middleware to every route of the panel, its login page included. It runs after
    /// Halogen's own, inside the session, the locale, Inertia, the CSRF check and the Content Security
    /// Policy, so it can read the request's nonce with `laravel::view::csp_nonce()`. One that writes
    /// the session asks [`is_session_read_only`](crate::is_session_read_only) first.
    pub fn middleware(mut self, middleware: impl IntoMiddleware) -> Self {
        self.http.middleware.append(middleware);
        self
    }

    /// Allows `sources`, such as `https://cdn.example.com` or `https:`, in `directive` of the panel's
    /// strict [Content Security Policy](crate::csp), which every response of the panel carries,
    /// besides the panel's own, such as the CDN that serves the users' avatars:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .content_security_policy(Directive::ImgSrc, ["https://cdn.example.com"])
    /// ```
    ///
    /// Each call adds to the sources of the calls before it, the host's and then its plugins', so a
    /// plugin that allows its CDN keeps the host's sources.
    ///
    /// # Panics
    ///
    /// When a source is empty, or holds whitespace, `;` or `,`, which would end the directive or the
    /// policy, and when it adds `'unsafe-eval'`, `'unsafe-inline'`, `'unsafe-hashes'` or `*` to
    /// `script-src`, which the panel's strict script policy never allows, or `'unsafe-inline'` to
    /// `style-src`, whose elements need the nonce.
    #[track_caller]
    pub fn content_security_policy(
        mut self,
        directive: Directive,
        sources: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        let policy = ContentSecurityPolicy::clone(&self.http.content_security_policy).add(directive, sources);
        self.http.content_security_policy = Arc::new(policy);
        self
    }

    /// Allows the addresses that serve the files of the disk named `disk`, as `config/filesystems`
    /// configures it, to the panel's images, audio and video: its public URL's and, for a private
    /// bucket, the one that signs its temporary URLs. A read-through disk allows those of both its
    /// disks. A local disk needs no call, since the application serves its files.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).content_security_policy_disk("media")
    /// ```
    ///
    /// Each call adds a disk. The panel fails to boot when the configuration has no disk of that name.
    pub fn content_security_policy_disk(mut self, disk: impl Into<String>) -> Self {
        let policy = ContentSecurityPolicy::clone(&self.http.content_security_policy).add_disk(disk);
        self.http.content_security_policy = Arc::new(policy);
        self
    }

    /// Asks browsers to report each violation of the panel's Content Security Policy to `url`, such as
    /// a reporting service's endpoint, with the policy's `report-to`, which the `Reporting-Endpoints`
    /// header names, and the older `report-uri`, which the browsers without the Reporting API read.
    /// The panel fails to boot when a plugin sets where the reports go after the host or another
    /// plugin did.
    ///
    /// # Panics
    ///
    /// When `url` is empty, or holds whitespace, `;` or `,`.
    #[track_caller]
    pub fn content_security_policy_report_to(mut self, url: impl Into<String>) -> Self {
        self.checks.sets("content_security_policy_report_to");
        let policy = ContentSecurityPolicy::clone(&self.http.content_security_policy).report_to(url);
        self.http.content_security_policy = Arc::new(policy);
        self
    }

    /// Asks browsers to report each violation to the panel's own `POST {panel}/csp-reports`, which
    /// logs it at the `warn` level, with the page's path, the directive, the refused source's origin
    /// and where in which script it happened, and never the page's query or a sample of the refused
    /// code. Each network sends at most 60 reports a minute, of at most 64 KB. It sets where the
    /// reports go, as [`content_security_policy_report_to`](Self::content_security_policy_report_to)
    /// does.
    pub fn content_security_policy_report_to_panel(mut self) -> Self {
        self.checks.sets("content_security_policy_report_to");
        let policy = ContentSecurityPolicy::clone(&self.http.content_security_policy).report_to_panel();
        self.http.content_security_policy = Arc::new(policy);
        self
    }

    /// Sends the policy as `Content-Security-Policy-Report-Only`: browsers report what it would refuse,
    /// and refuse nothing. Roll a stricter policy out with it and a report destination, then enforce
    /// it once the reports are quiet. Only the host sets it: the panel fails to boot when a plugin
    /// does.
    pub fn content_security_policy_report_only(mut self) -> Self {
        self.checks.host_only("content_security_policy_report_only");
        let policy = ContentSecurityPolicy::clone(&self.http.content_security_policy).report_only();
        self.http.content_security_policy = Arc::new(policy);
        self
    }

    /// Adds middleware to the routes of logged-in users, which runs after the panel lets the user
    /// in. One that writes the session asks
    /// [`is_session_read_only`](crate::is_session_read_only) first.
    pub fn auth_middleware(mut self, middleware: impl IntoMiddleware) -> Self {
        self.http
            .auth_middleware
            .get_or_insert_with(MiddlewareGroup::new)
            .append(middleware);
        self
    }

    /// Answers `GET {path}/ready` with a 204 once the database has the tables and the columns that
    /// the panel reads and its files disk takes a file, and with a 503 before. A deploy's readiness
    /// probe asks it without a session, as often as it likes: the server checks at most every ten
    /// seconds, and answers with the last result between. `halogen:doctor` tells what is wrong.
    pub fn readiness_route(mut self) -> Self {
        self.http.readiness = Some(Arc::default());
        self
    }

    /// Renders the panel's pages on the server, through [Inertia's server-side
    /// rendering](https://inertiajs.com/server-side-rendering), so that the first document holds the
    /// page's rows and fields rather than the panel's painted shell. It takes a Node process beside the
    /// application: set `INERTIA_SSR=true`, run `halogen:ssr` on each deploy and keep
    /// `node bootstrap/ssr/app.js` running.
    ///
    /// The dashboard, the schema pages, the resources' pages and the activity log render there. The
    /// guest pages, the error page and the host's own pages don't, nor does a component of the host's or
    /// a plugin's, whose place the browser fills. A page that the server can't render falls back to the
    /// shell, which the browser draws the page over.
    ///
    /// The renderer keeps the module that Node runs behind the Cargo feature `ssr` of its crate, and the
    /// panel fails to boot without it ([`Renderer::SSR`](crate::Renderer::SSR)).
    pub fn ssr(mut self) -> Self {
        self.http.ssr = true;
        self
    }

    /// Holds the lock that runs one write of a session at a time for at most `lock`, rather than 10
    /// seconds, as in `.session_lock(30.seconds())`: a write that runs longer lets the next one of its
    /// session in.
    ///
    /// The panel's writes and the visits that the user makes, to a page or on it, as a filter's is, hold
    /// the lock as Laravel's `Route::block()` does, from before the session is read until after it is
    /// written back, so that of two that overlap, the second reads what the first wrote rather than
    /// writing back what it read before. A request that only reads the session, such as a poll or a
    /// deferred prop's, takes no lock and writes nothing back, so it neither waits nor extends the
    /// session's lifetime ([`is_session_read_only`](crate::is_session_read_only)).
    ///
    /// The lock lives in the default cache store, which every process of the application must share:
    /// the `memory` store's locks hold within one process, and the `discard` store's never do. The
    /// `cookie` session driver keeps the session in the browser, so its requests take no lock.
    ///
    /// # Panics
    ///
    /// When `lock` is shorter than a second, so that the panel fails to build.
    #[track_caller]
    pub fn session_lock(mut self, lock: impl Into<ExactDuration>) -> Self {
        let lock = *lock.into();
        assert!(
            lock >= Duration::from_secs(1),
            "the session lock of {lock:?} is shorter than a second"
        );
        self.checks.sets("session_lock");
        self.http.session_lock.get_or_insert_default().lock = lock;
        self
    }

    /// Lets a write wait at most `wait` for the lock that another write of its session holds, rather
    /// than 10 seconds, as in `.session_lock_wait(5.seconds())`. A write that doesn't get it in time
    /// answers `423 Locked` with `Retry-After: 1`, and the page says so in a toast. A wait of zero, or a
    /// negative one, answers at once.
    pub fn session_lock_wait(mut self, wait: impl Into<ExactDuration>) -> Self {
        self.checks.sets("session_lock_wait");
        self.http.session_lock.get_or_insert_default().wait = *wait.into();
        self
    }

    /// Lets the writes of one session overlap, as they do outside the panel: each writes back the whole
    /// session it read, so of two that overlap, the one that ends last undoes what the other wrote, such
    /// as a save's toast or a logout. Only the host sets it: the panel fails to boot when a plugin
    /// does.
    pub fn without_session_lock(mut self) -> Self {
        self.checks.host_only("without_session_lock");
        self.http.session_lock = None;
        self
    }
}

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

    #[test]
    fn each_content_security_policy_call_adds_to_the_sources_before_it() {
        let panel = Panel::new(crate::any_user::<User>)
            .content_security_policy(Directive::ImgSrc, ["https://cdn.example.com"])
            .content_security_policy(Directive::ImgSrc, ["https://avatars.example.com"])
            .content_security_policy_report_to_panel();
        let header = panel.http.content_security_policy.header("abc", None);
        assert!(
            header.contains("; img-src 'self' data: blob: https://cdn.example.com https://avatars.example.com;"),
            "{header}"
        );
        assert!(panel.http.content_security_policy.reports_to_panel());
    }

    #[test]
    #[should_panic(expected = "can't allow `'unsafe-eval'`")]
    fn the_panel_never_evaluates_a_script_from_a_string() {
        let _ = Panel::new(crate::any_user::<User>).content_security_policy(Directive::ScriptSrc, ["'unsafe-eval'"]);
    }
}
