use std::any::{TypeId, type_name};
use std::collections::{BTreeMap, HashMap};
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use schemars::Schema;
use serde_json::{Map, Value};

use super::actions::{assert_new, find_record_less, record_less_states};
use super::badges::ActionBadges;
use super::builtin::{assert_not_builtin, assert_own_transaction, own_ability};
use super::definition::{self, ActionSpec, Words};
use super::files::makes_file;
use super::queued::{QueuedRun, assert_queueable};
use super::record_less::{RecordLessAction, ResourceAction};
use super::result::Answers;
use super::run::{
    ActionsAccess, ModalAccess, RunInput, assert_no_uploads, blank_passwords, check_modal, failed, input_json_schema,
    throttle, validated,
};
use super::trigger::{Trigger, trigger_methods, trigger_style_methods};
use super::{ActionDefinition, ActionName, ActionResult, Input, RateLimit, assert_same_panel, overlaps, shows_in};
use crate::form::FormSpec;
use crate::http::precognition::Precognition;
use crate::i18n::Label;
use crate::macro_support::hooked;
use crate::panel::{AbilityList, AnyPanel, Decider};
use crate::panel_id::PanelKey;
use crate::resource::{BoxFuture, ErasedRecord, ModelResource, RecordFn, TableQuery};
use crate::schema::{self, BuiltinActionName, Status};
use crate::version::ExpectedVersion;
use crate::{Notification, PanelId, PanelUser, PolicyAbility, Resource};

/// How many selected records a bulk action loads at once.
pub(crate) const BULK_CHUNK: usize = 100;

const NAMED_REASONS: usize = 3;

const NAMED_RECORDS: usize = 3;

/// The records that a run of a bulk action selects: the rows that the user ticked, by route key,
/// or every record that the list's search, filters and tab match, but the rows that the user
/// unticked since, `{ "all": true, "except": [..] }`. Wherever a selection comes from, the table's
/// "select all", a test or another client, it resolves to the same keys, under
/// the table's [`max_selectable_records`](crate::table::Table::max_selectable_records) (D12).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Selection {
    /// The rows with these route keys, in the order of the selection.
    Keys(Vec<String>),
    /// Every record that the query matches, but those with these route keys.
    All {
        /// The route keys of the rows that the user unticked.
        except: Vec<String>,
    },
}

impl Selection {
    // Its keys without repeats, or of every record that `query` matches within the resource's scope but `except`'s, in key
    // order. A key of `except` that the scope doesn't hold, or that isn't a key at all, is ignored, so that the run never
    // tells whether such a record exists. `None` when the selection holds more than `max` records, or leaves more of them
    // out.
    pub(crate) async fn resolve<U: Send + Sync + 'static>(
        &self,
        resource: &dyn Resource<U>,
        user: &U,
        query: TableQuery,
        max: u64,
    ) -> laravel::Result<Option<Vec<String>>> {
        let keys = match self {
            Self::Keys(keys) => distinct(keys),
            Self::All { except } => {
                let except = distinct(except);
                if except.len() as u64 > max {
                    return Ok(None);
                }
                resource
                    .reads()
                    .matching_keys(user, query, except, max.saturating_add(1))
                    .await?
            }
        };
        Ok((keys.len() as u64 <= max).then_some(keys))
    }
}

fn distinct(keys: &[String]) -> Vec<String> {
    let mut seen = std::collections::BTreeSet::new();
    keys.iter().filter(|key| seen.insert(key.as_str())).cloned().collect()
}

/// An action on the selected records of a model, such as publishing the selected posts. It
/// is declared as an [`Action`](super::Action) is, and runs on each record on its own:
///
/// ```ignore
/// #[derive(Action)]
/// pub struct PublishSelected;
///
/// impl BulkAction for PublishSelected {
///     type Model = Post;
///     type User = User;
///     type Input = ();
///
///     fn definition(definition: ActionDefinition<Post>) -> ActionDefinition<Post> {
///         definition.icon(Icon::Send).requires_confirmation().visible_with(|post| !post.published)
///     }
///
///     async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
///         Ok(PostPolicy::publish(user, post))
///     }
///
///     async fn handle(post: &mut Post, _user: &User, _input: &()) -> laravel::Result<()> {
///         post.update().published(true).await
///     }
/// }
/// ```
///
/// The panel authorizes each record: a record that `authorize` denies, or that the definition's
/// `visible` hides or `disabled` disables, is skipped rather than failing the run, and only a record
/// that allows one of the table's bulk actions can be selected. Each record runs in its own
/// transaction, when the panel has them, and dispatches
/// [`BulkActionRan`](crate::events::BulkActionRan); an error from `handle` rolls that record back and
/// counts it as failed. The toast then sums up the [`BulkOutcome`].
///
/// The input is validated once, and is `Serialize` and `DeserializeOwned` so that a queued bulk
/// action can carry it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a bulk action",
    label = "no `impl halogen::action::BulkAction` for this type",
    note = "implement `halogen::action::BulkAction` for `{Self}`, and add it to a resource's `toolbar_actions`"
)]
pub trait BulkAction: ActionName + Send + Sync + 'static {
    /// The model whose records the action runs on.
    type Model: Send + Sync + 'static;

    /// The panel's user, who runs the action.
    type User: Send + Sync + 'static;

    /// What the action's modal collects, which `handle` receives for every record.
    type Input: Input + Sync;

    /// How the action shows, as [`Action::definition`](super::Action::definition) does. Its
    /// `visible` and `disabled` closures skip the records they hide or disable.
    fn definition(
        definition: ActionDefinition<Self::Model, Self::Input>,
    ) -> ActionDefinition<Self::Model, Self::Input> {
        definition
    }

    /// Whether `user` may run the action on `record`.
    fn authorize(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action on `record`, one of the selected records, with the modal's validated `input`.
    fn handle(
        record: &mut Self::Model,
        user: &Self::User,
        input: &Self::Input,
    ) -> impl Future<Output = laravel::Result<()>> + Send;
}

/// What the resource `R` can run on each of its selected records: each [`BulkAction`], and Halogen's
/// own, such as [`DeleteBulkAction`](super::DeleteBulkAction), which check and write through `R`.
/// Implement [`BulkAction`] for a bulk action of your own.
pub trait BulkActionOf<R>: ActionName + Send + Sync + 'static {
    /// The model whose records the action runs on.
    type Model: Send + Sync + 'static;

    /// The panel's user, who runs the action.
    type User: Send + Sync + 'static;

    /// What the action's modal collects.
    type Input: Input + Sync;

    /// How the action shows, as [`BulkAction::definition`] does.
    fn definition(definition: ActionDefinition<Self::Model, Self::Input>)
    -> ActionDefinition<Self::Model, Self::Input>;

    /// Whether `user` may run the action on `record`.
    fn authorize(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action on `record`, one of the selected records.
    fn handle(
        record: &mut Self::Model,
        user: &Self::User,
        input: &Self::Input,
    ) -> impl Future<Output = laravel::Result<()>> + Send;
}

impl<A: BulkAction, R> BulkActionOf<R> for A {
    type Model = A::Model;
    type User = A::User;
    type Input = A::Input;

    fn definition(definition: ActionDefinition<A::Model, A::Input>) -> ActionDefinition<A::Model, A::Input> {
        <A as BulkAction>::definition(definition)
    }

    fn authorize(user: &A::User, record: &A::Model) -> impl Future<Output = laravel::Result<Access>> + Send {
        <A as BulkAction>::authorize(user, record)
    }

    fn handle(
        record: &mut A::Model,
        user: &A::User,
        input: &A::Input,
    ) -> impl Future<Output = laravel::Result<()>> + Send {
        <A as BulkAction>::handle(record, user, input)
    }
}

