use std::collections::BTreeMap;

use laravel::queue::BatchId;
use serde_json::{Map, Value};

use super::{DeclaredResource, ResourceActions};
use crate::action::actions::ActionsSpec;
use crate::action::{ActionResult, QueuedRun, Relationships};
use crate::form::{FileRules, Operation};
use crate::macro_support::{
    ActionRun, BulkOutcome, FormRecord, RowAnswers, Selected, Trace, run_action, run_bulk, run_related_action,
};
use crate::notification::NotificationAction;
use crate::relation_manager::needs_update;
use crate::resource::engine::finders::find;
use crate::resource::writes::database_transactions;
use crate::resource::{BoxFuture, ErasedRecord, RecordAbility};
use crate::{PanelUser, Resource, schema};

impl<U: PanelUser> DeclaredResource<'_, U> {
    // The actions of a record's pages and rows, among which `name` is.
    fn record_actions_of(&self, name: &str) -> laravel::Result<&ActionsSpec<U>> {
        let parts = &self.parts;
        [&parts.record_actions, &parts.edit_actions, &parts.view_actions]
            .into_iter()
            .find(|actions| actions.find(name).is_ok())
            .ok_or_else(|| laravel::abort(404))
    }

    async fn database_transactions(&self) -> bool {
        database_transactions::<U>(self.parts.writes.database_transactions).await
    }

    /// What a row of the list answers of `record` for `user`, or a guest: what the policy lets them do, and the
    /// states of its actions, at `version`. A relation manager's row offers no action that updates a record whose
    /// related resource refuses the update.
    pub async fn row_answers(
        &self,
        user: Option<&U>,
        record: &ErasedRecord<'_>,
        version: Option<&Value>,
    ) -> laravel::Result<RowAnswers> {
        let mut row = RowAnswers::default();
        // A guest runs no action.
        if let Some(user) = user {
            let parts = &self.parts;
            let mut actions = parts.record_actions.states(user, record).await?;
            let mut allowed = parts.toolbar_actions.allowed(user, record).await?;
            if self.related_resource().is_some()
                && !self.allows(Some(user), record, RecordAbility::Update).await?.allowed()
            {
                actions.retain(|name, _| !needs_update(name));
                allowed.retain(|name| !needs_update(name));
            }
            if let Some(version) = version {
                parts.record_actions.set_version(&mut actions, version);
            }
            row.record_actions = Some(actions);
            row.bulk_actions = allowed;
        }
        row.can = self.abilities(user, record).await?;
        Ok(row)
    }

    /// Adds to `page`, the page of a record for `operation`, the header actions that `user` may run there, the View
    /// page's or else the edit page's, with their states and badges. A relation manager's modal has none.
    pub async fn add_page_actions(&self, user: &U, operation: Operation, page: &mut FormRecord) -> laravel::Result<()> {
        if self.related_resource().is_some() {
            return Ok(());
        }
        let actions = match operation {
            Operation::View => &self.parts.view_actions,
            _ => &self.parts.edit_actions,
        };
        let record = page.model.record();
        let mut states = actions.states(user, record).await?;
        if actions.requires_version()
            && let Some(version) = self.edit_form().current_version(record)?
        {
            actions.set_version(&mut states, &version);
        }
        page.header_actions = actions.schema_for(user).await?;
        page.action_badges = actions.badges(user, &states);
        page.action_states = states;
        Ok(())
    }
}

