use std::future::Future;

use serde::Serialize;

use super::TestPanel;
use crate::Resource;
use crate::action::ActionName;
use crate::activity_log::{ActivityQuery, StoredActivity, key_text};
use crate::events::{FieldChange, Origin};
use crate::http::PanelUser;
use crate::panel::Panels;

/// How many entries an assertion reads from the store at a time.
const CHUNK: u64 = 100;

/// Assertions on the panel's [activity log](mod@crate::activity_log), read from its store, as the
/// record's timeline reads it:
///
/// ```ignore
/// use halogen::testing::prelude::*;
///
/// app.halogen().update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Fresh")).acting_as(&ann).await;
/// app.halogen()
///     .assert_activity_logged::<PostResource>(&post.id, |entry| {
///         entry.event == ActivityEvent::Updated && entry.changed("title")
///     })
///     .await;
/// app.halogen().assert_activity_not_logged::<PostResource>(&draft.id).await;
/// ```
///
/// An entry is written in the transaction of the write that it records, so a write that rolled back
/// left none. The entries keep the changes as the write's event carried them, projected and masked,
/// rather than as a viewer's timeline narrows them.
pub trait ActivityLogAssertions<U> {
    /// Assert that the log holds an entry of the record of `R` whose primary key is `key` that
    /// `matches`.
    ///
    /// # Panics
    ///
    /// Panics when none does, listing the record's entries, and when the panel keeps no activity log.
    fn assert_activity_logged<R: Resource<U> + Default>(
        &self,
        key: impl Serialize,
        matches: impl Fn(&LoggedActivity<U>) -> bool,
    ) -> impl Future<Output = ()>;

    /// Assert that the log holds no entry of the record of `R` whose primary key is `key`.
    ///
    /// # Panics
    ///
    /// Panics when it holds one, listing them, and when the panel keeps no activity log.
    fn assert_activity_not_logged<R: Resource<U> + Default>(&self, key: impl Serialize) -> impl Future<Output = ()>;
}

impl<U: PanelUser, T> ActivityLogAssertions<U> for TestPanel<'_, U, T> {
    async fn assert_activity_logged<R: Resource<U> + Default>(
        &self,
        key: impl Serialize,
        matches: impl Fn(&LoggedActivity<U>) -> bool,
    ) {
        let (record, entries) = logged::<U, R>(self.panel_name(), key).await;
        assert!(
            entries.iter().any(matches),
            "expected an entry of {record} in the activity log matching the predicate; it holds {}: {:#?}",
            entries.len(),
            entries.iter().map(LoggedActivity::summary).collect::<Vec<_>>(),
        );
    }

    async fn assert_activity_not_logged<R: Resource<U> + Default>(&self, key: impl Serialize) {
        let (record, entries) = logged::<U, R>(self.panel_name(), key).await;
        assert!(
            entries.is_empty(),
            "expected no entry of {record} in the activity log; it holds {}: {:#?}",
            entries.len(),
            entries.iter().map(LoggedActivity::summary).collect::<Vec<_>>(),
        );
    }
}

/// An entry of the activity log, as an [`ActivityLogAssertions`] predicate reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct LoggedActivity<U> {
    /// What happened to the record.
    pub event: ActivityEvent,
    /// The user who did it, while their account exists.
    pub actor: Option<U>,
    /// Where it comes from: the panel's pages, or a client that acted as the user.
    pub origin: Origin,
    /// The bulk run that the entry belongs to, which the entries of its other records share.
    pub batch: Option<String>,
    /// The key of the tenant that the write ran under, as text, in a panel with tenancy.
    pub tenant: Option<String>,
    /// The fields that the write changed, as its event carried them.
    pub changes: Vec<FieldChange>,
    /// When it happened, in RFC 3339.
    pub created_at: String,
}

impl<U> LoggedActivity<U> {
    /// The change of `field`, if the write changed it.
    pub fn change(&self, field: &str) -> Option<&FieldChange> {
        self.changes.iter().find(|change| change.field == field)
    }

    /// Whether the write changed `field`.
    pub fn changed(&self, field: &str) -> bool {
        self.change(field).is_some()
    }

    fn summary(&self) -> String {
        let fields: Vec<&str> = self.changes.iter().map(|change| change.field.as_str()).collect();
        format!(
            "{:?} at {}, batch {:?}, tenant {:?}, changing {fields:?}",
            self.event, self.created_at, self.batch, self.tenant
        )
    }
}

/// What an entry of the activity log records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivityEvent {
    /// The record was created.
    Created,
    /// The record was updated.
    Updated,
    /// The record was deleted.
    Deleted,
    /// An action ran on the record, by its name, or the application's own code wrote the entry
    /// under its own name.
    Action(String),
    /// A bulk action ran on the record among others, by its name.
    BulkAction(String),
}

impl ActivityEvent {
    /// The run of the action `A`: `ActivityEvent::action::<Publish>()`.
    pub fn action<A: ActionName>() -> Self {
        Self::Action(A::NAME.to_owned())
    }

    /// The run of the bulk action `A` on the record: `ActivityEvent::bulk_action::<ApproveSelected>()`.
    pub fn bulk_action<A: ActionName>() -> Self {
        Self::BulkAction(A::NAME.to_owned())
    }

    fn of<U>(stored: &StoredActivity<U>) -> Self {
        match (stored.event.as_str(), &stored.batch) {
            ("created", _) => Self::Created,
            ("updated", _) => Self::Updated,
            ("deleted", _) => Self::Deleted,
            (name, Some(_)) => Self::BulkAction(name.to_owned()),
            (name, None) => Self::Action(name.to_owned()),
        }
    }
}

/// The record that `key` names, and every entry of it in the log of the panel of `U` whose ID type's
/// path is `panel`, newest first.
async fn logged<U: PanelUser, R: Resource<U> + Default>(
    panel: &str,
    key: impl Serialize,
) -> (String, Vec<LoggedActivity<U>>) {
    let panel = laravel::resolve::<Panels>()
        .await
        .ok()
        .and_then(|panels| panels.find::<U>(Some(panel)))
        .unwrap_or_else(|| panic!("the panel `{panel}` isn't registered"));
    let log = panel
        .features
        .activity_log
        .as_ref()
        .unwrap_or_else(|| panic!("the panel keeps no activity log: call `Panel::activity_log::<S>()`"));
    let slug = R::default().identity().slug().to_owned();
    let key = serde_json::to_value(key).unwrap_or_else(|error| panic!("the record's key doesn't serialize: {error}"));
    let record = format!("the record `{}` of `{slug}`", key_text(&key));
    let mut query = ActivityQuery {
        panel: panel.path.to_string(),
        resources: vec![slug],
        record_key: Some(key_text(&key)),
        limit: CHUNK,
        ..ActivityQuery::default()
    };
    let mut entries = Vec::new();
    loop {
        let chunk = log
            .store
            .list(&query)
            .await
            .unwrap_or_else(|error| panic!("the activity log couldn't be read: {error}"));
        let is_last = (chunk.len() as u64) < CHUNK;
        query.before = chunk.last().map(|entry| entry.id.clone());
        entries.extend(chunk.into_iter().map(|stored| LoggedActivity {
            event: ActivityEvent::of(&stored),
            actor: stored.actor,
            origin: stored.origin,
            batch: stored.batch,
            tenant: stored.tenant,
            changes: stored.changes,
            created_at: stored.created_at,
        }));
        if is_last {
            return (record, entries);
        }
    }
}