/// An action on a model's selected records that handles them together, once, such as
/// emailing the selected subscribers in one message. It is declared as a [`BulkAction`] is, and its
/// `handle` receives every selected record that the user may run it on:
///
/// ```ignore
/// impl BulkCollectionAction for EmailSelected {
///     type Model = Subscriber;
///     type User = User;
///     type Input = EmailInput;
///
///     fn definition(definition: ActionDefinition<Subscriber, EmailInput>) -> ActionDefinition<Subscriber, EmailInput> {
///         definition.label("Email the selected subscribers").schema([TextInput::new(EmailInput::subject)])
///     }
///
///     async fn authorize(user: &User, subscriber: &Subscriber) -> laravel::Result<Access> {
///         Ok(SubscriberPolicy::update(user, subscriber))
///     }
///
///     async fn handle(subscribers: &mut [Subscriber], _user: &User, input: &EmailInput) -> laravel::Result<ActionResult> {
///         mail::to(subscribers).send(Announcement::new(&input.subject)).await?;
///         Ok(ActionResult::success(format!("Emailed {} subscribers.", subscribers.len())))
///     }
/// }
/// ```
///
/// The panel authorizes each record as it does a bulk action's, under the same selection cap, then
/// reads the allowed records again, locked, in one transaction when the panel has them, and runs
/// `handle` on them once. Each record dispatches [`BulkActionRan`](crate::events::BulkActionRan)
/// with what `handle` changed in it. `handle`'s result is the run's toast and redirect; without a
/// toast of its own, the toast counts the records. An error from `handle` rolls every record back.
///
/// The input is `Serialize` and `DeserializeOwned` so that a queued bulk action can carry it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a bulk collection action",
    label = "no `impl halogen::action::BulkCollectionAction` for this type",
    note = "implement `halogen::action::BulkCollectionAction` for `{Self}`, and add it to a resource's \
            `toolbar_actions` with `add_collection`"
)]
pub trait BulkCollectionAction: ActionName + Send + Sync + 'static {
    /// The model whose records the action runs on.
    type Model: Send + Sync + 'static;

    /// The panel's user, who runs the action.
    type User: Send + Sync + 'static;

    /// What the action's modal collects, which `handle` receives.
    type Input: Input + Sync;

    /// How the action shows, as [`BulkAction::definition`] does.
    fn definition(
        definition: ActionDefinition<Self::Model, Self::Input>,
    ) -> ActionDefinition<Self::Model, Self::Input> {
        definition
    }

    /// Whether `user` may run the action on `record`, which leaves the records it denies out of the
    /// set that `handle` receives.
    fn authorize(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action on `records`, the selected records that the user may run it on, with the
    /// modal's validated `input`.
    fn handle(
        records: &mut [Self::Model],
        user: &Self::User,
        input: &Self::Input,
    ) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

/// Skips one record of a bulk action's run, for its `reason`, as a [`BulkAction`]'s `handle` returns
/// it: `return Err(Skip("not ready".into()).into())`. The record's writes roll back, and its outcome
/// is [`RecordOutcome::Rejected`] with the reason, which the toast groups the records by, as in
/// "1 skipped: not ready (Draft)". The reason reads after a count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skip(pub String);

/// Fails one record of a bulk action's run, for its `reason`, as [`Skip`] skips one: its writes roll
/// back, and its outcome is [`RecordOutcome::Failed`] with the reason, as in "1 failed: the mail
/// server refused it (Weekly digest)". Any other error of `handle` fails its record too, with the
/// message of a client error, such as `abort_with(409, "..")`, and without a reason otherwise. In an
/// [`atomic`](ActionDefinition::atomic) run, a failure rolls every record back, and the others'
/// outcome is [`RecordOutcome::NotAttempted`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fail(pub String);

impl std::fmt::Display for Skip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Skip {}

impl std::fmt::Display for Fail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Fail {}

/// What a bulk action's run did with one selected record, and why, when it says.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecordOutcome {
    /// The action ran on the record, and its writes stay.
    Succeeded,
    /// The action didn't run on the record: its key is invalid or out of the user's reach, the
    /// action's `authorize` denied it, with the denial's message, its definition's `visible` hides
    /// it or `disabled` disables it, the record changed since the user selected it, or `handle`
    /// returned a [`Skip`].
    Rejected(Option<String>),
    /// The action failed on the record, whose writes rolled back: `handle` returned a [`Fail`], or
    /// another error.
    Failed(Option<String>),
    /// The action didn't get to the record, or rolled the record's writes back with the rest of an
    /// [`atomic`](ActionDefinition::atomic) run that failed on another, for the reason that failed it.
    NotAttempted(Option<String>),
}

impl RecordOutcome {
    /// The outcome without its reason, as the page and the test assertions name it.
    pub fn outcome(&self) -> schema::Outcome {
        match self {
            Self::Succeeded => schema::Outcome::Succeeded,
            Self::Rejected(_) => schema::Outcome::Rejected,
            Self::Failed(_) => schema::Outcome::Failed,
            Self::NotAttempted(_) => schema::Outcome::NotAttempted,
        }
    }

    /// Why the run rejected the record, failed on it or didn't attempt it, when it says.
    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Succeeded => None,
            Self::Rejected(reason) | Self::Failed(reason) | Self::NotAttempted(reason) => reason.as_deref(),
        }
    }

    fn of(ran: laravel::Result<bool>) -> Self {
        match ran {
            Ok(true) => Self::Succeeded,
            Ok(false) => Self::Rejected(None),
            Err(error) => match error.downcast_ref::<Skip>() {
                Some(Skip(reason)) => Self::Rejected(Some(reason.clone())),
                None => Self::Failed(reason_of(&error)),
            },
        }
    }
}

/// One selected record of a bulk action's run, and what the run did with it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BulkRecord {
    /// The record's route key, as the selection sent it.
    pub key: String,
    /// The record's title, when the run found the record.
    pub title: Option<String>,
    /// What the run did with it.
    pub outcome: RecordOutcome,
}

impl BulkRecord {
    pub(crate) fn to_schema(&self) -> schema::RecordOutcome {
        schema::RecordOutcome {
            key: self.key.clone(),
            title: self.title.clone(),
            outcome: self.outcome.outcome(),
            reason: self.outcome.reason().map(str::to_owned),
        }
    }
}

/// What a bulk action would take of a selection, found without running it: the records in the
/// user's reach that it shows, doesn't disable and authorizes. An assistant asks its user to approve
/// a run on those alone.
#[derive(Debug, Default)]
pub struct BulkCheck {
    pub(crate) keys: Vec<String>,
    pub(crate) refusal: Option<laravel::Error>,
}

impl BulkCheck {
    /// The check of the selected route keys `keys`, from what the action's authorization answers of
    /// each record that the run would find, by route key, or none for one that the action hides or
    /// disables.
    pub fn new(keys: &[String], mut accesses: HashMap<String, Option<Access>>) -> Self {
        let mut check = Self::default();
        for key in keys {
            match accesses.remove(key).flatten() {
                Some(access) if access.allowed() => check.keys.push(key.clone()),
                Some(access) if check.refusal.is_none() => check.refusal = access.authorize().err(),
                _ => {}
            }
        }
        check
    }
}

/// How a run of a bulk action went: one [`RecordOutcome`] for each selected route key, in the
/// order of the selection. The toast's counts and its grouped reasons derive from them.
#[derive(Debug, Default)]
pub struct BulkOutcome {
    records: Vec<BulkRecord>,
    pub(crate) result: Option<ActionResult>,
    pub(crate) titles: Titles,
}

/// The records of a bulk action's run that one outcome and one reason hold, as the toast groups them.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BulkReason {
    /// What the run did with the records.
    pub outcome: schema::Outcome,
    /// Why, when the run says.
    pub reason: Option<String>,
    /// How many records it holds.
    pub count: u64,
    /// The titles of those that the run found, in the order of the selection.
    pub titles: Vec<String>,
}

