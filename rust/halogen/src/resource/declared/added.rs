//! What `Panel::resources_with` adds to a declared resource beside its parts: actions that the resource's policy
//! decides by the ability that each names, and columns whose values a plugin computes for each page of the list. An
//! added action runs on a record by its key, through the resource's identity, never on the typed record.

use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;

use laravel::auth::Access;
use serde_json::Value;

use super::DeclaredResource;
use crate::action::changes;
use crate::action::run::RunInput;
use crate::action::{ActionResult, AddedAction, BulkCheck, BulkOutcome, Placement, PreparedBulk, RecordOutcome, Skip};
use crate::form::FormSpec;
use crate::panel::AbilityList;
use crate::resource::additions::{PanelColumn, row_ability};
use crate::resource::writes::database_transactions;
use crate::resource::{
    ErasedRecord, FormRecord, IndexRecords, PageHeader, PageHeaders, RecordAbility, ResourceActions as _,
    ResourceAuthorization as _, RunsOn, SchemaAnswer, TableActions, TableAnswer,
};
use crate::resource_url::current_url;
use crate::{PanelUser, ResourcePage, schema};

/// The actions and the columns that the panel added to a resource.
pub(crate) struct Additions<U> {
    pub(crate) actions: Vec<Arc<AddedAction<U>>>,
    pub(crate) columns: Vec<PanelColumn<U>>,
}

impl<U> std::fmt::Debug for Additions<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Additions")
            .field("actions", &self.actions)
            .field("columns", &self.columns)
            .finish()
    }
}

pub(super) fn is_header(placement: Placement) -> bool {
    matches!(placement, Placement::Header(_))
}

fn is_row(placement: Placement) -> bool {
    matches!(placement, Placement::Record(_))
}

pub(super) fn is_record(placement: Placement) -> bool {
    matches!(placement, Placement::Record(_) | Placement::RecordHeader(_))
}

fn is_record_header(placement: Placement) -> bool {
    matches!(placement, Placement::RecordHeader(_))
}

pub(super) fn is_bulk(placement: Placement) -> bool {
    matches!(placement, Placement::Bulk(_))
}

impl<U: Send + Sync + 'static> Additions<U> {
    fn placed(&self, kind: fn(Placement) -> bool) -> impl Iterator<Item = &AddedAction<U>> {
        self.actions
            .iter()
            .map(AsRef::as_ref)
            .filter(move |action| kind(action.placement))
    }

    pub(super) fn find(&self, name: &str, kind: fn(Placement) -> bool) -> Option<&AddedAction<U>> {
        self.placed(kind).find(|action| action.name() == name)
    }

    async fn schemas(&self, user: &U, kind: fn(Placement) -> bool) -> laravel::Result<Vec<schema::ActionItem>> {
        let mut schemas = Vec::new();
        for action in self.placed(kind) {
            schemas.push(action.schema_for(user).await?.into());
        }
        Ok(schemas)
    }

    async fn actions_for(&self, user: &U) -> laravel::Result<TableActions> {
        Ok(TableActions {
            record_actions: self.schemas(user, is_row).await?,
            toolbar_actions: self.schemas(user, is_bulk).await?,
        })
    }
}

