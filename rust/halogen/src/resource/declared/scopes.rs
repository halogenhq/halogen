use std::collections::BTreeSet;

use laravel::db::Direction;

use super::DeclaredResource;
use crate::PanelUser;
use crate::ai::Scope;
use crate::resource::engine::ResourceEngine;
use crate::resource::{ErasedRecord, Exposure, Narrowing, RecordAbility, TableQuery};

// A policy decides per record, so the offer asks it about this many at most.
const SAMPLED: u64 = 100;

impl<U: PanelUser> DeclaredResource<'_, U> {
    pub(super) async fn scopes_on_records(
        &self,
        user: &U,
        accesses: &[&Exposure],
        asked: BTreeSet<Scope>,
    ) -> laravel::Result<BTreeSet<Scope>> {
        let mut left = asked.clone();
        if left.contains(&Scope::Actions) && self.runs_on_no_record(user, accesses).await? {
            left.remove(&Scope::Actions);
        }
        if left.is_empty() {
            return Ok(asked);
        }
        let engine = self.engine(Some(user));
        for record in self.sampled(&*engine).await? {
            for scope in left.clone() {
                if self.uses(user, &record, accesses, scope).await? {
                    left.remove(&scope);
                }
            }
            if left.is_empty() {
                break;
            }
        }
        Ok(&asked - &left)
    }

    async fn sampled(&self, engine: &dyn ResourceEngine) -> laravel::Result<Vec<ErasedRecord<'static>>> {
        let source = engine.source();
        let records = if let Some(records) = source.query() {
            let latest = records.model().key_column().order(Direction::Desc);
            let scoped = records.scoped().unordered().order_by(latest);
            scoped.limit(SAMPLED).get().await?
        } else {
            let (query, narrowing) = (TableQuery::default(), Narrowing::new(None, Some(SAMPLED)));
            match source.list(engine, self.table(), &query, &narrowing).await {
                Ok(listed) => listed.records,
                // A store that is down offers no scope, and leaves the profile page up.
                Err(error) => {
                    laravel::report(error);
                    return Ok(Vec::new());
                }
            }
        };
        Ok(records.into_owned(engine.slug()))
    }

    // As `ai::access::can` and the action's own run ask the policy.
    async fn uses(
        &self,
        user: &U,
        record: &ErasedRecord<'_>,
        accesses: &[&Exposure],
        scope: Scope,
    ) -> laravel::Result<bool> {
        let ability = match scope {
            Scope::Write => RecordAbility::Update,
            Scope::Delete => RecordAbility::Delete,
            Scope::Read | Scope::Actions => RecordAbility::View,
        };
        if !self.allows(Some(user), record, ability).await?.allowed() {
            return Ok(false);
        }
        if scope != Scope::Actions {
            return Ok(true);
        }
        let parts = &self.parts;
        for name in accesses.iter().flat_map(|access| access.actions()) {
            let lists = [
                &parts.record_actions,
                &parts.edit_actions,
                &parts.view_actions,
                &parts.hidden_actions,
            ];
            if let Some(action) = lists.into_iter().find_map(|actions| actions.find(name).ok())
                && action.is_authorized(user, record).await?
            {
                return Ok(true);
            }
        }
        for name in accesses.iter().flat_map(|access| access.bulk_actions()) {
            if let Ok(action) = parts.toolbar_actions.find(name)
                && action.is_authorized(user, record).await?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    async fn runs_on_no_record(&self, user: &U, accesses: &[&Exposure]) -> laravel::Result<bool> {
        for name in accesses.iter().flat_map(|access| access.actions()) {
            if let Ok(action) = self.record_less_action(name)
                && action.is_authorized(user).await?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