impl BulkReason {
    fn named<U: PanelUser>(&self, panel: &AnyPanel<U>) -> String {
        if self.titles.len() as u64 != self.count {
            return self.count.to_string();
        }
        let named = self
            .titles
            .iter()
            .take(NAMED_RECORDS)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        match self.titles.len().checked_sub(NAMED_RECORDS) {
            Some(more) if more > 0 => {
                panel.trans("bulk_actions.records_and_more", &[("records", &named), ("more", &more)])
            }
            _ => named,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Titles {
    pub(crate) success: Option<Label>,
    pub(crate) failure: Option<Label>,
}

impl Titles {
    pub(crate) fn is_empty(&self) -> bool {
        self.success.is_none() && self.failure.is_none()
    }
}

impl BulkOutcome {
    /// The outcome of a run on the selected route keys `keys`, before it runs on any: each is
    /// rejected until the run finds its record in the user's reach.
    pub fn new(keys: &[String]) -> Self {
        Self {
            records: keys
                .iter()
                .map(|key| BulkRecord {
                    key: key.clone(),
                    title: None,
                    outcome: RecordOutcome::Rejected(None),
                })
                .collect(),
            ..Self::default()
        }
    }

    // The titles come from the resource's `record_title`, which may read a field that a client is
    // kept from.
    pub(crate) fn without_titles(&mut self) {
        for record in &mut self.records {
            record.title = None;
        }
    }

    /// Each selected record, with what the run did with it, in the order of the selection.
    pub fn records(&self) -> &[BulkRecord] {
        &self.records
    }

    /// What the run did with the record whose route key is `key`, if it was selected.
    pub fn outcome(&self, key: &str) -> Option<&RecordOutcome> {
        self.records
            .iter()
            .find(|record| record.key == key)
            .map(|record| &record.outcome)
    }

    /// How many records were selected.
    pub fn total(&self) -> u64 {
        self.records.len() as u64
    }

    /// How many records the action ran on.
    pub fn succeeded(&self) -> u64 {
        self.count(schema::Outcome::Succeeded)
    }

    /// How many records the action failed on.
    pub fn failed(&self) -> u64 {
        self.count(schema::Outcome::Failed)
    }

    /// How many records the run didn't write: those it rejected, failed on or didn't attempt.
    pub fn unprocessed(&self) -> u64 {
        self.total() - self.succeeded()
    }

    pub(crate) fn succeeded_keys(&self) -> Vec<String> {
        self.records
            .iter()
            .filter(|record| record.outcome == RecordOutcome::Succeeded)
            .map(|record| record.key.clone())
            .collect()
    }

    fn count(&self, outcome: schema::Outcome) -> u64 {
        self.records
            .iter()
            .filter(|record| record.outcome.outcome() == outcome)
            .count() as u64
    }

    /// Sets what the run did with the record whose route key is `key`, titled `title`.
    pub fn set(&mut self, key: &str, title: Option<String>, outcome: RecordOutcome) {
        match self.records.iter_mut().find(|record| record.key == key) {
            Some(record) => {
                if title.is_some() {
                    record.title = title;
                }
                record.outcome = outcome;
            }
            None => self.records.push(BulkRecord {
                key: key.to_owned(),
                title,
                outcome,
            }),
        }
    }

    /// Counts the run of `handle` on the record whose route key is `key`: `Ok(true)` when the action
    /// ran on it, `Ok(false)` when it doesn't allow it, and an error, a [`Skip`] or a [`Fail`] with
    /// its reason, a client error as a failure for its message, or any other without a reason.
    pub fn record(&mut self, key: &str, title: Option<String>, ran: laravel::Result<bool>) {
        self.set(key, title, RecordOutcome::of(ran));
    }

    /// Counts a [`BulkCollectionAction`]'s run, whose `handle` ran on the records of `keys` together
    /// and gave `result`.
    pub fn collect(&mut self, keys: &[String], result: ActionResult) {
        for key in keys {
            self.set(key, None, RecordOutcome::Succeeded);
        }
        self.result = Some(result);
    }

    /// Counts a [`BulkCollectionAction`]'s run whose `handle` failed with `error` on the records of
    /// `keys`, which it rolled back: each failed, for `error`'s reason when it is a [`Fail`] or a
    /// client error, such as `abort_with(409, "..")`.
    pub(crate) fn fail_all(&mut self, keys: &[String], error: &laravel::Error) {
        let reason = reason_of(error);
        for key in keys {
            self.set(key, None, RecordOutcome::Failed(reason.clone()));
        }
    }

    /// Counts an [`atomic`](ActionDefinition::atomic) run that `error` rolled back: the record whose
    /// key is `failed`, which `error` came from, failed for its reason, and the run's other records
    /// of `keys`, those it ran on and those it didn't get to, weren't attempted, for that reason. The
    /// records it skipped stay rejected.
    pub(crate) fn roll_back(&mut self, keys: &[String], failed: Option<&str>, error: &laravel::Error) {
        let reason = reason_of(error);
        for key in keys {
            let outcome = match (Some(key.as_str()) == failed, self.outcome(key)) {
                (true, _) => RecordOutcome::Failed(reason.clone()),
                (false, Some(RecordOutcome::Rejected(_))) => continue,
                (false, _) => RecordOutcome::NotAttempted(reason.clone()),
            };
            self.set(key, None, outcome);
        }
    }

    /// The records that the run didn't write, grouped by outcome and reason, in the order the run
    /// first gave each: those it rejected, failed on and didn't attempt. A run can have a reason for
    /// each record, so past the first three reasons, the records of the others group by outcome alone.
    pub fn reasons(&self) -> Vec<BulkReason> {
        let mut reasons: Vec<BulkReason> = Vec::new();
        for record in &self.records {
            let outcome = record.outcome.outcome();
            if outcome == schema::Outcome::Succeeded {
                continue;
            }
            let find = |reason: Option<&str>| {
                reasons
                    .iter()
                    .position(|known| known.outcome == outcome && known.reason.as_deref() == reason)
            };
            let mut reason = record.outcome.reason();
            let mut index = find(reason);
            if index.is_none() && reasons.iter().filter(|known| known.reason.is_some()).count() == NAMED_REASONS {
                reason = None;
                index = find(None);
            }
            let index = index.unwrap_or_else(|| {
                reasons.push(BulkReason {
                    outcome,
                    reason: reason.map(str::to_owned),
                    count: 0,
                    titles: Vec::new(),
                });
                reasons.len() - 1
            });
            reasons[index].count += 1;
            reasons[index].titles.extend(record.title.clone());
        }
        reasons
    }

    /// Each record's outcome as the HTTP API answers with it.
    pub fn to_schema(&self) -> Vec<schema::RecordOutcome> {
        self.records.iter().map(BulkRecord::to_schema).collect()
    }

    pub(crate) fn summary<U: PanelUser>(&self, panel: &AnyPanel<U>, action: &str, label: &str) -> Notification {
        let (succeeded, unprocessed) = (self.succeeded(), self.unprocessed());
        let title = match unprocessed {
            0 => self.titles.success.as_ref(),
            _ => self.titles.failure.as_ref(),
        };
        let message = match (action == BuiltinActionName::Delete.as_str(), unprocessed) {
            _ if title.is_some() => title.map(Label::text).unwrap_or_default(),
            (true, 0) => panel.trans("bulk_actions.deleted", &[("deleted", &succeeded)]),
            (true, _) => panel.trans(
                "bulk_actions.deleted_and_skipped",
                &[("deleted", &succeeded), ("skipped", &unprocessed)],
            ),
            (false, 0) => panel.trans("bulk_actions.ran", &[("label", &label), ("count", &succeeded)]),
            (false, _) => panel.trans(
                "bulk_actions.ran_and_skipped",
                &[("label", &label), ("count", &succeeded), ("skipped", &unprocessed)],
            ),
        };
        let status = match (succeeded, unprocessed) {
            (_, 0) => Status::Success,
            (0, _) => Status::Danger,
            _ => Status::Warning,
        };
        let reasons: Vec<String> = self
            .reasons()
            .iter()
            .map(|group| {
                let records = group.named(panel);
                let key = match (group.outcome, group.reason.is_some()) {
                    (schema::Outcome::Failed, false) => "bulk_actions.failed",
                    (schema::Outcome::Failed, true) => "bulk_actions.failed_because",
                    (schema::Outcome::NotAttempted, false) => "bulk_actions.not_attempted",
                    (schema::Outcome::NotAttempted, true) => "bulk_actions.not_attempted_because",
                    (_, false) => "bulk_actions.skipped",
                    (_, true) => "bulk_actions.skipped_because",
                };
                // The message ends the sentence that a policy's denial is.
                let reason = group.reason.as_deref().unwrap_or_default();
                let reason = reason.strip_suffix('.').unwrap_or(reason);
                panel.trans(key, &[("records", &records), ("reason", &reason)])
            })
            .collect();
        let notification = Notification::new(message).status(status);
        if reasons.is_empty() {
            notification
        } else {
            notification.body(reasons.join(" "))
        }
    }
}

fn reason_of(error: &laravel::Error) -> Option<String> {
    match error.downcast_ref::<Fail>() {
        Some(Fail(reason)) => Some(reason.clone()),
        None => error
            .status()
            .is_client_error()
            .then(|| laravel::errors::public_message(error)),
    }
}

/// The actions of the resource `R` in its table's toolbar, in the order the toolbar shows them: bulk
/// actions, which run on the selected records and stay disabled until some are, groups of them in a
/// dropdown menu, and actions that run on no record. Those that [`in_panel`](Self::in_panel) adds
/// show in one panel only.
pub struct BulkActions<R: ModelResource> {
    spec: BulkActionsSpec<R::User>,
    resource: PhantomData<fn() -> R>,
}

/// The [`BulkActions`] of a resource as its panel shows and runs them, for the users `U`.
pub struct BulkActionsSpec<U> {
    entries: Vec<(Option<PanelKey>, BulkEntry<U>)>,
}

impl<R: ModelResource> From<BulkActions<R>> for BulkActionsSpec<R::User> {
    fn from(actions: BulkActions<R>) -> Self {
        actions.spec
    }
}

impl<U> std::fmt::Debug for BulkActionsSpec<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("BulkActionsSpec").finish_non_exhaustive()
    }
}

impl<U> Default for BulkActionsSpec<U> {
    fn default() -> Self {
        Self { entries: Vec::new() }
    }
}

impl<R: ModelResource> std::fmt::Debug for BulkActions<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("BulkActions").finish_non_exhaustive()
    }
}

