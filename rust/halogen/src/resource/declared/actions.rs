use std::collections::BTreeMap;

use laravel::http::StatusCode;
use laravel::queue::BatchId;
use serde_json::{Map, Value};

use super::added::{is_bulk, is_header, is_record};
use super::{DeclaredResource, ResourceActions};
use crate::action::actions::ActionsSpec;
use crate::action::run::{RunInput, ran_on_record, ran_on_resource};
use crate::action::{ActionResult, BulkCheck, Placement, QueuedRun, RecordLessAction};
use crate::activity_log::runs::{Batch, Written};
use crate::events::{FieldChange, RecordUpdated};
use crate::form::item_passwords::leave_item_passwords_out;
use crate::form::{FormSpec, Operation, UploadTarget};
use crate::macro_support::{
    ActionRun, BulkOutcome, FormRecord, RowAnswers, Selected, Trace, run_action, run_bulk, run_related_action,
};
use crate::macro_support::{dispatch_write, written_by};
use crate::model_database::transaction_on;
use crate::notification::NotificationAction;
use crate::resource::engine::actions::check_bulk;
use crate::resource::engine::finders::find;
use crate::resource::engine::managers::needs_update;
use crate::resource::pages::action_page;
use crate::resource::writes::database_transactions;
use crate::resource::{BoxFuture, ErasedRecord, PageHeader, RecordAbility, ResourceAuthorization as _, RunsOn};
use crate::version::ExpectedVersion;
use crate::{PanelUser, Resource, ResourcePage, schema};

impl<U: PanelUser> DeclaredResource<'_, U> {
    // The actions of a record's pages and rows, among which `name` is.
    fn record_actions_of(&self, name: &str) -> laravel::Result<&ActionsSpec<U>> {
        self.parts
            .lists_on_record()
            .find(|actions| actions.find(name).is_ok())
            .ok_or_else(|| laravel::abort(404))
    }

    // A bulk run names the selected records in its outcome, as the list does.
    async fn authorize_selection(&self, user: &U) -> laravel::Result<()> {
        laravel::abort_unless(self.can_view_any(Some(user)).await?, 403)
    }

    // A page's header action or one of the toolbar's, on no record. A relation manager has none.
    pub(super) fn record_less_action(&self, name: &str) -> laravel::Result<&RecordLessAction<U>> {
        if self.related_resource().is_some() {
            return Err(laravel::abort(404));
        }
        self.parts
            .action_lists()
            .find_map(|actions| actions.find_record_less(name).ok())
            .map_or_else(|| self.parts.toolbar_actions.find_record_less(name), Ok)
    }

    // The actions among which `name` is, and the record of `key` as the modal of `name` finds it.
    async fn actions_on(
        &self,
        user: &U,
        key: &str,
        name: &str,
    ) -> laravel::Result<(&ActionsSpec<U>, ErasedRecord<'static>)> {
        let first = name.split('.').next().unwrap_or_default();
        let trace = Trace::new(self.slug(), first);
        if self.related_resource().is_none() {
            let actions = self.record_actions_of(first)?;
            let record = self.typed.find(&self.parts.labels.slug, user, key, false);
            return Ok((actions, trace.query(record).await?));
        }
        let action = self.parts.record_actions.find(first)?;
        let engine = self.engine(Some(user));
        let record = trace.query(find(&*engine, key)).await?;
        if needs_update(first) {
            action.authorize(user, &record).await?;
            self.allows(Some(user), &record, RecordAbility::Update)
                .await?
                .authorize()?;
        }
        Ok((&self.parts.record_actions, record))
    }

    async fn database_transactions(&self) -> bool {
        database_transactions::<U>(self.parts.writes.database_transactions).await
    }

    /// What a row of the list answers of `record` for `user`, or a guest: what the policy lets them do, and the
    /// states of its actions, at `version`.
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
            let update = match self.related_resource() {
                Some(_) => Some(self.allows(Some(user), record, RecordAbility::Update).await?),
                None => None,
            };
            let mut actions = parts.record_actions.states(user, record, update.as_ref()).await?;
            let mut allowed = parts.toolbar_actions.allowed(user, record).await?;
            if update.is_some_and(|update| !update.allowed()) {
                allowed.retain(|name| !needs_update(name));
            }
            if let Some(version) = version {
                parts
                    .record_actions
                    .set_version(&mut actions, &self.edit_form().tag_of(record, version)?);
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
        let PageHeader {
            actions,
            mut states,
            badges,
        } = self.header_on(user, actions, page.model.record()).await?;
        // The edit page's Delete refuses a record that changed since the page opened, as its save does.
        if operation == Operation::Edit
            && let Some(Value::String(version)) = page.record.get(schema::RECORD_VERSION)
            && let Some(delete) = states.get_mut(schema::BuiltinActionName::Delete.as_str())
        {
            delete.version = Some(version.clone());
        }
        page.header_actions = actions;
        page.action_badges = badges;
        page.action_states = states;
        Ok(())
    }
}

