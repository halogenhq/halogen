use std::sync::Arc;
use std::time::Duration;

use laravel::mail::Address;
use laravel::notification::Receives;
use laravel::time::tz::TimeZone;
use laravel::time::{ExactDuration, Timestamp, ZonedDateTimeArithmetic};

use super::{AnyPanel, Panel};
use crate::PanelUser;
use crate::activity_log::ActivityLog;
use crate::collaboration::drafts::Drafts;
use crate::dashboard_layouts::store::{self as dashboard_layout_store, UserDashboardLayouts};
use crate::discussions::{DiscussionChannel, DiscussionMail, DiscussionNotification, DiscussionReason, Discussions};
use crate::global_search::GlobalSearchProvider;
use crate::panel_id::PanelId;
use crate::resource::{BoxAbility, Resource};
use crate::saved_views::store::{self as saved_view_store, UserSavedViews};
use crate::schema::{Key, KeyBinding};
use crate::store::{
    ActivityLogStore, CollaborationDraftStore, DashboardLayoutStore, DiscussionMuteStore, DiscussionStore,
    SavedViewStore,
};

const GLOBAL_SEARCH_DEBOUNCE: Duration = Duration::from_millis(500);

pub(crate) struct Features<U> {
    pub(crate) activity_log: Option<ActivityLog<U>>,
    pub(crate) discussions: Option<Discussions<U>>,
    pub(crate) global_search: Option<GlobalSearchOptions<U>>,
    pub(crate) saved_views: Option<Arc<dyn UserSavedViews<U>>>,
    pub(crate) dashboard_layouts: Option<Arc<dyn UserDashboardLayouts<U>>>,
    pub(crate) collaboration_drafts: Option<Drafts>,
}

impl<U> Default for Features<U> {
    fn default() -> Self {
        Self {
            activity_log: None,
            discussions: None,
            global_search: Some(GlobalSearchOptions::default()),
            saved_views: None,
            dashboard_layouts: None,
            collaboration_drafts: None,
        }
    }
}

impl<U> Clone for Features<U> {
    fn clone(&self) -> Self {
        Self {
            activity_log: self.activity_log.clone(),
            discussions: self.discussions.clone(),
            global_search: self.global_search.clone(),
            saved_views: self.saved_views.clone(),
            dashboard_layouts: self.dashboard_layouts.clone(),
            collaboration_drafts: self.collaboration_drafts.clone(),
        }
    }
}

pub(crate) struct GlobalSearchOptions<U> {
    pub(crate) debounce: Duration,
    pub(crate) is_phrase: bool,
    pub(crate) key_bindings: Vec<KeyBinding>,
    pub(crate) providers: Vec<Arc<dyn GlobalSearchProvider<U>>>,
}

impl<U> Clone for GlobalSearchOptions<U> {
    fn clone(&self) -> Self {
        Self {
            debounce: self.debounce,
            is_phrase: self.is_phrase,
            key_bindings: self.key_bindings.clone(),
            providers: self.providers.clone(),
        }
    }
}