enum BulkEntry<U> {
    Action(Box<BulkRecordAction<U>>),
    Group(Box<BulkActionGroupSpec<U>>),
    RecordLess(Box<RecordLessAction<U>>),
}

impl<U: Send + Sync + 'static> BulkEntry<U> {
    fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        match self {
            Self::RecordLess(action) => action.list_abilities(list),
            entry => {
                for action in entry.actions() {
                    list.record(
                        action.runner.ability(),
                        Some(Decider::Type(action.runner.action_type())),
                    );
                }
            }
        }
    }

    fn actions(&self) -> &[BulkRecordAction<U>] {
        match self {
            Self::Action(action) => std::slice::from_ref(&**action),
            Self::Group(group) => &group.actions[..],
            Self::RecordLess(_) => &[],
        }
    }

    fn ids(&self) -> Vec<(&str, &str)> {
        match self {
            Self::RecordLess(action) => vec![(action.name(), action.source())],
            entry => entry.actions().iter().map(BulkRecordAction::id).collect(),
        }
    }
}

impl<R: ModelResource> BulkActions<R> {
    /// No bulk actions.
    pub fn new() -> Self {
        Self {
            spec: BulkActionsSpec::default(),
            resource: PhantomData,
        }
    }

    /// Adds the bulk action `A`.
    ///
    /// # Panics
    ///
    /// When the resource has a bulk action of the same name, and when the action's modal can't be
    /// submitted, as [`Actions::add`](super::Actions::add) checks.
    #[track_caller]
    pub fn add<A>(mut self) -> Self
    where
        A: BulkActionOf<R, Model = R::Model, User = R::User>,
    {
        let action = BulkRecordAction::new::<A, R>();
        self.spec.add(None, BulkEntry::Action(Box::new(action)));
        self
    }

    /// Adds the bulk collection action `A`, whose `handle` runs once on every selected record that
    /// allows it.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does.
    #[track_caller]
    pub fn add_collection<A>(mut self) -> Self
    where
        A: BulkCollectionAction<Model = R::Model, User = R::User>,
    {
        let action = BulkRecordAction::new_collection::<A>();
        self.spec.add(None, BulkEntry::Action(Box::new(action)));
        self
    }

    /// Adds the resource action `A`, which runs on no record, beside the bulk actions.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does.
    #[track_caller]
    pub fn add_resource_action<A: ResourceAction<R>>(self) -> Self {
        self.add_record_less(RecordLessAction::resource::<A, R>())
    }

    /// Adds the export that the resource's `fn export` configures, as
    /// [`Actions::add_export`](super::Actions::add_export) does to a page's header.
    ///
    /// # Panics
    ///
    /// When the toolbar shows the export already.
    #[track_caller]
    pub fn add_export(self) -> Self {
        self.add_export_with(|definition| definition)
    }

    /// Adds the export as [`add_export`](Self::add_export) does, with its trigger and its dialog's words as `configure`
    /// changes them: `actions.add_export_with(|definition| definition.label("Download the list"))`.
    ///
    /// # Panics
    ///
    /// When the toolbar shows the export already.
    #[track_caller]
    pub fn add_export_with(self, configure: impl FnOnce(ActionDefinition<()>) -> ActionDefinition<()>) -> Self {
        self.add_record_less(RecordLessAction::builtin_with(BuiltinActionName::Export, configure))
    }

    /// Adds the import that the resource's `fn import` configures, as
    /// [`Actions::add_import`](super::Actions::add_import) does to a page's header.
    ///
    /// # Panics
    ///
    /// When the toolbar shows the import already.
    #[track_caller]
    pub fn add_import(self) -> Self {
        self.add_import_with(|definition| definition)
    }

    /// Adds the import as [`add_import`](Self::add_import) does, with its trigger and its dialog's words as `configure`
    /// changes them: `actions.add_import_with(|definition| definition.label("Add from a file"))`.
    ///
    /// # Panics
    ///
    /// When the toolbar shows the import already.
    #[track_caller]
    pub fn add_import_with(self, configure: impl FnOnce(ActionDefinition<()>) -> ActionDefinition<()>) -> Self {
        self.add_record_less(RecordLessAction::builtin_with(BuiltinActionName::Import, configure))
    }

    #[track_caller]
    fn add_record_less(mut self, action: RecordLessAction<R::User>) -> Self {
        self.spec.add(None, BulkEntry::RecordLess(Box::new(action)));
        self
    }

    /// Adds `group`, whose actions show in one dropdown menu.
    ///
    /// # Panics
    ///
    /// When the resource has a bulk action of the same name as one of the group's.
    #[track_caller]
    pub fn group(mut self, group: BulkActionGroup<R>) -> Self {
        self.spec.add(None, BulkEntry::Group(Box::new(group.spec)));
        self
    }

    /// Adds the actions that `actions` adds, to show and run in the panel `P` alone, as
    /// [`Actions::in_panel`](super::Actions::in_panel) does for a record's: another panel neither
    /// shows them nor runs them, and a run posted there is a `404`.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does, when an action of the same name shows in `P` already, and when
    /// `actions` adds an action for another panel with a nested `in_panel`.
    #[track_caller]
    pub fn in_panel<P: PanelId>(mut self, actions: impl FnOnce(Self) -> Self) -> Self {
        let panel = PanelKey::of::<P>();
        for (inner, entry) in actions(Self::new()).spec.entries {
            assert_same_panel(inner, panel);
            self.spec.add(Some(panel), entry);
        }
        self
    }

    /// The actions as the table's `toolbarActions`, with every field of their modals.
    pub fn to_schema(&self) -> Vec<schema::ActionItem> {
        self.spec.to_schema()
    }
}

