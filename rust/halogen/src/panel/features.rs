//! The features that each panel turns on or tunes: the activity log, the discussions, global search,
//! saved views and collaboration drafts.

use std::sync::Arc;
use std::time::Duration;

use laravel::auth::{Ability, Authenticatable};
use laravel::mail::Address;
use laravel::notification::Receives;
use laravel::time::ZonedDateTimeArithmetic;
use serde::Serialize;

use super::{AnyPanel, Panel};
use crate::activity_log::ActivityLog;
use crate::collaboration::drafts::Drafts;
use crate::discussions::{DiscussionChannel, DiscussionMail, DiscussionNotification, DiscussionReason, Discussions};
use crate::global_search::GlobalSearchProvider;
use crate::http::PanelUser;
use crate::panel_id::PanelId;
use crate::resource::BoxAbility;
use crate::saved_views::store::{self as saved_view_store, UserSavedViews};
use crate::schema::{Key, KeyBinding};
use crate::store::{ActivityLogStore, CollaborationDraftStore, DiscussionStore, SavedViewStore};

/// How long the palette waits for the user to stop typing before it searches the records, as
/// Filament's `globalSearchDebounce` default.
const GLOBAL_SEARCH_DEBOUNCE: Duration = Duration::from_millis(500);

pub(crate) struct Features<U> {
    pub(crate) activity_log: Option<ActivityLog<U>>,
    /// The discussions of the resources and pages that have one.
    pub(crate) discussions: Option<Discussions<U>>,
    /// The palette's search of the resources' records, unless
    /// [`without_global_search`](Panel::without_global_search) turned it off.
    pub(crate) global_search: Option<GlobalSearchOptions<U>>,
    /// The store of the users' saved views of the lists.
    pub(crate) saved_views: Option<Arc<dyn UserSavedViews<U>>>,
    pub(crate) collaboration_drafts: Option<Drafts>,
}

impl<U> Default for Features<U> {
    fn default() -> Self {
        Self {
            activity_log: None,
            discussions: None,
            global_search: Some(GlobalSearchOptions::default()),
            saved_views: None,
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
            collaboration_drafts: self.collaboration_drafts.clone(),
        }
    }
}

/// How the command palette searches the panel's records, which the panel's `global_search_*`
/// methods set.
pub(crate) struct GlobalSearchOptions<U> {
    pub(crate) debounce: Duration,
    pub(crate) key_bindings: Vec<KeyBinding>,
    /// The searches of the host and the plugins that run beside the resources'.
    pub(crate) providers: Vec<Arc<dyn GlobalSearchProvider<U>>>,
}

impl<U> Clone for GlobalSearchOptions<U> {
    fn clone(&self) -> Self {
        Self {
            debounce: self.debounce,
            key_bindings: self.key_bindings.clone(),
            providers: self.providers.clone(),
        }
    }
}

impl<U> Default for GlobalSearchOptions<U> {
    fn default() -> Self {
        Self {
            debounce: GLOBAL_SEARCH_DEBOUNCE,
            key_bindings: vec![KeyBinding::primary(Key::K)],
            providers: Vec::new(),
        }
    }
}

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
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
        let (page, retention) = self
            .features
            .activity_log
            .take()
            .map_or((None, None), |log| (log.page, log.retention));
        self.features.activity_log = Some(ActivityLog {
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
        match &mut self.features.activity_log {
            Some(log) => log.page = Some(BoxAbility::new(ability)),
            None => self.checks.problem(
                "the Activity page lists the panel's activity log: call `activity_log::<S>()` first".to_owned(),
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
            !crate::time::exact(retention).is_zero(),
            "the activity log's retention isn't positive"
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

    /// How long the palette waits for the user to stop typing before it searches the records: 500 ms
    /// unless set, as Filament's. The panel fails to boot when `debounce` is over 5 seconds, which
    /// no typing waits for.
    pub fn global_search_debounce(mut self, debounce: impl Into<ZonedDateTimeArithmetic>) -> Self {
        let debounce = crate::time::exact(debounce);
        self.checks.sets("global_search_debounce");
        if debounce > Duration::from_secs(5) {
            self.checks
                .problem("the global search can't wait more than 5 seconds for the typing to stop".to_owned());
        }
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
            self.checks
                .problem("the global search needs a key binding that opens the palette".to_owned());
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
            !crate::time::exact(retention).is_zero(),
            "the collaborative drafts' retention isn't positive"
        );
        match &mut self.features.collaboration_drafts {
            Some(drafts) => drafts.retention = retention,
            None => self.checks.problem(
                "the retention prunes the collaborative fields' drafts: call `collaboration_drafts::<S>()` first"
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
        self.features.discussions = Some(Discussions {
            store: crate::discussions::store::of::<S, U>(),
            notify: Arc::new(|users: Vec<U>, delivery| {
                Box::pin(async move {
                    laravel::notification::to::<U>(&users)
                        .queue(DiscussionNotification(delivery))
                        .await
                })
            }),
            mail: self
                .features
                .discussions
                .take()
                .and_then(|discussions| discussions.mail),
        });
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

/// The collaborative fields of a panel that keeps no drafts.
pub(crate) fn problems<U: 'static>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    for resource in &panel.resources {
        if panel.features.collaboration_drafts.is_none()
            && let Some(field) = resource.schema().form_fields().into_iter().find(|field| {
                field
                    .upload()
                    .and_then(|upload| upload.content())
                    .is_some_and(|content| content.is_collaborative())
            })
        {
            problems.push(format!(
                "the `{}` resource's `{}` is collaborative, whose drafts the panel keeps: add \
                     `collaboration_drafts::<S>()` to the panel, with the model that `halogen:install --collaboration` \
                     writes",
                resource.identity().slug(),
                field.name(),
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::tests::User;

    #[test]
    fn the_global_search_waits_at_most_five_seconds_and_keeps_a_key_binding() {
        use std::time::Duration;

        let panel = || Panel::new(crate::any_user::<User>);
        assert!(
            panel()
                .global_search_debounce(Duration::from_secs(5))
                .checks
                .problems
                .is_empty()
        );
        assert_eq!(
            panel().global_search_debounce(Duration::from_secs(6)).checks.problems,
            ["the global search can't wait more than 5 seconds for the typing to stop"]
        );
        assert_eq!(
            panel().global_search_key_bindings([]).checks.problems,
            ["the global search needs a key binding that opens the palette"]
        );
        // A panel without a searchable resource shares no search, so that the palette searches nothing.
        assert!(panel().global_search_schema().is_none());
    }
}
