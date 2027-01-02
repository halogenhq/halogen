use std::collections::BTreeSet;

use laravel::auth::Access;

use super::{DeclaredResource, RecordMethod, ResourceAuthorization};
use crate::PolicyAbility;
use crate::ai::Scope;
use crate::resource::engine::source::ModelSource;
use crate::resource::{
    Abilities, BoxFuture, ErasedRecord, Exposure, ModelQuery, RecordAbility, Resource, ResourceAbility,
};
use crate::schema::props;
use crate::trace::Trace;
use crate::{PanelUser, ResourcePage};

impl<U: PanelUser> DeclaredResource<'_, U> {
    /// What the policy's `reorder` says of `user`.
    pub fn reorder_access<'a>(&self, user: &'a U) -> BoxFuture<'a, Access> {
        match self.policy() {
            Ok(policy) => policy.reorder(user),
            Err(error) => Box::pin(async move { Err(error) }),
        }
    }

    /// What the policy says of `ability` on `record` for `user`, or a guest, or for a relation manager what the
    /// related resource's says.
    pub async fn allows(
        &self,
        user: Option<&U>,
        record: &ErasedRecord<'_>,
        ability: RecordAbility,
    ) -> laravel::Result<Access> {
        match (self.related_resource(), user) {
            (Some(related), Some(user)) => related.authorization().access(user, record, ability).await,
            (Some(_), None) => Ok(Access::from(false)),
            (None, user) => self.policy()?.allows(user, record, ability).await,
        }
    }

    /// Whether the policy lets `user` read the entries of `record` on the Activity page.
    pub async fn reads_activity(&self, user: &U, record: &ErasedRecord<'_>) -> laravel::Result<bool> {
        self.policy()?.reads_activity(user, record).await
    }

    /// What the policy lets `user`, or a guest, do to `record`, with or without a page for it. A resource whose
    /// policy has no `view` lets those who may update the record view it.
    pub async fn abilities(&self, user: Option<&U>, record: &ErasedRecord<'_>) -> laravel::Result<Abilities> {
        let pages = self.parts.facts.record_pages;
        let mut can = Vec::new();
        let update = self.allows(user, record, RecordAbility::Update).await?.allowed();
        let view = match self.related_resource() {
            None if !self.policy()?.declares_view => update,
            _ => self.allows(user, record, RecordAbility::View).await?.allowed(),
        };
        if view {
            can.push(props::RecordAbility::View);
        }
        if update && pages.update {
            can.push(props::RecordAbility::Update);
        }
        if pages.delete && self.allows(user, record, RecordAbility::Delete).await?.allowed() {
            can.push(props::RecordAbility::Delete);
        }
        Ok(can)
    }

    // What the policy's `view_any` says of `user`, or of a guest, and for the list of a lens its own `visible_for`.
    async fn view_any_access(&self, user: Option<&U>) -> laravel::Result<Access> {
        let access = self.policy()?.view_any(user).await?;
        match self.shown_lens() {
            Some(lens) if access.allowed() => lens.access(user).await,
            _ => Ok(access),
        }
    }

    /// What the policy says of `ability` for `user`, and for the list and the export of a lens its own `visible_for`.
    pub(super) async fn resource_access(
        &self,
        user: &U,
        ability: ResourceAbility,
        is_update_only: bool,
    ) -> laravel::Result<Access> {
        let access = self.policy()?.resource_access(user, ability, is_update_only).await?;
        match (ability, self.shown_lens()) {
            (ResourceAbility::ViewAny | ResourceAbility::Export, Some(lens)) if access.allowed() => {
                lens.access(Some(user)).await
            }
            _ => Ok(access),
        }
    }

    /// Refuses `user`, or a guest, whom the policy's `view_any` doesn't let list the records, or the `visible_for` of
    /// the lens that lists them, or for a relation manager the related resource.
    pub async fn authorize_view_any(&self, trace: Trace<'_>, user: Option<&U>) -> laravel::Result<()> {
        match self.related_resource() {
            Some(related) if trace.authorize(related.authorization().can_view_any(user)).await? => Ok(()),
            Some(_) => Err(laravel::abort(403)),
            None => trace.authorize(self.view_any_access(user)).await?.authorize(),
        }
    }

    /// Refuses `user` whom the policy's `create` doesn't let create a record, or for a relation manager the related
    /// resource. A resource without a create page is a `404`.
    pub async fn authorize_create(&self, trace: Trace<'_>, user: &U) -> laravel::Result<()> {
        match self.related_resource() {
            Some(related) if trace.authorize(related.authorization().can_create(user)).await? => Ok(()),
            Some(_) => Err(laravel::abort(403)),
            None if !self.parts.facts.creates => Err(laravel::abort(404)),
            None => trace.authorize(self.policy()?.create(user)).await?.authorize(),
        }
    }

    /// The record of `key` in `user`'s scope, a 404 when there is none, locked for update when `locked`.
    pub fn find<'a>(&'a self, user: &'a U, key: &'a str, locked: bool) -> BoxFuture<'a, ErasedRecord<'static>> {
        self.typed.find(self.slug(), user, key, locked)
    }

    async fn exchange_access(&self, user: &U, ability: ResourceAbility) -> laravel::Result<bool> {
        let is_update_only = self.parts.import.as_ref().is_some_and(|import| import.is_update_only());
        match self.related_resource() {
            Some(related) => {
                related
                    .authorization()
                    .policy_allows(user, ability, is_update_only)
                    .await
            }
            None => Ok(self.resource_access(user, ability, is_update_only).await?.allowed()),
        }
    }
}