impl<U: Send + Sync + 'static> BulkActionsSpec<U> {
    /// Lists in `list` each action's own `authorize`, in every panel.
    pub(crate) fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        for (_, entry) in &self.entries {
            entry.list_abilities(list);
        }
    }

    #[track_caller]
    fn add(&mut self, panel: Option<PanelKey>, entry: BulkEntry<U>) {
        let kind = match entry {
            BulkEntry::RecordLess(_) => "action",
            _ => "bulk action",
        };
        for id in entry.ids() {
            assert_new(kind, self.ids_in(panel), id);
        }
        self.entries.push((panel, entry));
    }

    fn ids_in(&self, panel: Option<PanelKey>) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .filter(move |(other, _)| overlaps(*other, panel))
            .flat_map(|(_, entry)| entry.ids())
    }

    fn shown(&self) -> impl Iterator<Item = &BulkEntry<U>> {
        self.entries
            .iter()
            .filter(|(panel, _)| shows_in(*panel))
            .map(|(_, entry)| entry)
    }

    /// The actions as the table's `toolbarActions`, with every field of their modals.
    pub fn to_schema(&self) -> Vec<schema::ActionItem> {
        self.shown()
            .map(|entry| match entry {
                BulkEntry::Action(action) => action.localized_schema().into(),
                BulkEntry::Group(group) => schema::ActionItem::Group(group.to_schema()),
                BulkEntry::RecordLess(action) => action.localized_schema().into(),
            })
            .collect()
    }

    /// The actions as `user` sees them, as [`Actions::schema_for`](super::Actions::schema_for) tells.
    pub async fn schema_for(&self, user: &U) -> laravel::Result<Vec<schema::ActionItem>> {
        Ok(self.to_schema_for(&self.access(user).await?))
    }

    /// What `user` may do in the modals of the actions, as [`Actions::access`](super::Actions::access)
    /// tells.
    pub async fn access(&self, user: &U) -> laravel::Result<ActionsAccess> {
        let mut modals = Vec::with_capacity(self.entries.len());
        for entry in self.shown() {
            if let BulkEntry::RecordLess(action) = entry {
                modals.push(action.access(user).await?);
            }
            for action in entry.actions() {
                modals.push(action.access(user).await?);
            }
        }
        Ok(ActionsAccess(modals))
    }

    /// The actions as one user sees them, by their `access`.
    pub fn to_schema_for(&self, access: &ActionsAccess) -> Vec<schema::ActionItem> {
        let mut modal = access.modals();
        self.shown()
            .map(|entry| match entry {
                BulkEntry::Action(action) => action.schema_with(modal()).into(),
                BulkEntry::Group(group) => {
                    let mut item = schema::ActionItem::Group(group.to_schema());
                    for (action, schema) in group.actions.iter().zip(item.actions_mut()) {
                        *schema = action.schema_with(modal());
                    }
                    item
                }
                BulkEntry::RecordLess(action) => action.schema_with(modal()).into(),
            })
            .collect()
    }

    /// The bulk action named `name`, in a group or not. An unknown name is a `404`.
    pub fn find(&self, name: &str) -> laravel::Result<&BulkRecordAction<U>> {
        self.actions()
            .find(|action| action.name() == name)
            .ok_or_else(|| laravel::abort(404))
    }

    pub(crate) fn names(&self) -> Vec<&str> {
        self.actions().map(BulkRecordAction::name).collect()
    }

    pub(crate) fn record_less_names(&self) -> Vec<&str> {
        self.record_less().map(RecordLessAction::name).collect()
    }

    /// The names of the bulk actions that `record` allows `user` to run on it.
    pub async fn allowed(&self, user: &U, record: &ErasedRecord<'_>) -> laravel::Result<Vec<String>> {
        let mut names = Vec::new();
        for action in self.actions() {
            if action.allows(user, record).await? {
                names.push(action.name().to_owned());
            }
        }
        Ok(names)
    }

    /// The names of the toolbar's bulk actions that run on the records as the list showed them (see
    /// [`ActionDefinition::requires_version`]), so that the list carries the version of each row that allows one.
    pub fn versioned(&self) -> Vec<String> {
        self.actions()
            .filter(|action| action.requires_version())
            .map(|action| action.name().to_owned())
            .collect()
    }

    /// What each action of the toolbar that runs on no record is for `user`, by name: those that the
    /// user may not run are left out.
    pub async fn record_less_states(&self, user: &U) -> laravel::Result<BTreeMap<String, schema::RecordActionState>> {
        record_less_states(self.record_less(), user).await
    }

    /// The badges that the toolbar's actions that run on no record read for `user`, of those that
    /// `states` holds, as [`Actions::badges`](super::Actions::badges) gives a header's.
    pub fn badges(&self, user: &U, states: &BTreeMap<String, schema::RecordActionState>) -> ActionBadges
    where
        U: Clone,
    {
        ActionBadges::of(self.record_less(), user, states)
    }

    /// Whether one of the toolbar's actions that run on no record reads a badge for the user.
    pub fn has_count_badges(&self) -> bool {
        self.record_less().any(RecordLessAction::has_count_badge)
    }

    /// The action of the toolbar named `name` that runs on no record and on the server. Any other
    /// name is a `404`.
    pub fn find_record_less(&self, name: &str) -> laravel::Result<&RecordLessAction<U>> {
        find_record_less(self.record_less(), name)
    }

    /// The forms of the actions' modals, by the action's name.
    pub fn modal_forms(&self) -> Vec<(&str, &FormSpec)> {
        let bulk = self
            .actions()
            .filter_map(|action| Some((action.name(), action.form.as_ref()?)));
        let record_less = self
            .record_less()
            .filter_map(|action| Some((action.name(), action.form()?)));
        bulk.chain(record_less).collect()
    }

    /// Whether the toolbar shows the built-in action `name`, such as the export.
    pub fn has_builtin(&self, name: BuiltinActionName) -> bool {
        self.shown()
            .flat_map(BulkEntry::ids)
            .any(|(action, _)| action == name.as_str())
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn declared_inputs(&self) -> impl Iterator<Item = (&str, Schema)> {
        self.actions().map(|action| (action.name(), action.declared_input()))
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn record_less_inputs(&self) -> impl Iterator<Item = (&str, Schema)> {
        self.record_less()
            .filter_map(|action| Some((action.name(), action.declared_input()?)))
    }

    fn actions(&self) -> impl Iterator<Item = &BulkRecordAction<U>> {
        self.shown().flat_map(BulkEntry::actions)
    }

    fn record_less(&self) -> impl Iterator<Item = &RecordLessAction<U>> {
        self.shown().filter_map(|entry| match entry {
            BulkEntry::RecordLess(action) => Some(&**action),
            _ => None,
        })
    }
}

/// Bulk actions shown together in one dropdown menu of the table's selection, whose trigger is a
/// "Bulk actions" button unless its [`label`](Self::label), [`icon`](Self::icon) or view says
/// otherwise.
///
/// ```ignore
/// actions.group(BulkActionGroup::new().add::<PublishSelected>().add::<DeleteBulkAction>())
/// ```
pub struct BulkActionGroup<R: ModelResource> {
    spec: BulkActionGroupSpec<R::User>,
    resource: PhantomData<fn() -> R>,
}

struct BulkActionGroupSpec<U> {
    trigger: Trigger,
    actions: Vec<BulkRecordAction<U>>,
}

impl<R: ModelResource> std::fmt::Debug for BulkActionGroup<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("BulkActionGroup").finish_non_exhaustive()
    }
}

impl<R: ModelResource> BulkActionGroup<R> {
    /// A group with no actions.
    pub fn new() -> Self {
        Self {
            spec: BulkActionGroupSpec {
                trigger: Trigger::default(),
                actions: Vec::new(),
            },
            resource: PhantomData,
        }
    }

    trigger_methods!(spec.trigger);

    trigger_style_methods!(spec.trigger);

    /// Adds the bulk action `A` to the menu.
    ///
    /// # Panics
    ///
    /// As [`BulkActions::add`] does.
    #[track_caller]
    pub fn add<A>(mut self) -> Self
    where
        A: BulkActionOf<R, Model = R::Model, User = R::User>,
    {
        self.spec.add(BulkRecordAction::new::<A, R>());
        self
    }

    /// Adds the bulk collection action `A` to the menu.
    ///
    /// # Panics
    ///
    /// As [`BulkActions::add`] does.
    #[track_caller]
    pub fn add_collection<A>(mut self) -> Self
    where
        A: BulkCollectionAction<Model = R::Model, User = R::User>,
    {
        self.spec.add(BulkRecordAction::new_collection::<A>());
        self
    }
}

impl<U: Send + Sync + 'static> BulkActionGroupSpec<U> {
    #[track_caller]
    fn add(&mut self, action: BulkRecordAction<U>) {
        assert_new(
            "bulk action",
            self.actions.iter().map(BulkRecordAction::id),
            action.id(),
        );
        self.actions.push(action);
    }

    fn to_schema(&self) -> schema::ActionGroup {
        schema::ActionGroup {
            group: self
                .actions
                .iter()
                .map(|action| action.localized_schema().into())
                .collect(),
            ..self.trigger.to_group()
        }
    }
}

impl<R: ModelResource> Default for BulkActionGroup<R> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: ModelResource> Default for BulkActions<R> {
    fn default() -> Self {
        Self::new()
    }
}

/// A bulk action that [`BulkActions::add`] or [`BulkActions::add_collection`] registered, with its
/// type erased.
pub struct BulkRecordAction<U> {
    schema: schema::Action,
    source: &'static str,
    words: Words,
    visible: Option<RecordFn<bool>>,
    disabled: Option<RecordFn<bool>>,
    rate_limit: Option<RateLimit>,
    atomic: bool,
    all_records: bool,
    titles: Titles,
    requires_version: bool,
    undoable: bool,
    queued: bool,
    run: super::queued::RunOptions,
    without_database_transactions: bool,
    destructive: bool,
    answers: Answers,
    form: Option<FormSpec>,
    runner: Box<dyn BulkRunner<U>>,
}

impl<U> std::fmt::Debug for BulkRecordAction<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BulkRecordAction")
            .field("atomic", &self.atomic)
            .field("all_records", &self.all_records)
            .field("requires_version", &self.requires_version)
            .field("undoable", &self.undoable)
            .field("queued", &self.queued)
            .field("without_database_transactions", &self.without_database_transactions)
            .field("destructive", &self.destructive)
            .field("answers", &self.answers)
            .finish_non_exhaustive()
    }
}

