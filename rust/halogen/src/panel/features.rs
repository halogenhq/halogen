//! The panel's features that each panel turns on or tunes: database notifications, the activity log,
//! global search, saved views, collaboration drafts, access tokens, AI access, the HTTP API, a panel
//! without pages and toasts' position.

use std::sync::Arc;
use std::time::Duration;

use laravel::auth::{Ability, Authenticatable};
use laravel::time::Span;
use serde::Serialize;

use super::Panel;
use crate::activity_log::{ActivityLog, ActivityLogStore};
use crate::ai::oauth::OauthStore;
use crate::ai::oauth::enterprise::EnterpriseIdentityStore;
use crate::ai::{AccessTokenStore, AccessTokens, Mcp, Oauth};
use crate::api::Api;
use crate::collaboration::CollaborationDraftStore;
use crate::collaboration::drafts::Drafts;
use crate::database_notifications::{DatabaseNotificationStore, store};
use crate::global_search::GlobalSearchProvider;
use crate::panel_id::PanelId;
use crate::resource::BoxAbility;
use crate::saved_views::SavedViewStore;
use crate::saved_views::store as saved_view_store;
use crate::schema::{DatabaseNotificationsPosition, KeyBinding, NotificationsPosition};

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Keeps each user's notifications in the table of the model `S`, which
    /// `#[halogen::database_notification]` declares and `halogen:install --notifications` writes,
    /// and shows them in a drawer that a bell in the header opens, with the unread count:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).database_notifications::<DatabaseNotification>()
    /// ```
    ///
    /// `Notification::new("Export ready").send_to_database(&user)` then stores a notification, and
    /// the user marks it as read or unread, removes it, or marks all as read and clears them from the
    /// drawer. The bell reloads the count every 30 seconds unless
    /// [`database_notifications_polling_interval`](Self::database_notifications_polling_interval)
    /// sets another interval.
    pub fn database_notifications<S: DatabaseNotificationStore<U>>(mut self) -> Self {
        self.checks.sets("database_notifications");
        self.database_notifications = Some(store::of::<S, U>());
        self
    }

    /// How often the bell reloads the unread count of the users'
    /// [`database_notifications`](Self::database_notifications). It defaults to 30 seconds. The panel
    /// fails to boot when `interval` is shorter than a millisecond.
    pub fn database_notifications_polling_interval(mut self, interval: Duration) -> Self {
        self.checks.sets("database_notifications_polling_interval");
        if interval.as_millis() == 0 {
            self.checks
                .problem("the database notifications can't poll more often than every millisecond".to_owned());
        }
        self.database_notifications_polling_interval = Some(interval);
        self
    }

    /// Reloads the unread count of the users' [`database_notifications`](Self::database_notifications)
    /// only with each page, never on a timer.
    pub fn without_database_notifications_polling(mut self) -> Self {
        self.checks.sets("database_notifications_polling_interval");
        self.database_notifications_polling_interval = None;
        self
    }

    /// Where the bell of the users' [`database_notifications`](Self::database_notifications) sits:
    /// in the header above the page, its place unless set, or in the sidebar, above the user menu.
    pub fn database_notifications_position(mut self, position: DatabaseNotificationsPosition) -> Self {
        self.checks.sets("database_notifications_position");
        self.database_notifications_position = position;
        self
    }

    /// Keeps the panel's activity log in the table of the model `S`, which
    /// `#[halogen::activity_log]` declares and `halogen:install --activity-log` writes: who created,
    /// updated or deleted which record, or ran which action on it, with the fields that changed, and
    /// who logged in or out, reset their password, was denied a page, or exported or imported records.
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .activity_log::<ActivityEntry>()
    ///     .activity_log_page(AdminPolicy::view_activity)
    /// ```
    ///
    /// Each entry of a write is written in the write's transaction, and commits or rolls back with
    /// it. A record's View page shows its timeline to the users whom its policy's `view_activity`, or
    /// else its `view`, allows. A resource that `without_activity_log` leaves out records nothing.
    pub fn activity_log<S: ActivityLogStore<U>>(mut self) -> Self {
        self.checks.sets("activity_log");
        let (page, retention) = self
            .activity_log
            .take()
            .map_or((None, None), |log| (log.page, log.retention));
        self.activity_log = Some(ActivityLog {
            store: crate::activity_log::store::of::<S, U>(),
            page,
            retention,
        });
        self
    }

    /// Lists the [`activity_log`](Self::activity_log)'s entries on the panel's Activity page, at
    /// `{panel}/activity`, for the users whom `ability`, a policy method without a record such as
    /// `AdminPolicy::view_activity`, allows. The page leaves out the entries of the records that the
    /// user may not `view`. Its item follows the navigation's other items, in the group without a
    /// label, unless [`NavigationItem::activity`](crate::NavigationItem::activity) places it, and
    /// [`ActivityUrl`](crate::activity_log::ActivityUrl) links to it with its filters set. The panel
    /// fails to boot when it keeps no activity log.
    pub fn activity_log_page<F, M>(mut self, ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        self.checks.sets("activity_log_page");
        match &mut self.activity_log {
            Some(log) => log.page = Some(BoxAbility::new(ability)),
            None => self.checks.problem(
                "the Activity page lists the panel's activity log: call `activity_log::<S>()` first".to_owned(),
            ),
        }
        self
    }

    /// Keeps the [`activity_log`](Self::activity_log)'s entries for `retention`, as in
    /// `.activity_log_retention(1.year())`, rather than forever: `halogen:prune`, which the
    /// application schedules, deletes the panel's older entries. A span of months or years counts
    /// back from the moment of the prune on the calendar.
    ///
    /// # Panics
    ///
    /// When `retention` isn't positive, so that the panel fails to build.
    #[track_caller]
    pub fn activity_log_retention(mut self, retention: Span) -> Self {
        self.checks.sets("activity_log_retention");
        assert!(
            retention.is_positive(),
            "the activity log's retention `{retention}` isn't positive"
        );
        match &mut self.activity_log {
            Some(log) => log.retention = Some(retention),
            None => self
                .checks
                .problem("the retention prunes the panel's activity log: call `activity_log::<S>()` first".to_owned()),
        }
        self
    }

    /// Leaves the records out of the command palette, which keeps its pages and actions: the panel
    /// has no global search, whichever resources list `globally_searchable_attributes`, as Filament's
    /// `globalSearch(false)`.
    pub fn without_global_search(mut self) -> Self {
        self.global_search = None;
        self
    }

    /// How long the palette waits for the user to stop typing before it searches the records: 500 ms
    /// unless set, as Filament's. The panel fails to boot when `debounce` is over 5 seconds, which
    /// no typing waits for.
    pub fn global_search_debounce(mut self, debounce: Duration) -> Self {
        self.checks.sets("global_search_debounce");
        if debounce > Duration::from_secs(5) {
            self.checks
                .problem("the global search can't wait more than 5 seconds for the typing to stop".to_owned());
        }
        if let Some(search) = &mut self.global_search {
            search.debounce = debounce;
        }
        self
    }

    /// Adds `provider`, a search of the host's or a plugin's own, such as a help center's articles,
    /// whose results the palette shows as a group of their own after the resources', as Filament's
    /// `globalSearch(GlobalSearchProvider)` does, but beside the resources' search rather than in its
    /// place (see [`GlobalSearchProvider`]). The palette searches with a provider even when no resource
    /// is searchable.
    ///
    /// The panel fails to boot when its ID isn't kebab case, when another provider has the same ID, and
    /// when the panel has no global search, as after [`without_global_search`](Self::without_global_search).
    pub fn global_search_provider(mut self, provider: impl GlobalSearchProvider<U>) -> Self {
        let id = provider.id();
        if !crate::schema::names::is_kebab(id) {
            self.checks.problem(format!(
                "the global search provider ID `{id}` isn't kebab case, as `help-center`"
            ));
        }
        let Some(search) = &mut self.global_search else {
            self.checks.problem(format!(
                "the global search provider `{id}` searches in a panel without a global search: drop \
                 `without_global_search`"
            ));
            return self;
        };
        let is_duplicate = search.providers.iter().any(|other| other.id() == id);
        search.providers.push(Arc::new(provider));
        if is_duplicate {
            self.checks.problem(format!(
                "two global search providers have the ID `{id}`: give each its own"
            ));
        }
        self
    }

    /// The keyboard shortcuts that open the command palette and its search, which the top bar's
    /// search field shows the first of: `[KeyBinding::primary(Key::K)]`, ⌘K or Ctrl+K, unless set.
    /// The panel fails to boot without one, since the palette is how the keyboard reaches the panel's
    /// pages.
    pub fn global_search_key_bindings(mut self, bindings: impl IntoIterator<Item = KeyBinding>) -> Self {
        self.checks.sets("global_search_key_bindings");
        let bindings: Vec<KeyBinding> = bindings.into_iter().collect();
        if bindings.is_empty() {
            self.checks
                .problem("the global search needs a key binding that opens the palette".to_owned());
        }
        if let Some(search) = &mut self.global_search {
            search.key_bindings = bindings;
        }
        self
    }

    /// Keeps each user's views of the resources' lists in the table of the model `S`, which
    /// `#[halogen::saved_view]` declares and `halogen:install --saved-views` writes, and gives every
    /// list a Views menu in its toolbar, unless its table is
    /// [`without_saved_views`](crate::table::Table::without_saved_views):
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).saved_views::<SavedView>()
    /// ```
    ///
    /// A user saves the list's query and the layout of its columns under a name, then renames the
    /// view, saves the list's state into it again, deletes it, or marks it as their default, which a
    /// visit to the list without a query applies. A view is the user's own unless they share it with
    /// the team, which the resource's policy allows with a `share_views` method, and denies without
    /// one:
    ///
    /// ```ignore
    /// pub fn share_views(user: &User) -> bool {
    ///     user.role.can_edit()
    /// }
    /// ```
    ///
    /// Others apply a shared view or save a copy of their own, and only its owner changes it.
    pub fn saved_views<S: SavedViewStore<U>>(mut self) -> Self {
        self.checks.sets("saved_views");
        self.saved_views = Some(saved_view_store::of::<S, U>());
        self
    }

    /// Keeps the drafts of the [`collaborative`](crate::form::RichEditor::collaborative) fields in the
    /// table of the model `S`, which `#[halogen::collaboration_draft]` declares and
    /// `halogen:install --collaboration` writes. The panel fails to boot with a collaborative field
    /// and no drafts.
    pub fn collaboration_drafts<S: CollaborationDraftStore>(mut self) -> Self {
        self.checks.sets("collaboration_drafts");
        let retention = self.collaboration_drafts.take().map(|drafts| drafts.retention);
        let mut drafts = Drafts::of::<S>();
        drafts.retention = retention.unwrap_or(drafts.retention);
        self.collaboration_drafts = Some(drafts);
        self
    }

    /// Keeps a [`collaboration_drafts`](Self::collaboration_drafts) draft that no edit changed for
    /// `retention`, as in `.collaboration_draft_retention(7.days())`, rather than 30 days:
    /// `halogen:prune`, which the application schedules, deletes the drafts left idle longer, and the
    /// next user to open the record's form starts from the field's saved value.
    ///
    /// # Panics
    ///
    /// When `retention` isn't positive, so that the panel fails to build.
    #[track_caller]
    pub fn collaboration_draft_retention(mut self, retention: Span) -> Self {
        self.checks.sets("collaboration_draft_retention");
        assert!(
            retention.is_positive(),
            "the collaborative drafts' retention `{retention}` isn't positive"
        );
        match &mut self.collaboration_drafts {
            Some(drafts) => drafts.retention = retention,
            None => self.checks.problem(
                "the retention prunes the collaborative fields' drafts: call `collaboration_drafts::<S>()` first"
                    .to_owned(),
            ),
        }
        self
    }

    /// Keeps the users' personal access tokens, with which AI clients act as them, in the table of the
    /// model `S`, which `#[halogen::access_token]` declares and `halogen:install --ai` writes.
    /// `halogen:prune` deletes the tokens that expired or were revoked more than a day ago.
    pub fn access_tokens<S: AccessTokenStore<U>>(mut self) -> Self {
        self.checks.sets("access_tokens");
        self.access_tokens = Some(AccessTokens::of::<S>());
        self
    }

    /// Serves the panel's MCP server at `{panel}/mcp`, with `mcp`'s settings, such as
    /// `Mcp::new().token_prefix("forge_").max_token_lifetime(30.days())`, through which AI clients
    /// act as the panel's users with a [personal access token](Panel::access_tokens) or, with
    /// [`Mcp::oauth`], an OAuth access token, each within its grant. The route has no session and no
    /// CSRF token: the resource server authenticates each request, and answers a client without a
    /// credential with MCP's `401` challenge rather than the login page. The protected resource's
    /// metadata answers at `/.well-known/oauth-protected-resource{panel}/mcp`. Each resource opens
    /// what its [`McpAccess`](crate::mcp::McpAccess) declares, its reads by default.
    ///
    /// **Experimental:** the [server](crate::mcp) stays outside 1.0's compatibility promise until it
    /// moves onto laravel-rust's own MCP (D60). The tokens, OAuth and the scopes are stable.
    pub fn mcp(mut self, mcp: Mcp) -> Self {
        self.checks.sets("mcp");
        self.mcp = Some(mcp);
        self
    }

    /// Serves the panel's HTTP API at `{panel}/api`, or in a panel with tenants under each tenant at
    /// `{panel}/{tenant}/api`, with `api`'s settings, such as `Api::new().search()`, through which
    /// scripts act as the panel's users with a [personal access token](Panel::access_tokens), within
    /// its scopes and the user's policies. Its routes have no session, no CSRF token and no Inertia:
    /// a request without a credential gets a `401` challenge as a problem, never the login page. Each
    /// resource opens what its [`ApiAccess`](crate::api::ApiAccess) declares, nothing by default, and
    /// `GET {panel}/api/openapi.json` describes it.
    ///
    /// The panel fails to boot when it keeps no personal access tokens, which the API takes.
    pub fn api(mut self, api: Api) -> Self {
        self.checks.sets("api");
        self.api = Some(api);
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
        self.login = None;
        self
    }

    /// Keeps the tables of the panel's OAuth 2.1 authorization server, which [`Mcp::oauth`] turns
    /// on, in the host type `S`, which `#[halogen::oauth_store]` declares over the models that
    /// `halogen:install --ai` writes: the clients, the users' consents, the authorization codes,
    /// the tokens, and the links between an organization's identity provider's users and the panel's,
    /// which its grant finds a user through. `halogen:prune` deletes the codes and tokens that expired
    /// or were revoked more than a day ago.
    pub fn oauth_store<S: OauthStore<U> + EnterpriseIdentityStore<U>>(mut self) -> Self {
        self.checks.sets("oauth_store");
        self.oauth = Some(Oauth::of::<S>());
        self
    }

    /// Where the toasts show: the top or bottom edge of the page, at its start, center or end, which
    /// follow the writing direction. They show at the bottom end unless set.
    pub fn notifications_position(mut self, position: NotificationsPosition) -> Self {
        self.checks.sets("notifications_position");
        self.notifications_position = position;
        self
    }
}