impl<U: PanelUser> ResourceActions<U> for DeclaredResource<'_, U> {
    fn transaction<'a>(&'a self, write: BoxFuture<'a, ()>) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            match self.parts.model {
                Some(model) => transaction_on(&model.connection()?, write).await,
                // A store's records have no transaction: the write runs as it is.
                None => write.await,
            }
        })
    }

    fn has_transactions(&self) -> bool {
        self.parts.model.is_some()
    }

    fn run_action<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        action: &'a str,
        input: RunInput,
        version: &'a ExpectedVersion,
        related: &'a [(&'a str, &'a dyn Resource<U>)],
    ) -> BoxFuture<'a, ActionResult> {
        if let Some(added) = self.added_action(action, is_record) {
            return Box::pin(self.run_added_action(user, key, added, input));
        }
        Box::pin(async move {
            let parts = &self.parts;
            let engine = self.engine(Some(user));
            let transactions = self.database_transactions().await;
            if self.related_resource().is_some() {
                let run = ActionRun::new(self, user, parts.record_actions.find(action)?, related);
                return run_related_action(engine, run, key, input, version, transactions).await;
            }
            let found = self
                .record_actions_of(action)
                .unwrap_or(&parts.hidden_actions)
                .find(action)?;
            let run = ActionRun::new(self, user, found, related).named(action);
            run_action(engine, run, key, input, version, transactions).await
        })
    }

    fn header_on<'a>(
        &'a self,
        user: &'a U,
        actions: &'a ActionsSpec<U>,
        record: &'a ErasedRecord<'a>,
    ) -> BoxFuture<'a, PageHeader> {
        Box::pin(async move {
            let mut states = actions.states(user, record, None).await?;
            if actions.requires_version()
                && let Some(version) = self.edit_form().version_tag(record).await?
            {
                actions.set_version(&mut states, &version);
            }
            Ok(PageHeader {
                actions: actions.header_for(user, &states).await?,
                badges: actions.badges(user, &states),
                states,
            })
        })
    }

    fn ran_without_changes<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        record: Option<&'a ErasedRecord<'a>>,
        is_bulk: bool,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            match record {
                Some(record) => {
                    let key = self.parts.record.key_of(record)?;
                    let title = self.reported_title(record)?;
                    ran_on_record(user, self.slug(), action, (key, title), is_bulk).await
                }
                None => ran_on_resource(user, self.slug(), action).await,
            }
        })
    }

    fn record_page_saved<'a>(
        &'a self,
        user: &'a U,
        before: &'a ErasedRecord<'a>,
        after: &'a ErasedRecord<'a>,
        page: Vec<FieldChange>,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let engine = self.engine(Some(user));
            let mut changes = engine.reported_changes(before, after)?;
            let edit = engine.edit_form();
            // A store's change is that of the form's field, which no column names.
            let is_form_field = |field: &str| match edit.model {
                Some(_) => edit.writes.changed.iter().any(|(name, _)| *name == field),
                None => edit.form.fields().any(|own| own.name() == field),
            };
            changes.extend(page.into_iter().filter(|change| !is_form_field(&change.field)));
            if changes.is_empty() {
                return Ok(());
            }
            let (panel, actor, origin) = written_by(user)?;
            let written = Written::by(user).of(self.parts.record.json(after)?);
            written
                .during(dispatch_write(RecordUpdated {
                    panel,
                    resource: self.slug().to_owned(),
                    key: self.parts.record.key_of(after)?,
                    title: engine.reported_title(after)?,
                    actor,
                    origin,
                    changes,
                }))
                .await
        })
    }

    fn run_record_less_action<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        input: RunInput,
    ) -> BoxFuture<'a, ActionResult> {
        if let Some(added) = self.added_action(action, is_header) {
            return Box::pin(self.run_added_header_action(user, added, input));
        }
        Box::pin(async move {
            let action = self.record_less_action(action)?;
            let trace = Trace::new(self.slug(), action.name());
            trace.authorize(action.authorize(user)).await?;
            action
                .throttle(user, &self.parts.labels.slug, input.check.as_ref())
                .await?;
            let uploads = UploadTarget::ResourceAction(self.slug().to_owned(), action.name().to_owned());
            let result = trace.write(action.run(user, input, Some(&uploads))).await?;
            if !result.is_pending_queue() && !result.is_pending_download() {
                ran_on_resource(user, self.slug(), action.name()).await?;
            }
            Ok(result)
        })
    }

    fn check_row_action<'a>(&'a self, user: &'a U, key: &'a str, action: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let found = self.parts.record_actions.find(action)?;
            if !found.varies_by_record() {
                return Ok(());
            }
            let engine = self.engine(Some(user));
            let record = Trace::new(self.slug(), action).query(find(&*engine, key)).await?;
            laravel::abort_unless(found.is_open_on(&record), 403)
        })
    }

    fn action_modal<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        action: &'a str,
        input: Option<Map<String, Value>>,
    ) -> BoxFuture<'a, schema::ActionModal> {
        Box::pin(async move {
            let (actions, mut record) = self.actions_on(user, key, action).await?;
            if actions.find(action)?.shows_private_files()
                && !self.allows(Some(user), &record, RecordAbility::View).await?.allowed()
            {
                record = record.without_private_files();
            }
            let attributes = self.parts.record.json(&record)?;
            let mut modal = actions.modal(user, &record, &attributes, action, input).await?;
            if let Some(content) = &mut modal.content {
                leave_item_passwords_out(self.parts.form.fields(), &mut content.values);
            }
            Ok(modal)
        })
    }

    fn action_form<'a>(&'a self, user: &'a U, on: RunsOn<'a>, action: &'a str) -> BoxFuture<'a, &'a FormSpec> {
        let kind: fn(Placement) -> bool = match on {
            RunsOn::Record(_) => is_record,
            RunsOn::NoRecord => is_header,
            RunsOn::Selection => is_bulk,
        };
        if let Some(added) = self.added_action(action, kind) {
            return Box::pin(self.added_action_form(user, on, added));
        }
        Box::pin(async move {
            match on {
                RunsOn::Record(key) => {
                    let (actions, record) = self.actions_on(user, key, action).await?;
                    actions.form(user, &record, action).await
                }
                RunsOn::NoRecord => self.record_less_action(action)?.form_for(user).await,
                RunsOn::Selection => {
                    let form = self.parts.toolbar_actions.find(action)?.form()?;
                    self.authorize_selection(user).await?;
                    Ok(form)
                }
            }
        })
    }

    fn modal_forms(&self) -> Vec<(&str, &FormSpec)> {
        let mut forms = self.parts.modal_forms();
        forms.extend(self.added_modal_forms());
        forms
    }

    fn run_bulk_action<'a>(
        &'a self,
        user: &'a U,
        action: &'a str,
        keys: &'a [String],
        versions: BTreeMap<String, ExpectedVersion>,
        input: RunInput,
    ) -> BoxFuture<'a, BulkOutcome> {
        if let Some(added) = self.added_action(action, is_bulk) {
            return Box::pin(async move {
                let _batch = Batch::begin();
                self.authorize_selection(user).await?;
                self.run_added_bulk_action(user, added, keys, input).await
            });
        }
        Box::pin(async move {
            let _batch = Batch::begin();
            let bulk_action = self.parts.toolbar_actions.find(action)?;
            self.authorize_selection(user).await?;
            let selected = Selected { keys, versions, input };
            let engine = self.engine(Some(user));
            let transactions = self.database_transactions().await;
            run_bulk(engine, user, bulk_action, selected, transactions).await
        })
    }

    fn check_bulk_action<'a>(&'a self, user: &'a U, action: &'a str, keys: &'a [String]) -> BoxFuture<'a, BulkCheck> {
        if let Some(added) = self.added_action(action, is_bulk) {
            return Box::pin(async move {
                self.authorize_selection(user).await?;
                self.check_added_bulk_action(user, added, keys).await
            });
        }
        Box::pin(async move {
            let bulk_action = self.parts.toolbar_actions.find(action)?;
            self.authorize_selection(user).await?;
            check_bulk(self.engine(Some(user)), user, bulk_action, keys).await
        })
    }

    fn action_page<'a>(&self, on: RunsOn<'a>, action: &str) -> Option<ResourcePage<'a, str>> {
        if self.related_resource().is_some() {
            return None;
        }
        let parts = &self.parts;
        let lists = [
            &parts.record_actions,
            &parts.index_actions,
            &parts.create_actions,
            &parts.edit_actions,
            &parts.view_actions,
        ];
        action_page(lists, &parts.toolbar_actions, on, action)
    }

    fn undo_offer<'a>(
        &'a self,
        user: &'a U,
        key: &'a str,
        url: &'a str,
        undo: &'a str,
    ) -> BoxFuture<'a, Option<NotificationAction>> {
        Box::pin(async move {
            let parts = &self.parts;
            let action = self
                .record_actions_of(undo)
                .unwrap_or(&parts.hidden_actions)
                .find(undo)?;
            let found = match self.related_resource() {
                Some(_) => find(&*self.engine(Some(user)), key).await,
                None => self.typed.find(&self.parts.labels.slug, user, key, false).await,
            };
            match found {
                Ok(record) => action.undo_offer(user, &record, url).await,
                // The run took the record out of the user's reach, and has succeeded.
                Err(error) if error.status() == StatusCode::NOT_FOUND => Ok(None),
                Err(error) => Err(error),
            }
        })
    }

    fn queue_run<'a>(&'a self, user: &'a U, run: QueuedRun) -> BoxFuture<'a, BatchId> {
        Box::pin(crate::action::queued::queue(user, run, &self.parts.toolbar_actions))
    }
}