impl<U: Send + Sync + 'static> BulkRecordAction<U> {
    #[track_caller]
    fn new<A: BulkActionOf<R, User = U>, R: 'static>() -> Self {
        assert_not_builtin(TypeId::of::<A>(), A::NAME);
        let definition = A::definition(ActionDefinition::new()).spec;
        assert!(
            !definition.downloads && !definition.reveals,
            "the bulk action `{}` runs on each record by itself, so it downloads no file and reveals no value: \
             implement `BulkCollectionAction`, which answers once for the selection",
            A::NAME,
        );
        Self::defined(
            A::NAME,
            type_name::<A>(),
            definition,
            Box::new(Typed::<A, R>(PhantomData)),
        )
    }

    #[track_caller]
    fn new_collection<A: BulkCollectionAction<User = U>>() -> Self {
        assert_not_builtin(TypeId::of::<A>(), A::NAME);
        let definition = A::definition(ActionDefinition::new()).spec;
        assert!(
            !definition.atomic,
            "the bulk collection action `{}` is atomic already: its `handle` runs once, in one transaction",
            A::NAME,
        );
        let runner = Box::new(Collected::<A>(PhantomData));
        Self {
            all_records: true,
            ..Self::defined(A::NAME, type_name::<A>(), definition, runner)
        }
    }

    #[track_caller]
    fn defined(name: &str, source: &'static str, definition: ActionSpec, runner: Box<dyn BulkRunner<U>>) -> Self {
        check_modal(name, definition.form.as_ref());
        assert_no_uploads(name, definition.form.as_ref(), "bulk actions");
        let schema = definition.to_schema(name);
        assert!(
            !definition.replica.is_set(),
            "the bulk action `{name}` runs on the selected records: only a record action makes a copy",
        );
        assert!(
            !(definition.downloads && definition.undoable),
            "the bulk action `{name}` downloads a file, which changes no record's values to undo",
        );
        assert_queueable(name, &definition);
        assert_own_transaction(name, &definition, false);
        Self {
            schema,
            source,
            words: definition.words(),
            answers: definition.answers(),
            visible: definition.visible,
            disabled: definition.disabled,
            rate_limit: definition.rate_limit,
            atomic: definition.atomic,
            all_records: false,
            titles: definition.titles,
            requires_version: definition.requires_version,
            undoable: definition.undoable,
            queued: definition.queued,
            run: definition.run.clone(),
            without_database_transactions: definition.without_database_transactions,
            destructive: definition.destructive,
            form: definition.form,
            runner,
        }
    }

    /// The action's wire name, such as `publish-selected`.
    pub fn name(&self) -> &str {
        &self.schema.name
    }

    fn id(&self) -> (&str, &str) {
        (&self.schema.name, self.source)
    }

    pub(crate) fn localized_schema(&self) -> schema::Action {
        definition::localized(self.schema.clone(), &self.words)
    }

    pub(crate) fn form(&self) -> laravel::Result<&FormSpec> {
        self.form.as_ref().ok_or_else(|| laravel::abort(404))
    }

    async fn access(&self, user: &U) -> laravel::Result<ModalAccess> {
        ModalAccess::of(self.form.as_ref(), user).await
    }

    /// Its schema as `user` sees it, with the modal's fields that they may change.
    pub(crate) async fn schema_for(&self, user: &U) -> laravel::Result<schema::Action> {
        Ok(self.schema_with(&self.access(user).await?))
    }

    fn schema_with(&self, access: &ModalAccess) -> schema::Action {
        let mut schema = self.localized_schema();
        access.apply(&mut schema, self.form.as_ref());
        schema
    }

    /// Whether a run carries each selected row's version (see
    /// [`ActionDefinition::requires_version`]).
    pub fn requires_version(&self) -> bool {
        self.requires_version
    }

    /// Whether the action destroys or unlinks the records it runs on (see
    /// [`ActionDefinition::destructive`]).
    pub(crate) fn is_destructive(&self) -> bool {
        self.destructive
    }

    /// Whether a run offers to put back the fields that it changed (see [`ActionDefinition::undoable`]).
    pub(crate) fn is_undoable(&self) -> bool {
        self.undoable
    }

    /// The JSON Schema 2020-12 of the input that a run by `user` takes: the modal's fields that
    /// `user` may change (see [`Form::json_schema`](crate::form::Form::json_schema)), or the
    /// action's input's own without a modal (see [`Input::json_schema`]).
    ///
    /// # Errors
    ///
    /// When a field's policy method fails.
    pub async fn input_json_schema(&self, user: &U) -> laravel::Result<Schema> {
        input_json_schema(self.form.as_ref(), user, || self.runner.json_schema()).await
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn declared_input(&self) -> Schema {
        super::run::declared_input(self.form.as_ref(), || self.runner.json_schema())
    }

    /// Whether the action answers with a file (see [`ActionDefinition::downloads`]).
    pub(crate) fn is_download(&self) -> bool {
        self.answers.downloads
    }

    pub(crate) fn reveals(&self) -> bool {
        self.answers.reveals
    }

    /// Whether the action runs on the queue (see [`ActionDefinition::queued`]).
    pub(crate) fn is_queued(&self) -> bool {
        self.queued
    }

    // Whether a run only tells which records its file would take, and leaves it to its link.
    pub(crate) fn waits_for_link(&self) -> bool {
        self.answers.downloads && !self.queued && !makes_file(self.answers.openable)
    }

    /// Whether the action is a [`BulkCollectionAction`], whose `handle` takes every allowed record at
    /// once.
    pub(crate) fn is_all_records(&self) -> bool {
        self.all_records
    }

    /// `input` as a run that waits for its job or its download's link keeps it.
    pub(crate) fn kept(&self, input: Map<String, Value>) -> Map<String, Value> {
        blank_passwords(self.form.as_ref(), input)
    }

    /// `run`, a queued run of the action, planned for it: in chunks of a hundred keys, one job
    /// each, or for a [`BulkCollectionAction`] and an [`atomic`](ActionDefinition::atomic) action,
    /// which take the whole selection in one transaction, in one job, with the titles of its
    /// notification.
    pub fn plan(&self, run: QueuedRun) -> QueuedRun {
        let chunk = if self.is_all_records() || self.atomic {
            usize::MAX
        } else {
            BULK_CHUNK
        };
        run.with_input(|input| self.kept(input))
            .planned(chunk, self.titles.success.as_ref(), self.titles.failure.as_ref())
            .options(self.run.clone())
    }

    /// Whether `user` may run the action on `record`: its `visible` closure shows it, its
    /// `disabled` closure doesn't disable it, and `authorize` allows it.
    pub async fn allows(&self, user: &U, record: &ErasedRecord<'_>) -> laravel::Result<bool> {
        Ok(self.is_offered(record) && self.runner.authorize(user, record).await?.allowed())
    }

    // What `authorize` answers alone, whether or not the record shows the action.
    pub(crate) async fn is_authorized(&self, user: &U, record: &ErasedRecord<'_>) -> laravel::Result<bool> {
        Ok(self.runner.authorize(user, record).await?.allowed())
    }

    /// Why `user` may not run the action on `record`, as its outcome: rejected when its `visible`
    /// closure hides it or its `disabled` closure disables it, or with the denial's message when
    /// `authorize` denies it. None when the user may run it.
    pub(crate) async fn rejection(
        &self,
        user: &U,
        record: &ErasedRecord<'_>,
    ) -> laravel::Result<Option<RecordOutcome>> {
        if !self.is_offered(record) {
            return Ok(Some(RecordOutcome::Rejected(None)));
        }
        let access = self.runner.authorize(user, record).await?;
        if access.allowed() {
            return Ok(None);
        }
        // A policy that returned `false`, or denied with a status rather than words, gives no reason.
        let reason = (access != Access::from(false))
            .then(|| access.authorize().err())
            .flatten()
            .filter(|denial| denial.status().as_u16() == 403)
            .map(|denial| denial.to_string());
        Ok(Some(RecordOutcome::Rejected(reason)))
    }

    /// What `authorize` answers for `user` on `record`, or none when its `visible` closure hides it or
    /// its `disabled` closure disables it.
    pub(crate) async fn record_access(&self, user: &U, record: &ErasedRecord<'_>) -> laravel::Result<Option<Access>> {
        if !self.is_offered(record) {
            return Ok(None);
        }
        Ok(Some(self.runner.authorize(user, record).await?))
    }

    fn is_offered(&self, record: &ErasedRecord<'_>) -> bool {
        self.visible.as_ref().is_none_or(|visible| visible.call(record))
            && !self.disabled.as_ref().is_some_and(|disabled| disabled.call(record))
    }

    /// The run of the action by `user`, once `input` passes the action's modal, for every record that
    /// it then runs on.
    pub(crate) async fn prepare<'a>(&'a self, user: &'a U, input: RunInput) -> laravel::Result<BulkRun<'a, U>> {
        if self.undoable {
            super::undo::collect();
        }
        let values = validated(self.form.as_ref(), user, input).await?;
        Ok(BulkRun {
            action: self,
            user,
            handler: self.runner.decode(values)?,
            versions: BTreeMap::new(),
        })
    }
}