impl<U: PanelUser> ResourceAuthorization<U> for DeclaredResource<'_, U> {
    fn can_view_any<'a>(&'a self, user: Option<&'a U>) -> BoxFuture<'a, bool> {
        if let Some(related) = self.related_resource() {
            return related.authorization().can_view_any(user);
        }
        Box::pin(async move { Ok(self.view_any_access(user).await?.allowed()) })
    }

    fn can_create<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool> {
        if let Some(related) = self.related_resource() {
            return related.authorization().can_create(user);
        }
        Box::pin(async move { Ok(self.parts.facts.creates && self.policy()?.create(user).await?.allowed()) })
    }

    fn authorize_create<'a>(&'a self, user: &'a U) -> BoxFuture<'a, ()> {
        Box::pin(async move { DeclaredResource::authorize_create(self, Trace::new(self.slug(), "create"), user).await })
    }

    fn creates_records(&self) -> bool {
        self.parts.facts.creates
    }

    fn has_create_page(&self) -> bool {
        self.parts.facts.has_create_page
    }

    fn has_view_page(&self) -> bool {
        self.parts.facts.record_pages.view
    }

    fn has_edit_page(&self) -> bool {
        self.parts.facts.record_pages.edit
    }

    fn can<'a>(&'a self, user: &'a U, ability: ResourceAbility) -> BoxFuture<'a, bool> {
        let parts = &self.parts;
        if parts.export.is_none() && parts.import.is_none() {
            return match ability {
                ResourceAbility::ViewAny => self.can_view_any(Some(user)),
                ResourceAbility::Create => self.can_create(user),
                ResourceAbility::Export | ResourceAbility::Import => Box::pin(async { Ok(false) }),
            };
        }
        Box::pin(async move {
            let is_offered = match ability {
                ResourceAbility::ViewAny | ResourceAbility::Create => true,
                ResourceAbility::Export => parts.export.is_some(),
                ResourceAbility::Import => parts.import.is_some(),
            };
            Ok(is_offered && self.exchange_access(user, ability).await?)
        })
    }

    fn policy_allows<'a>(&'a self, user: &'a U, ability: ResourceAbility, is_update_only: bool) -> BoxFuture<'a, bool> {
        if self.related_resource().is_some() {
            return self.can(user, ability);
        }
        Box::pin(async move { Ok(self.resource_access(user, ability, is_update_only).await?.allowed()) })
    }

    fn policy_ability(&self, ability: ResourceAbility) -> Option<PolicyAbility> {
        let method = match ability {
            ResourceAbility::ViewAny => super::UserMethod::ViewAny,
            ResourceAbility::Create => super::UserMethod::Create,
            ResourceAbility::Export => super::UserMethod::Export,
            ResourceAbility::Import => super::UserMethod::Import,
        };
        Some(self.parts.policy.as_ref()?.ability(method))
    }

    fn declares_view(&self) -> bool {
        self.parts.policy.as_ref().is_some_and(|policy| policy.declares_view)
    }

    fn policy_type(&self) -> Option<std::any::TypeId> {
        Some(self.parts.policy.as_ref()?.policy)
    }

    fn abilities(&self) -> Vec<PolicyAbility> {
        let Some(policy) = &self.parts.policy else {
            return Vec::new();
        };
        let mut abilities = policy.abilities();
        if self.parts.export.is_some() {
            abilities.push(policy.ability(super::UserMethod::Export));
        }
        if self.parts.import.is_some() {
            abilities.push(policy.ability(super::UserMethod::Import));
        }
        if self.table().is_reorderable() {
            abilities.push(policy.ability(super::UserMethod::Reorder));
        }
        abilities.extend(policy.declared());
        abilities
    }

    fn can_reorder<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool> {
        if self.related_resource().is_some() || !self.table().is_reorderable() {
            return Box::pin(async { Ok(false) });
        }
        Box::pin(async move { Ok(self.reorder_access(user).await?.allowed()) })
    }

    fn can_share_views<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            match (&self.parts.policy, self.related_resource()) {
                (Some(policy), None) => policy.can_share_views(user).await,
                _ => Ok(false),
            }
        })
    }

    fn owner<'a>(&'a self, user: &'a U, page: ResourcePage<'a, str>) -> BoxFuture<'a, ErasedRecord<'static>> {
        Box::pin(async move {
            let (key, ability) = match page {
                ResourcePage::Edit(key) if self.related_resource().is_none() => (key, RecordAbility::Update),
                ResourcePage::View(key) if self.related_resource().is_none() => (key, RecordAbility::View),
                _ => return Err(laravel::abort(404)),
            };
            let record = self.find(user, key, false).await?;
            self.allows(Some(user), &record, ability).await?.authorize()?;
            Ok(record)
        })
    }

    fn viewable<'a>(&'a self, user: &'a U, keys: &'a [String]) -> BoxFuture<'a, Vec<(String, ErasedRecord<'static>)>> {
        if self.related_resource().is_some() {
            return Box::pin(async { Err(laravel::abort(404)) });
        }
        Box::pin(async move {
            let engine = self.engine(Some(user));
            let source = engine.source();
            let records = source.find_all(keys).await?;
            let mut viewable = Vec::new();
            for record in records.into_owned(engine.slug()) {
                if self.allows(Some(user), &record, RecordAbility::View).await?.allowed() {
                    viewable.push((source.record().route_key_of(&record)?, record));
                }
            }
            Ok(viewable)
        })
    }

    fn locked_owner<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, ErasedRecord<'static>> {
        if self.related_resource().is_some() {
            return Box::pin(async { Err(laravel::abort(404)) });
        }
        Box::pin(async move {
            let record = self.find(user, key, true).await?;
            self.allows(Some(user), &record, RecordAbility::View)
                .await?
                .authorize()?;
            Ok(record)
        })
    }

    fn is_in_trash(&self, record: &ErasedRecord<'_>) -> laravel::Result<bool> {
        match (self.parts.model, self.related_resource()) {
            (Some(model), None) => model.is_trashed(record),
            _ => Ok(false),
        }
    }

    fn record<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, ErasedRecord<'static>> {
        if self.related_resource().is_some() {
            return Box::pin(async { Err(laravel::abort(404)) });
        }
        self.find(user, key, false)
    }

    fn locked_record<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, ErasedRecord<'static>> {
        if self.related_resource().is_some() {
            return Box::pin(async { Err(laravel::abort(404)) });
        }
        self.find(user, key, true)
    }

    fn scope(&self, user: Option<&U>, query: ModelQuery) -> ModelQuery {
        self.relating().scope(user, query)
    }

    fn scoped_query(&self, user: &U) -> Option<ModelQuery> {
        let engine = self.engine(Some(user));
        engine.source().query().map(ModelSource::scoped)
    }

    fn scope_under(
        &self,
        user: Option<&U>,
        query: ModelQuery,
        parent: &dyn Resource<U>,
        owner: &ErasedRecord<'_>,
    ) -> ModelQuery {
        self.typed.scope_under(user, query, parent, owner)
    }

    fn access<'a>(
        &'a self,
        user: &'a U,
        record: &'a ErasedRecord<'a>,
        ability: RecordAbility,
    ) -> BoxFuture<'a, Access> {
        Box::pin(self.allows(Some(user), record, ability))
    }

    fn can_view<'a>(&'a self, user: Option<&'a U>, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            let record = record.of_resource(self.slug());
            Ok(self.allows(user, &record, RecordAbility::View).await?.allowed())
        })
    }

    fn usable_scopes<'a>(
        &'a self,
        user: &'a U,
        accesses: &'a [&'a Exposure],
        scopes: BTreeSet<Scope>,
    ) -> BoxFuture<'a, BTreeSet<Scope>> {
        if self.related_resource().is_some() {
            return Box::pin(async { Ok(BTreeSet::new()) });
        }
        Box::pin(self.scopes_on_records(user, accesses, scopes))
    }

    fn revoke_ai_access<'a>(&'a self, user: &'a U, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Access> {
        Box::pin(async move {
            match (&self.parts.policy, self.related_resource()) {
                (Some(policy), None) => policy.granted(RecordMethod::RevokeAiAccess, user, record).await,
                _ => Ok(Access::from(false)),
            }
        })
    }
}