impl<U: PanelUser> ResourceActions<U> for DeclaredResource<'_, U> {
    fn run_action<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        action: &'a str,
        input: Map<String, Value>,
        version: Option<&'a str>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(async move {
            let parts = &self.parts;
            let engine = self.engine(Some(user));
            let transactions = self.database_transactions().await;
            if self.related_resource().is_some() {
                let run = ActionRun::new(self, user, parts.record_actions.find(action)?, related);
                return run_related_action(engine, run, key, input, version, transactions).await;
            }
            let action = parts
                .record_actions
                .find(action)
                .or_else(|_| parts.edit_actions.find(action))
                .or_else(|_| parts.view_actions.find(action))
                .or_else(|_| parts.hidden_actions.find(action))?;
            let run = ActionRun::new(self, user, action, related);
            run_action(engine, run, key, input, version, transactions).await
        })
    }

    fn run_record_less_action<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, ActionResult> {
        if self.related_resource().is_some() {
            return Box::pin(async { Err(laravel::abort(404)) });
        }
        Box::pin(async move {
            let parts = &self.parts;
            let headers = [
                &parts.index_actions,
                &parts.create_actions,
                &parts.edit_actions,
                &parts.view_actions,
            ];
            let action = match headers
                .into_iter()
                .find_map(|actions| actions.find_record_less(action).ok())
            {
                Some(action) => action,
                None => parts.toolbar_actions.find_record_less(action)?,
            };
            let trace = Trace::new(self.slug(), action.name());
            trace.authorize(action.authorize(user)).await?;
            action.throttle(user, &parts.labels.slug).await?;
            let relationships = Relationships::new(self, related).for_action(action.name());
            trace.write(action.run(user, input, &relationships)).await
        })
    }

    fn action_modal<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        action: &'a str,
        input: Option<Map<String, Value>>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, schema::ActionModal> {
        Box::pin(async move {
            let first = action.split('.').next().unwrap_or_default();
            let trace = Trace::new(self.slug(), first);
            let (actions, record) = if self.related_resource().is_some() {
                let engine = self.engine(Some(user));
                (&self.parts.record_actions, trace.query(find(&*engine, key)).await?)
            } else {
                let actions = self.record_actions_of(first)?;
                let record = self.typed.find(&self.parts.labels.slug, user, key, false);
                (actions, trace.query(record).await?)
            };
            if self.related_resource().is_some() && needs_update(first) {
                self.allows(Some(user), &record, RecordAbility::Update)
                    .await?
                    .authorize()?;
            }
            let relationships = Relationships::new(self, related);
            let attributes = self.parts.model.json(&record)?;
            actions
                .modal(user, &record, &attributes, action, input, &relationships)
                .await
        })
    }

    fn action_upload<'a>(
        &'a self,
        user: &'a U,
        key: Option<&'a str>,
        action: &'a str,
        path: &'a str,
    ) -> BoxFuture<'a, FileRules> {
        if self.related_resource().is_some() {
            return Box::pin(async { Err(laravel::abort(404)) });
        }
        Box::pin(async move {
            let parts = &self.parts;
            let Some(key) = key else {
                let headers = [
                    &parts.index_actions,
                    &parts.create_actions,
                    &parts.edit_actions,
                    &parts.view_actions,
                ];
                let found = match headers
                    .into_iter()
                    .find_map(|actions| actions.find_record_less(action).ok())
                {
                    Some(found) => found,
                    None => parts.toolbar_actions.find_record_less(action)?,
                };
                return found.upload_rules(user, path).await;
            };
            let first = action.split('.').next().unwrap_or_default();
            let actions = self.record_actions_of(first)?;
            let trace = Trace::new(self.slug(), first);
            let record = trace
                .query(self.typed.find(&self.parts.labels.slug, user, key, false))
                .await?;
            actions.upload(user, &record, action, path).await
        })
    }

    fn run_bulk_action<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        keys: &'a [String],
        versions: BTreeMap<String, String>,
        input: Map<String, Value>,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, BulkOutcome> {
        Box::pin(async move {
            let bulk_action = self.parts.toolbar_actions.find(action)?;
            let relationships = Relationships::new(self, related);
            let selected = Selected { keys, versions, input };
            let engine = self.engine(Some(user));
            let transactions = self.database_transactions().await;
            run_bulk(engine, user, bulk_action, relationships, selected, transactions).await
        })
    }

    fn undo_offer<'a>(&'a self, user: &'a U, key: &'a str, undo: &'a str) -> BoxFuture<'a, Option<NotificationAction>> {
        if self.related_resource().is_some() {
            return Box::pin(async move {
                Err(laravel::Error::msg(format!(
                    "a run offers to undo it with `{undo}`, which only a resource's own record actions can"
                )))
            });
        }
        Box::pin(async move {
            let parts = &self.parts;
            let action = parts
                .record_actions
                .find(undo)
                .or_else(|_| parts.edit_actions.find(undo))
                .or_else(|_| parts.view_actions.find(undo))
                .or_else(|_| parts.hidden_actions.find(undo))?;
            let record = self.typed.find(&self.parts.labels.slug, user, key, false).await?;
            action.undo_offer(user, &record).await
        })
    }

    fn queue_run<'a>(&'a self, user: &'a U, run: QueuedRun) -> BoxFuture<'a, BatchId> {
        self.typed.queue_run(self, user, run)
    }
}