impl<U: PanelUser> BulkRecordAction<U> {
    /// Counts a run by `user` on the selected records of the resource `slug`, whichever they are,
    /// against the action's [`rate_limit`](ActionDefinition::rate_limit). A run over it is a `429`.
    /// A queued action counts the request that queues it, rather than its jobs. A run that
    /// [requires a password confirmation](ActionDefinition::requires_password_confirmation) the user
    /// hasn't given recently is a `423`.
    pub(crate) async fn throttle(&self, user: &U, slug: &str, check: Option<&Precognition>) -> laravel::Result<()> {
        crate::accounts::confirmation::require::<U>(&self.schema, None, check).await?;
        // The run of a download's link counts, which makes the file.
        if self.waits_for_link() || (self.queued && super::queued::is_running()) {
            return Ok(());
        }
        throttle(
            self.rate_limit.as_ref(),
            user,
            &format!("{slug}|{}", self.name()),
            check,
        )
        .await
    }
}

// A run of a bulk action by a user, with its validated input, which `BulkRecordAction::prepare` starts.
pub(crate) struct BulkRun<'a, U> {
    action: &'a BulkRecordAction<U>,
    pub(crate) user: &'a U,
    handler: BulkHandler<U>,
    versions: BTreeMap<String, ExpectedVersion>,
}

impl<U> std::fmt::Debug for BulkRun<'_, U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("BulkRun").finish_non_exhaustive()
    }
}

impl<U: Send + Sync + 'static> BulkRun<'_, U> {
    /// The action's wire name.
    pub fn name(&self) -> &str {
        self.action.name()
    }

    /// Whether the run writes every record or none, in one transaction (see
    /// [`ActionDefinition::atomic`]).
    pub fn is_atomic(&self) -> bool {
        self.action.atomic
    }

    pub(crate) fn leaves_transactions(&self) -> bool {
        self.action.without_database_transactions
    }

    /// The run with `versions`, which it is for, by route key, and which an action that requires them
    /// compares with each locked record's.
    pub fn versions(mut self, versions: BTreeMap<String, ExpectedVersion>) -> Self {
        self.versions = versions;
        self
    }

    /// Whether the action compares each record's version with the one the list showed.
    pub fn requires_version(&self) -> bool {
        self.action.requires_version
    }

    /// The version that the run is for of the record whose route key is `key`.
    pub(crate) fn expected_version(&self, key: &str) -> &ExpectedVersion {
        self.versions.get(key).unwrap_or(&ExpectedVersion::Missing)
    }

    /// Whether the record whose route key is `key`, whose version is `current`, changed since the
    /// user selected it, for an action that requires versions: the run is for another version of it, or
    /// names none. A resource that checks no versions has no `current`.
    pub fn is_stale(&self, key: &str, current: Option<&Value>) -> bool {
        self.action.requires_version && current.is_some_and(|current| !self.expected_version(key).allows(current))
    }

    /// The outcome of the run on the selected route keys `keys`, before it runs on any, with the
    /// action's toast titles.
    pub fn outcome(&self, keys: &[String]) -> BulkOutcome {
        BulkOutcome {
            titles: self.action.titles.clone(),
            ..BulkOutcome::new(keys)
        }
    }

    /// Whether the run takes the allowed records together, as a [`BulkCollectionAction`]'s does.
    pub fn is_all_records(&self) -> bool {
        self.action.is_all_records()
    }

    pub(crate) fn is_download(&self) -> bool {
        self.action.answers.downloads
    }

    pub(crate) fn waits_for_link(&self) -> bool {
        self.action.waits_for_link()
    }

    pub(crate) fn action(&self) -> &BulkRecordAction<U> {
        self.action
    }

    /// Why the user may not run the action on `record`, as its outcome, or none.
    pub async fn rejection(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<RecordOutcome>> {
        self.action.rejection(self.user, record).await
    }

    /// Runs the action on `record`.
    pub fn run<'a>(&'a self, record: &'a mut ErasedRecord<'static>) -> BoxFuture<'a, ()> {
        match &self.handler {
            BulkHandler::Each(handler) => handler.run(self.user, record),
            BulkHandler::Together(_) => failed(self.misrun("one of them")),
        }
    }

    /// Runs the action once on `records` together.
    pub fn run_all<'a>(&'a self, records: &'a mut Vec<ErasedRecord<'static>>) -> BoxFuture<'a, ActionResult> {
        match &self.handler {
            BulkHandler::Each(_) => failed(self.misrun("the records together")),
            BulkHandler::Together(handler) => Box::pin(async move {
                let result = handler.run(self.user, records).await?;
                result.declared(self.action.answers)
            }),
        }
    }

    fn misrun(&self, on: &str) -> laravel::Error {
        laravel::Error::msg(format!("the bulk action `{}` doesn't run on {on}", self.name()))
    }
}

impl<U: PanelUser> BulkRun<'_, U> {
    /// Skips the record whose route key is `key`, whose version is `current`, when it changed since
    /// the user selected it (see [`is_stale`](Self::is_stale)): a [`Skip`] that rejects it as
    /// "changed since you selected it", before the action runs on it.
    pub async fn check_version(&self, key: &str, current: Option<&Value>) -> laravel::Result<()> {
        if !self.is_stale(key, current) {
            return Ok(());
        }
        let panel = crate::panel::current::<U>().await?;
        Err(Skip(panel.trans("bulk_actions.changed_since_selected", &[])).into())
    }
}

// What a bulk action's type does, on the records that the engine reads.
trait BulkRunner<U>: Send + Sync {
    // The action's own `authorize`, which `authorize` asks the panel's hooks about first.
    fn ability(&self) -> Option<PolicyAbility>;

    fn action_type(&self) -> TypeId;

    fn authorize<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'_>) -> BoxFuture<'a, Access>;

    fn decode(&self, values: Map<String, Value>) -> laravel::Result<BulkHandler<U>>;

    fn json_schema(&self) -> Schema;
}

// A bulk action with its decoded input: one that runs on each record, or on the allowed ones together.
enum BulkHandler<U> {
    Each(Box<dyn RunsOnEach<U>>),
    Together(Box<dyn RunsTogether<U>>),
}

trait RunsOnEach<U>: Send + Sync {
    fn run<'a>(&'a self, user: &'a U, record: &'a mut ErasedRecord<'static>) -> BoxFuture<'a, ()>;
}

trait RunsTogether<U>: Send + Sync {
    fn run<'a>(&'a self, user: &'a U, records: &'a mut Vec<ErasedRecord<'static>>) -> BoxFuture<'a, ActionResult>;
}

struct Typed<A, R>(PhantomData<fn() -> (A, R)>);

impl<A: BulkActionOf<R>, R: 'static> BulkRunner<A::User> for Typed<A, R> {
    fn ability(&self) -> Option<PolicyAbility> {
        own_ability::<A>(true)
    }

    fn action_type(&self) -> TypeId {
        TypeId::of::<A>()
    }

    fn authorize<'a>(&'a self, user: &'a A::User, record: &'a ErasedRecord<'_>) -> BoxFuture<'a, Access> {
        match record.downcast_ref() {
            Ok(record) => hooked(self.ability(), Some(user), Box::pin(A::authorize(user, record))),
            Err(error) => failed(error),
        }
    }

    fn decode(&self, values: Map<String, Value>) -> laravel::Result<BulkHandler<A::User>> {
        let input = A::Input::decode(values)?;
        Ok(BulkHandler::Each(Box::new(Each::<A, R> { input })))
    }

    fn json_schema(&self) -> Schema {
        A::Input::json_schema()
    }
}

struct Each<A: BulkActionOf<R>, R: 'static> {
    input: A::Input,
}

impl<A: BulkActionOf<R>, R: 'static> RunsOnEach<A::User> for Each<A, R> {
    fn run<'a>(&'a self, user: &'a A::User, record: &'a mut ErasedRecord<'static>) -> BoxFuture<'a, ()> {
        match record.downcast_mut() {
            Ok(record) => Box::pin(A::handle(record, user, &self.input)),
            Err(error) => failed(error),
        }
    }
}