impl<U: PanelUser> DeclaredResource<'_, U> {
    // The action that the panel added under `name` where `kind` places it.
    pub(super) fn added_action(&self, name: &str, kind: fn(Placement) -> bool) -> Option<&AddedAction<U>> {
        self.added.as_ref()?.find(name, kind)
    }

    pub(super) fn added_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        if let Some(added) = &self.added {
            for action in &added.actions {
                action.list_abilities(self, list);
            }
        }
    }

    pub(super) fn add_to_declared(&self, declared: &mut schema::Resource) {
        let Some(added) = &self.added else {
            return;
        };
        declared
            .table
            .columns
            .extend(added.columns.iter().map(PanelColumn::to_schema));
        for action in &added.actions {
            let schema = action.localized_schema().into();
            match action.placement {
                Placement::Record(_) => declared.table.record_actions.push(schema),
                Placement::Bulk(_) => declared.table.toolbar_actions.push(schema),
                Placement::Header(_) | Placement::RecordHeader(_) => {}
            }
        }
    }

    pub(super) fn add_to_table_answer(&self, answer: &mut TableAnswer) {
        if let Some(added) = &self.added {
            answer
                .added_columns
                .extend(added.columns.iter().map(PanelColumn::to_schema));
        }
    }

    pub(super) async fn add_to_schema_answer(
        &self,
        user: Option<&U>,
        answer: &mut SchemaAnswer,
    ) -> laravel::Result<()> {
        if let (Some(added), Some(user)) = (&self.added, user) {
            answer.added_actions = added.actions_for(user).await?;
        }
        Ok(())
    }

    pub(super) async fn add_to_table_actions(&self, user: &U, actions: &mut TableActions) -> laravel::Result<()> {
        if let Some(added) = &self.added {
            let added = added.actions_for(user).await?;
            actions.record_actions.extend(added.record_actions);
            actions.toolbar_actions.extend(added.toolbar_actions);
        }
        Ok(())
    }

    pub(super) async fn add_to_list_header(&self, user: &U, header: &mut PageHeader) -> laravel::Result<()> {
        let Some(added) = &self.added else {
            return Ok(());
        };
        for action in added.placed(is_header) {
            let access = self.header_access(user, action).await?;
            if let Some(state) = action.page_state(access) {
                header.actions.push(action.schema_for(user).await?.into());
                header.states.insert(action.name().to_owned(), state);
            }
        }
        Ok(())
    }

    pub(super) fn add_to_page_headers(&self, headers: &mut PageHeaders) {
        let Some(added) = &self.added else {
            return;
        };
        headers
            .index
            .extend(added.placed(is_header).map(|action| action.localized_schema().into()));
        for page in [&mut headers.edit, &mut headers.view] {
            page.extend(
                added
                    .placed(is_record_header)
                    .map(|action| action.localized_schema().into()),
            );
        }
    }

    // A row leads to the edit page of a record that the user may update, or else to its View page: without either page,
    // to the other or nowhere.
    pub(super) fn link_to_pages(&self, index: &mut IndexRecords) -> laravel::Result<()> {
        let (pages, is_simple) = (self.parts.facts.record_pages, self.parts.facts.is_simple);
        if !pages.edit {
            for (key, abilities) in &index.can {
                if !abilities.contains(&schema::props::RecordAbility::Update) || index.record_urls.contains_key(key) {
                    continue;
                }
                let url = (pages.view && abilities.contains(&schema::props::RecordAbility::View))
                    .then(|| current_url::<U, str>(ResourcePage::View(key), self.slug(), is_simple))
                    .transpose()?;
                index.record_urls.insert(key.clone(), url);
            }
        }
        if !pages.view {
            for abilities in index.can.values_mut() {
                abilities.retain(|ability| *ability != schema::props::RecordAbility::View);
            }
        }
        Ok(())
    }

    // The added actions' states in each row of the list, by what the resource's policy lets the user do with the
    // row's record, and the added columns' values for the page's records.
    pub(super) async fn add_to_index(&self, user: Option<&U>, index: &mut IndexRecords) -> laravel::Result<()> {
        let Some(added) = &self.added else {
            return Ok(());
        };
        if user.is_some() {
            for (key, abilities) in &index.can {
                for action in &added.actions {
                    let (Placement::Record(ability) | Placement::Bulk(ability)) = action.placement else {
                        continue;
                    };
                    let allowed = row_ability(ability).is_some_and(|ability| abilities.contains(&ability));
                    if matches!(action.placement, Placement::Bulk(_)) {
                        if allowed && action.page_state(Access::allow()).is_some() {
                            index
                                .bulk_actions
                                .entry(key.clone())
                                .or_default()
                                .push(action.name().to_owned());
                        }
                    } else if let Some(state) = action.page_state(Access::from(allowed)) {
                        index
                            .record_actions
                            .entry(key.clone())
                            .or_default()
                            .insert(action.name().to_owned(), state);
                    }
                }
            }
        }
        if added.columns.is_empty() {
            return Ok(());
        }
        let Some(rows) = index.records.get_mut("data").and_then(Value::as_array_mut) else {
            return Ok(());
        };
        let route_key = self.parts.record.route_key;
        let keys: Vec<Option<String>> = rows
            .iter()
            .map(|row| match row.get(route_key)? {
                Value::String(key) => Some(key.clone()),
                key => Some(key.to_string()),
            })
            .collect();
        let listed: Vec<String> = keys.iter().flatten().cloned().collect();
        for column in &added.columns {
            let values = (column.values)(self.slug(), &listed, user).await?;
            for (row, key) in rows.iter_mut().zip(&keys) {
                if let (Some(row), Some(key)) = (row.as_object_mut(), key) {
                    row.insert(column.name.to_owned(), values.get(key).cloned().unwrap_or(Value::Null));
                }
            }
        }
        Ok(())
    }

    // The added actions in the header of a record's edit or View page, as the resource's policy decides them on the
    // whole record.
    pub(super) async fn add_to_record_header(&self, user: &U, record: &mut FormRecord) -> laravel::Result<()> {
        let Some(added) = &self.added else {
            return Ok(());
        };
        let read = record.model.clone();
        for action in added.placed(is_record_header) {
            let Placement::RecordHeader(ability) = action.placement else {
                continue;
            };
            let access = self.access(user, read.record(), ability);
            let access = read.reading(Some(user), access).await?;
            if let Some(state) = action.page_state(access) {
                record.header_actions.push(action.schema_for(user).await?.into());
                record.action_states.insert(action.name().to_owned(), state);
            }
        }
        Ok(())
    }

    pub(super) fn added_modal_forms(&self) -> impl Iterator<Item = (&str, &FormSpec)> {
        self.added
            .iter()
            .flat_map(|added| added.actions.iter().filter_map(|action| action.modal_form()))
    }

    async fn header_access(&self, user: &U, action: &AddedAction<U>) -> laravel::Result<Access> {
        let Placement::Header(ability) = action.placement else {
            return Ok(Access::from(false));
        };
        if !self.can(user, ability).await? {
            return Ok(Access::from(false));
        }
        action.allows(user, self).await
    }

    async fn record_access(
        &self,
        user: &U,
        key: &str,
        ability: RecordAbility,
        locked: bool,
    ) -> laravel::Result<(ErasedRecord<'static>, Access)> {
        let record = if locked {
            self.locked_record(user, key).await?
        } else {
            self.record(user, key).await?
        };
        let access = self.access(user, &record, ability).await?;
        Ok((record, access))
    }

    // Runs `run` on the record whose route key is `key`, which dispatches the run's event when it answers that it ran.
    async fn on_record<T, F, Fut>(
        &self,
        user: &U,
        (key, action, is_bulk): (&str, &str, bool),
        ability: RecordAbility,
        transactions: bool,
        run: F,
    ) -> laravel::Result<Option<T>>
    where
        T: Send,
        F: FnOnce(laravel::Result<Access>) -> Fut + Send,
        Fut: Future<Output = laravel::Result<Option<(T, bool)>>> + Send,
    {
        let ran = async |locked| {
            let (record, access) = match self.record_access(user, key, ability, locked).await {
                Ok((record, access)) => (Some(record), Ok(access)),
                Err(error) => (None, Err(error)),
            };
            let Some((result, ran)) = run(access).await? else {
                return Ok(None);
            };
            if let (Some(record), true) = (&record, ran) {
                self.ran_without_changes(user, action, Some(record), is_bulk).await?;
            }
            Ok(Some(result))
        };
        if !transactions {
            return changes::collecting(ran(false)).await;
        }
        let mut result = None;
        self.transaction(Box::pin(async {
            result = changes::collecting(ran(true)).await?;
            Ok(())
        }))
        .await?;
        Ok(result)
    }

    async fn run_bulk_on(
        &self,
        user: &U,
        (key, action): (&str, &str),
        ability: RecordAbility,
        transactions: bool,
        prepared: &dyn PreparedBulk<U>,
    ) -> laravel::Result<Option<bool>> {
        self.on_record(
            user,
            (key, action, true),
            ability,
            transactions,
            move |access| async move {
                if !access.is_ok_and(|access| access.allowed()) {
                    return Ok(None);
                }
                let ran = prepared.handle(user, self, key).await?;
                Ok(Some((ran, ran)))
            },
        )
        .await
    }

    pub(super) async fn run_added_action(
        &self,
        user: &U,
        key: &str,
        added: &AddedAction<U>,
        input: RunInput,
    ) -> laravel::Result<ActionResult> {
        let (Placement::Record(ability) | Placement::RecordHeader(ability)) = added.placement else {
            return Err(laravel::abort(404));
        };
        let transactions = !added.action.leaves_transactions() && database_transactions::<U>(None).await;
        let ran = self
            .on_record(
                user,
                (key, added.name(), false),
                ability,
                transactions,
                move |access| async move {
                    added.authorize(access?)?;
                    added
                        .require_confirmation(Some((self.slug(), key)), input.check.as_ref())
                        .await?;
                    Ok(Some((added.run(user, self, Some(key), input).await?, true)))
                },
            )
            .await?;
        ran.ok_or_else(|| laravel::abort(403))
    }

    pub(super) async fn run_added_header_action(
        &self,
        user: &U,
        added: &AddedAction<U>,
        input: RunInput,
    ) -> laravel::Result<ActionResult> {
        added.authorize(self.header_access(user, added).await?)?;
        added.require_confirmation(None, input.check.as_ref()).await?;
        let result = added.run(user, self, None, input).await?;
        self.ran_without_changes(user, added.name(), None, false).await?;
        Ok(result)
    }

    pub(super) async fn added_action_form<'a>(
        &self,
        user: &U,
        on: RunsOn<'_>,
        added: &'a AddedAction<U>,
    ) -> laravel::Result<&'a FormSpec> {
        let access = match (on, added.placement) {
            (RunsOn::Record(key), Placement::Record(ability) | Placement::RecordHeader(ability)) => {
                self.record_access(user, key, ability, false).await?.1
            }
            (RunsOn::NoRecord, _) => self.header_access(user, added).await?,
            _ => Access::from(self.can_view_any(Some(user)).await?),
        };
        added.authorize(access)?;
        added.form()
    }

    pub(super) async fn run_added_bulk_action(
        &self,
        user: &U,
        added: &AddedAction<U>,
        keys: &[String],
        input: RunInput,
    ) -> laravel::Result<BulkOutcome> {
        let Placement::Bulk(ability) = added.placement else {
            return Err(laravel::abort(404));
        };
        added.authorize(Access::allow())?;
        added.require_confirmation(None, input.check.as_ref()).await?;
        let prepared = added.prepare_bulk(user, input).await?;
        let prepared = &*prepared;
        let mut outcome = added.outcome(keys);
        if !added.is_atomic() {
            let transactions = !added.action.leaves_transactions() && database_transactions::<U>(None).await;
            for key in keys {
                let ran = self
                    .run_bulk_on(user, (key, added.name()), ability, transactions, prepared)
                    .await;
                counts(&mut outcome, key, ran);
            }
            return Ok(outcome);
        }
        if !self.has_transactions() {
            return Err(laravel::Error::msg(format!(
                "the resource `{}` can't run the atomic bulk action `{}`: a store has no transaction to write every \
                 record or none in",
                self.slug(),
                added.name(),
            )));
        }
        if keys.is_empty() {
            return Ok(outcome);
        }
        for key in keys {
            outcome.set(key, None, RecordOutcome::NotAttempted(None));
        }
        // Each record of an atomic run writes in a savepoint of the run's transaction, so that a `Skip` rolls back its
        // record alone, and any other error the whole run. The run promises that, so it takes its transaction even
        // where the panel's writes run without one.
        let mut failed = None;
        let ran = self
            .transaction(Box::pin(async {
                for key in keys {
                    match self
                        .run_bulk_on(user, (key, added.name()), ability, true, prepared)
                        .await
                    {
                        Err(error) if !error.is::<Skip>() => {
                            failed = Some(key.as_str());
                            return Err(error);
                        }
                        Ok(None) => outcome.set(key, None, RecordOutcome::Rejected(None)),
                        ran => counts(&mut outcome, key, ran),
                    }
                }
                Ok(())
            }))
            .await;
        if let Err(error) = ran {
            outcome.roll_back(keys, failed, &error);
        }
        Ok(outcome)
    }

    pub(super) async fn check_added_bulk_action(
        &self,
        user: &U,
        added: &AddedAction<U>,
        keys: &[String],
    ) -> laravel::Result<BulkCheck> {
        let Placement::Bulk(ability) = added.placement else {
            return Err(laravel::abort(404));
        };
        let mut accesses = HashMap::new();
        for key in keys {
            match self.record_access(user, key, ability, false).await {
                Ok((_, access)) => {
                    accesses.insert(key.clone(), Some(access));
                }
                // A record outside the user's reach is left out, as the run leaves it.
                Err(error) if error.status().as_u16() == 404 => {}
                Err(error) => return Err(error),
            }
        }
        Ok(BulkCheck::new(keys, accesses))
    }
}

fn counts(outcome: &mut BulkOutcome, key: &str, ran: laravel::Result<Option<bool>>) {
    match ran {
        Ok(None) => {}
        Ok(Some(ran)) => outcome.record(key, None, Ok(ran)),
        Err(error) => outcome.record(key, None, Err(error)),
    }
}