impl<U> Default for GlobalSearchOptions<U> {
    fn default() -> Self {
        Self {
            debounce: GLOBAL_SEARCH_DEBOUNCE,
            is_phrase: false,
            key_bindings: vec![KeyBinding::primary(Key::K)],
            providers: Vec::new(),
        }
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Keeps the panel's activity log in the table of the model `S`, which
    /// `#[derive(halogen::ActivityLogStore)]` declares and `halogen:install --activity-log` writes: who created,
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
    pub fn activity_log<S: ActivityLogStore<U> + laravel::model::Model>(mut self) -> Self {
        self.checks.sets("activity_log");
        let (page, export, retention) = self
            .features
            .activity_log
            .take()
            .map_or((None, None, None), |log| (log.page, log.export, log.retention));
        self.features.activity_log = Some(ActivityLog {
            store: crate::activity_log::store::of::<S, U>(),
            page,
            export,
            retention,
        });
        self
    }

    /// Lists the [`activity_log`](Self::activity_log)'s entries on the panel's Activity page, at
    /// `{panel}/activity`, for the users whom `ability`, a policy method without a record such as
    /// `AdminPolicy::view_activity`, allows. The page leaves out the entries of the records that the
    /// user may not `view` or whose policy's `view_activity` refuses them, and under a tenant those of
    /// no record and no tenant, such as a login, whose user may not access it. Its item follows the
    /// navigation's other items, in the group without a label, unless
    /// [`NavigationItem::activity`](crate::NavigationItem::activity) places it, and
    /// [`ActivityUrl`](crate::activity_log::ActivityUrl) links to it with its filters set. The panel
    /// fails to boot when it keeps no activity log.
    pub fn activity_log_page<F, M>(mut self, ability: F) -> Self
    where
        F: crate::IntoAbility<U, (), M>,
        M: 'static,
    {
        self.checks.sets("activity_log_page");
        match &mut self.features.activity_log {
            Some(log) => log.page = Some(BoxAbility::new(ability)),
            None => self.checks.problem(
                "the Activity page lists the panel's activity log: call `activity_log::<S>()` first".to_owned(),
            ),
        }
        self
    }

    /// Lets the users of the [Activity page](Self::activity_log_page) whom `ability`, a policy method
    /// without a record such as `AdminPolicy::export_activity`, allows export the entries that it shows
    /// them, as a CSV file. Nobody does without it. The panel fails to boot when it has no Activity
    /// page.
    pub fn activity_log_export<F, M>(mut self, ability: F) -> Self
    where
        F: crate::IntoAbility<U, (), M>,
        M: 'static,
    {
        self.checks.sets("activity_log_export");
        match &mut self.features.activity_log {
            Some(log) if log.page.is_some() => log.export = Some(BoxAbility::new(ability)),
            _ => self.checks.problem(
                "`activity_log_export` exports the Activity page: open it with `activity_log_page` first".to_owned(),
            ),
        }
        self
    }

    /// Keeps the [`activity_log`](Self::activity_log)'s entries for `retention`, as in
    /// `.activity_log_retention(1.year())`, rather than forever: `halogen:prune`, which the
    /// application schedules, deletes the panel's older entries. A length of months or years counts
    /// back from the moment of the prune on the calendar.
    ///
    /// # Panics
    ///
    /// When `retention` isn't positive, so that the panel fails to build.
    #[track_caller]
    pub fn activity_log_retention(mut self, retention: impl Into<ZonedDateTimeArithmetic>) -> Self {
        let retention = retention.into();
        self.checks.sets("activity_log_retention");
        assert!(
            is_positive(retention),
            "`activity_log_retention` takes a length above zero, such as `1.year()`"
        );
        match &mut self.features.activity_log {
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
        self.features.global_search = None;
        self
    }

    /// Searches every resource's records for the whole text that the user types, rather than for each of its words. A
    /// resource's own `split_global_search_terms` says otherwise for its records.
    pub fn without_split_global_search_terms(mut self) -> Self {
        self.checks.sets_beside("without_split_global_search_terms");
        if let Some(search) = &mut self.features.global_search {
            search.is_phrase = true;
        }
        self
    }

    /// How long the palette waits for the user to stop typing before it searches the records: 500 ms
    /// unless set.
    pub fn global_search_debounce(mut self, debounce: impl Into<ExactDuration>) -> Self {
        let debounce = *debounce.into();
        self.checks.sets("global_search_debounce");
        if let Some(search) = &mut self.features.global_search {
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
        let Some(search) = &mut self.features.global_search else {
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
            self.checks.problem(
                "the global search needs a key binding that opens the palette: give it one, or drop it with \
                 `without_global_search`"
                    .to_owned(),
            );
        }
        if let Some(search) = &mut self.features.global_search {
            search.key_bindings = bindings;
        }
        self
    }

    /// Keeps each user's views of the resources' lists in the table of the model `S`, which
    /// `#[derive(halogen::SavedViewStore)]` declares and `halogen:install --saved-views` writes, and gives every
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
    pub fn saved_views<S: SavedViewStore<U> + laravel::model::Model>(mut self) -> Self {
        self.checks.sets("saved_views");
        self.features.saved_views = Some(saved_view_store::of::<S, U>());
        self
    }

    /// Lets each user move, add, remove and widen the widgets of a dashboard, and keeps their layout in
    /// the table of the model `S`, which `#[derive(halogen::DashboardLayoutStore)]` declares and
    /// `halogen:install --dashboard-layouts` writes:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .dashboard::<AdminDashboard>()
    ///     .dashboard_layouts::<DashboardLayout>()
    /// ```
    ///
    /// A widget that the application adds shows in its declared place to those who have a layout too,
    /// unless it is [`hidden_by_default`](crate::widgets::WidgetOptions::hidden_by_default). A dashboard
    /// whose [`HAS_LAYOUTS`](crate::Dashboard::HAS_LAYOUTS) is `false` stays as it is declared. Each
    /// tenant keeps its own layouts.
    pub fn dashboard_layouts<S: DashboardLayoutStore<U> + laravel::model::Model>(mut self) -> Self {
        self.checks.sets("dashboard_layouts");
        self.features.dashboard_layouts = Some(dashboard_layout_store::of::<S, U>());
        self
    }

    /// Keeps the drafts of the [`collaborative`](crate::form::RichEditor::collaborative) fields in the
    /// table of the model `S`, which `#[derive(halogen::CollaborationDraftStore)]` declares and
    /// `halogen:install --collaboration` writes. The panel fails to boot with a collaborative field
    /// and no drafts.
    pub fn collaboration_drafts<S: CollaborationDraftStore>(mut self) -> Self {
        self.checks.sets("collaboration_drafts");
        let retention = self.features.collaboration_drafts.take().map(|drafts| drafts.retention);
        let mut drafts = Drafts::of::<S>();
        drafts.retention = retention.unwrap_or(drafts.retention);
        self.features.collaboration_drafts = Some(drafts);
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
    pub fn collaboration_draft_retention(mut self, retention: impl Into<ZonedDateTimeArithmetic>) -> Self {
        let retention = retention.into();
        self.checks.sets("collaboration_draft_retention");
        assert!(
            is_positive(retention),
            "`collaboration_draft_retention` takes a length above zero, such as `7.days()`"
        );
        match &mut self.features.collaboration_drafts {
            Some(drafts) => drafts.retention = retention,
            None => self.checks.problem(
                "`collaboration_draft_retention` prunes drafts that the panel doesn't keep: call \
                 `collaboration_drafts::<S>()` first"
                    .to_owned(),
            ),
        }
        self
    }
}

impl<U: PanelUser + Receives<DiscussionChannel>, I: PanelId> Panel<U, I> {
    /// Keeps the discussions of the resources and pages that ask for one, `#[halogen::resource(..,
    /// discussions)]` and `#[halogen::page(.., discussions)]`, in the table of the model `S`, which
    /// `#[derive(halogen::DiscussionStore)]` declares and `halogen:install --discussions` writes:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .database_notifications::<DatabaseNotification>()
    ///     .discussions::<DiscussionMessage>()
    /// ```
    ///
    /// A message notifies the users it mentions, and a reply its thread's participants, through the
    /// panel's [`database_notifications`](Self::database_notifications), which come first.
    pub fn discussions<S: DiscussionStore<U> + laravel::model::Model>(mut self) -> Self {
        if self.notifications.database.is_none() {
            self.checks.problem(
                "discussions notify through the panel's database notifications: call `database_notifications::<S>()` \
                 first"
                    .to_owned(),
            );
        }
        let (mail, mutes) = match self.features.discussions.take() {
            Some(before) => (before.mail, before.mutes),
            None => (None, None),
        };
        self.features.discussions = Some(Discussions {
            store: crate::discussions::store::of::<S, U>(),
            notify: Arc::new(|users: Vec<U>, delivery| {
                Box::pin(async move {
                    laravel::notification::to::<U>(&users)
                        .queue(DiscussionNotification(delivery))
                        .await
                })
            }),
            preferred_locale: <U as Receives<DiscussionChannel>>::preferred_locale,
            mail,
            mutes,
        });
        self
    }

    /// Lets each user mute a thread they wrote in, with a button on its first message, and turn the emails of
    /// [`discussion_mail`](Self::discussion_mail) off on their profile. The model `S`, which
    /// `#[derive(halogen::DiscussionMuteStore)]` declares and `halogen:install --discussions` writes, keeps
    /// what they chose:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .database_notifications::<DatabaseNotification>()
    ///     .discussions::<DiscussionMessage>()
    ///     .discussion_mutes::<DiscussionMute>()
    /// ```
    ///
    /// A mention notifies a user in a muted thread too, and the bell shows what the emails leave out.
    pub fn discussion_mutes<S: DiscussionMuteStore<U> + laravel::model::Model>(mut self) -> Self {
        let Some(discussions) = &mut self.features.discussions else {
            self.checks
                .problem("the users mute the panel's discussions: call `discussions::<S>()` first".to_owned());
            return self;
        };
        discussions.mutes = Some(crate::discussions::mutes::of::<S, U>());
        self
    }

    /// Mails the users whom a message notifies for one of `reasons` too, once each notification is
    /// delivered, with the same link to the page they reach the discussion through. The email goes
    /// out from its own queued job,
    /// [`SendDiscussionEmail`](crate::discussions::SendDiscussionEmail), which checks again, as it
    /// sends, that the user may still read the discussion:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .database_notifications::<DatabaseNotification>()
    ///     .discussions::<DiscussionMessage>()
    ///     .discussion_mail([DiscussionReason::Mention])
    /// ```
    ///
    /// The email is a [`DiscussionEmail`](crate::mail::DiscussionEmail), sent to the address that the
    /// user type gives, through the application's mailer, as `config/mail` configures it.
    pub fn discussion_mail(mut self, reasons: impl IntoIterator<Item = DiscussionReason>) -> Self
    where
        for<'a> &'a U: Into<Address>,
    {
        let Some(discussions) = &mut self.features.discussions else {
            self.checks
                .problem("the discussions' mail sends their notifications: call `discussions::<S>()` first".to_owned());
            return self;
        };
        discussions.mail = Some(DiscussionMail {
            reasons: reasons.into_iter().collect(),
            address: Arc::new(|user: &U| user.into()),
        });
        self
    }
}

pub(crate) fn problems<U: 'static>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = without_their_feature(panel);
    let is_silent = panel.renderer.is_some() && !panel.http.broadcasting;
    for resource in &panel.resources {
        let slug = resource.identity().slug();
        let editor = resource
            .schema()
            .form_fields()
            .into_iter()
            .find(|field| crate::collaboration::sync::is_collaborative(field));
        if let Some(field) = editor {
            let field = field.name();
            if panel.features.collaboration_drafts.is_none() {
                problems.push(format!(
                    "the `{slug}` resource's `{field}` is collaborative, whose drafts the panel keeps: add \
                     `collaboration_drafts::<S>()` to the panel, with the model that `halogen:install --collaboration` \
                     writes"
                ));
            }
            if is_silent {
                problems.push(format!(
                    "the `{slug}` resource's `{field}` is collaborative, which its editors share over a broadcast: add \
                     `broadcasting()` to the panel"
                ));
            }
        }
        if is_silent {
            problems.extend(unheard(&format!("the `{slug}` resource's list"), &**resource));
            for lens in resource.navigation().lenses() {
                if let Some(shown) = resource.lens(lens.name()) {
                    problems.extend(unheard(
                        &format!("the `{slug}` resource's `{}` lens", lens.name()),
                        &*shown,
                    ));
                }
            }
        }
    }
    problems
}

fn unheard<U: 'static>(list: &str, resource: &dyn Resource<U>) -> Vec<String> {
    let schema = resource.schema();
    [
        (schema.declared().table.live.is_some(), "auto_refresh"),
        (!schema.live_events().is_empty(), "live_on_channel"),
    ]
    .into_iter()
    .filter(|(is_set, _)| *is_set)
    .map(|(_, setter)| {
        format!("{list} has `{setter}`, which follows the panel's broadcasts: add `broadcasting()` to the panel")
    })
    .collect()
}

// A plugin's settings may wait for the feature, so only the host's count.
fn without_their_feature<U: 'static>(panel: &AnyPanel<U>) -> Vec<String> {
    let features: [(bool, &[&str], &str); 3] = [
        (
            panel.notifications.database.is_some(),
            &[
                "database_notifications_position",
                "database_notifications_polling_interval",
            ],
            "sets up the bell, and the panel has none: add `database_notifications`",
        ),
        (
            panel.features.global_search.is_some(),
            &[
                "global_search_debounce",
                "global_search_key_bindings",
                "without_split_global_search_terms",
            ],
            "sets up the global search, and the panel has none: drop it, or `without_global_search`",
        ),
        (
            panel.branding.logo.is_some(),
            &["dark_mode_brand_logo", "brand_logo_height"],
            "goes with a logo, and the panel has none: add `brand_logo`",
        ),
    ];
    let checks = &panel.checks;
    let never_polls = panel.notifications.database_polling_interval.is_none();
    features
        .into_iter()
        .filter(|(is_on, ..)| !is_on)
        .flat_map(|(_, settings, lack)| {
            settings
                .iter()
                .filter(move |setting| checks.is_set_by_host(setting))
                .map(move |setting| match *setting {
                    "database_notifications_polling_interval" if never_polls => {
                        "without_database_notifications_polling"
                    }
                    setting => setting,
                })
                .map(move |setting| format!("`{setting}` {lack}"))
        })
        .collect()
}

fn is_positive(length: ZonedDateTimeArithmetic) -> bool {
    let start = Timestamp::UNIX_EPOCH.to_zoned_datetime(TimeZone::UTC);
    start.checked_add(length).map_or(true, |end| end > start)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::tests::User;

    #[test]
    fn the_global_search_keeps_a_key_binding() {
        let panel = || Panel::new(crate::any_user::<User>);
        assert_eq!(
            panel().global_search_key_bindings([]).checks.problems,
            [
                "the global search needs a key binding that opens the palette: give it one, or drop it with \
                 `without_global_search`"
            ]
        );
        // A panel without a searchable resource shares no search, so that the palette searches nothing.
        assert!(panel().global_search_schema().is_none());
    }

    #[test]
    fn a_setting_goes_with_its_feature_in_either_order() {
        let panel = || Panel::new(crate::any_user::<User>);
        let without_logo = "goes with a logo, and the panel has none: add `brand_logo`";
        let without_search = "sets up the global search, and the panel has none: drop it, or `without_global_search`";
        let without_bell = "sets up the bell, and the panel has none: add `database_notifications`";
        for (panel, setting, lack) in [
            (panel().brand_logo_height("2rem"), "brand_logo_height", without_logo),
            (
                panel().dark_mode_brand_logo("/dark.svg"),
                "dark_mode_brand_logo",
                without_logo,
            ),
            (
                panel()
                    .global_search_debounce(Duration::from_millis(300))
                    .without_global_search(),
                "global_search_debounce",
                without_search,
            ),
            (
                panel().without_global_search().without_split_global_search_terms(),
                "without_split_global_search_terms",
                without_search,
            ),
            (
                panel().database_notifications_polling_interval(Duration::from_secs(60)),
                "database_notifications_polling_interval",
                without_bell,
            ),
            (
                panel().without_database_notifications_polling(),
                "without_database_notifications_polling",
                without_bell,
            ),
        ] {
            assert_eq!(super::problems(&panel), [format!("`{setting}` {lack}")]);
        }
        let whole = panel()
            .brand_logo_height("2rem")
            .brand_logo("/logo.svg")
            .global_search_debounce(Duration::from_millis(300));
        assert!(super::problems(&whole).is_empty());
    }
}