struct Collected<A>(PhantomData<fn() -> A>);

impl<A: BulkCollectionAction> BulkRunner<A::User> for Collected<A> {
    fn ability(&self) -> Option<PolicyAbility> {
        own_ability::<A>(true)
    }

    fn action_type(&self) -> TypeId {
        TypeId::of::<A>()
    }

    fn authorize<'a>(&'a self, user: &'a A::User, record: &'a ErasedRecord<'_>) -> BoxFuture<'a, Access> {
        match record.downcast_ref() {
            Ok(record) => hooked(self.ability(), Some(user), Box::pin(A::authorize(user, record))),
            Err(error) => failed(error),
        }
    }

    fn decode(&self, values: Map<String, Value>) -> laravel::Result<BulkHandler<A::User>> {
        let input = A::Input::decode(values)?;
        Ok(BulkHandler::Together(Box::new(Together::<A> { input })))
    }

    fn json_schema(&self) -> Schema {
        A::Input::json_schema()
    }
}

struct Together<A: BulkCollectionAction> {
    input: A::Input,
}

impl<A: BulkCollectionAction> RunsTogether<A::User> for Together<A> {
    fn run<'a>(
        &'a self,
        user: &'a A::User,
        records: &'a mut Vec<ErasedRecord<'static>>,
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(async move {
            let resource = records
                .first()
                .map(|record| record.resource().to_owned())
                .unwrap_or_default();
            let mut typed = std::mem::take(records)
                .into_iter()
                .map(ErasedRecord::downcast)
                .collect::<laravel::Result<Vec<A::Model>>>()?;
            let ran = A::handle(&mut typed, user, &self.input).await;
            records.extend(
                typed
                    .into_iter()
                    .map(|record| ErasedRecord::owned(resource.as_str(), record)),
            );
            ran
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("APP_DEBUG", "false")
            .create()
    }

    #[laravel::test(app = application)]
    async fn a_check_takes_the_allowed_records_in_the_selection_s_order_and_the_first_refusal(
        _app: laravel::Application,
    ) {
        let accesses = HashMap::from([
            ("4".to_owned(), Some(Access::allow())),
            ("3".to_owned(), Some(Access::deny("Only moderators moderate comments."))),
            ("2".to_owned(), None),
            ("1".to_owned(), Some(Access::allow())),
            ("5".to_owned(), Some(Access::deny("Not this one."))),
        ]);
        let check = BulkCheck::new(&keys(6), accesses);
        assert_eq!(check.keys, ["1", "4"]);
        let refusal = check.refusal.expect("a refusal");
        assert_eq!(refusal.status().as_u16(), 403);
        assert_eq!(
            laravel::errors::public_message(&refusal),
            "Only moderators moderate comments."
        );
    }

    #[test]
    fn a_selection_keeps_its_order_without_repeats() {
        let keys = ["99", "100", "7", "99", "100"].map(String::from);
        assert_eq!(distinct(&keys), ["99", "100", "7"]);
    }

    fn keys(count: usize) -> Vec<String> {
        (1..=count).map(|key| key.to_string()).collect()
    }

    fn title(key: &str) -> Option<String> {
        Some(format!("Post {key}"))
    }

    #[test]
    fn an_outcome_holds_each_selected_key_once_and_groups_the_reasons() {
        let mut outcome = BulkOutcome::new(&keys(7));
        outcome.record("1", title("1"), Ok(true));
        outcome.record("2", title("2"), Ok(false));
        outcome.record("3", title("3"), Err(Skip("not ready".into()).into()));
        outcome.record("4", title("4"), Err(Skip("not ready".into()).into()));
        outcome.record("5", title("5"), Err(Fail("refused by the mail server".into()).into()));
        outcome.record("6", title("6"), Err(laravel::Error::msg("connection reset")));
        // The seventh key found no record, so the run never got to it.
        assert_eq!(outcome.records().len(), 7);
        assert_eq!(
            (outcome.succeeded(), outcome.failed(), outcome.unprocessed()),
            (1, 2, 6)
        );
        assert_eq!(
            outcome.outcome("3"),
            Some(&RecordOutcome::Rejected(Some("not ready".into())))
        );
        assert_eq!(outcome.outcome("7"), Some(&RecordOutcome::Rejected(None)));
        assert_eq!(
            outcome.reasons(),
            [
                BulkReason {
                    outcome: schema::Outcome::Rejected,
                    reason: None,
                    count: 2,
                    titles: vec!["Post 2".into()],
                },
                BulkReason {
                    outcome: schema::Outcome::Rejected,
                    reason: Some("not ready".into()),
                    count: 2,
                    titles: vec!["Post 3".into(), "Post 4".into()],
                },
                BulkReason {
                    outcome: schema::Outcome::Failed,
                    reason: Some("refused by the mail server".into()),
                    count: 1,
                    titles: vec!["Post 5".into()],
                },
                BulkReason {
                    outcome: schema::Outcome::Failed,
                    reason: None,
                    count: 1,
                    titles: vec!["Post 6".into()],
                },
            ]
        );
    }

    #[test]
    fn the_records_past_the_third_reason_group_by_outcome() {
        let mut outcome = BulkOutcome::new(&keys(6));
        for key in ["1", "2", "3", "4", "5"] {
            outcome.record(key, title(key), Err(Skip(format!("order {key} has shipped")).into()));
        }
        outcome.record("6", title("6"), Err(Skip("order 1 has shipped".into()).into()));
        let groups: Vec<_> = outcome
            .reasons()
            .into_iter()
            .map(|group| (group.reason, group.titles.join(" ")))
            .collect();
        assert_eq!(
            groups,
            [
                (Some("order 1 has shipped".to_owned()), "Post 1 Post 6".to_owned()),
                (Some("order 2 has shipped".to_owned()), "Post 2".to_owned()),
                (Some("order 3 has shipped".to_owned()), "Post 3".to_owned()),
                (None, "Post 4 Post 5".to_owned()),
            ]
        );
    }

    #[test]
    fn a_rolled_back_run_fails_its_record_and_leaves_the_others_not_attempted() {
        let mut outcome = BulkOutcome::new(&keys(5));
        for key in ["1", "2", "3", "4"] {
            outcome.set(key, title(key), RecordOutcome::NotAttempted(None));
        }
        outcome.record("1", None, Ok(true));
        outcome.record("2", None, Err(Skip("not ready".into()).into()));
        outcome.roll_back(&keys(4), Some("3"), &Fail("the feed is down".into()).into());
        let reason = Some(String::from("the feed is down"));
        assert_eq!(outcome.outcome("1"), Some(&RecordOutcome::NotAttempted(reason.clone())));
        assert_eq!(
            outcome.outcome("2"),
            Some(&RecordOutcome::Rejected(Some("not ready".into())))
        );
        assert_eq!(outcome.outcome("3"), Some(&RecordOutcome::Failed(reason.clone())));
        assert_eq!(outcome.outcome("4"), Some(&RecordOutcome::NotAttempted(reason)));
        assert_eq!(outcome.outcome("5"), Some(&RecordOutcome::Rejected(None)));
        assert_eq!(outcome.records()[0].title.as_deref(), Some("Post 1"));
        assert_eq!((outcome.succeeded(), outcome.failed()), (0, 1));

        let mut unexplained = BulkOutcome::new(&keys(2));
        for key in keys(2) {
            unexplained.set(&key, None, RecordOutcome::NotAttempted(None));
        }
        unexplained.roll_back(&keys(2), Some("1"), &laravel::Error::msg("a deadlock"));
        assert_eq!(unexplained.outcome("1"), Some(&RecordOutcome::Failed(None)));
        assert_eq!(unexplained.outcome("2"), Some(&RecordOutcome::NotAttempted(None)));
    }

    #[test]
    fn the_api_receives_each_record_with_its_outcome_and_reason() {
        let mut outcome = BulkOutcome::new(&keys(2));
        outcome.record("1", title("1"), Ok(true));
        outcome.record(
            "2",
            title("2"),
            Err(Skip("changed since you selected it".into()).into()),
        );
        assert_eq!(
            outcome.to_schema(),
            [
                schema::RecordOutcome {
                    key: "1".into(),
                    title: title("1"),
                    outcome: schema::Outcome::Succeeded,
                    reason: None,
                },
                schema::RecordOutcome {
                    key: "2".into(),
                    title: title("2"),
                    outcome: schema::Outcome::Rejected,
                    reason: Some("changed since you selected it".into()),
                },
            ]
        );
    }
}
