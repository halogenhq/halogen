//! A relation manager over the records of a nested resource, which
//! [`RelationManagers::resource`](super::RelationManagers::resource) adds: bound to an owner record, it is the
//! nested resource under that record, with its table, actions and policy, so the manager and the nested list
//! show and do the same.

use std::any::TypeId;
use std::sync::{Arc, OnceLock};

use laravel::model::Model;
use serde::Serialize;
use serde_json::{Map, Value};

use super::ManagerAction;
use crate::page::NestedResource;
use crate::resource::engine::finders::route_key_of;
use crate::resource::engine::managers::{BoundRelation, ManagesRelation, exchange_actions};
use crate::resource::{
    BoxFuture, ErasedRecord, ModelResource, Narrowing, PanelFilters, ParentRecord, Resource, ResourceAbility,
    ResourceActions, ResourceActivityLog, ResourceAuthorization, ResourceCapabilities, ResourceDiscussions,
    ResourceExports, ResourceGlobalSearch, ResourceIdentity, ResourceImports, ResourceNavigation, ResourceReads,
    ResourceSchema, ResourceTenancy, ResourceWrites, Sealed, bind_parent, key_segment,
};
use crate::schema::{ActionItem, Icon, SelectOption};
use crate::{Badge, PanelUser};

/// The manager over the nested resource `N`, which the panel registers under its parent.
pub(super) struct NestedManager<N> {
    // Built on first use, since building `N` builds its parent's resource, whose managers build this one.
    resource: OnceLock<N>,
}

impl<N: NestedResource + Default> NestedManager<N> {
    pub(super) fn new() -> Self {
        Self {
            resource: OnceLock::new(),
        }
    }

    fn resource(&self) -> &N {
        self.resource.get_or_init(N::default)
    }
}

impl<N, U> ManagesRelation<U> for NestedManager<N>
where
    N: NestedResource<User = U> + Resource<U> + Default,
    <N::Parent as ModelResource>::Model: Model + Serialize + Clone,
    U: PanelUser,
{
    fn relationship(&self) -> &'static str {
        N::RELATION
    }

    fn owner_model(&self) -> TypeId {
        TypeId::of::<<N::Parent as ModelResource>::Model>()
    }

    fn related_model(&self) -> TypeId {
        TypeId::of::<N::Model>()
    }

    fn problems(&self) -> &[String] {
        &[]
    }

    fn title(&self) -> String {
        self.resource().navigation().navigation_label()
    }

    fn icon(&self) -> Option<Icon> {
        self.resource().navigation().navigation_icon()
    }

    fn has_badge(&self) -> bool {
        false
    }

    fn has_visibility(&self) -> bool {
        false
    }

    // The nested resource is a resource of the panel too, whose boot asks for what its parts need.
    fn queued_actions(&self) -> Vec<String> {
        Vec::new()
    }

    fn lists_nested_resource(&self) -> bool {
        true
    }

    fn has_imported_rows_table(&self) -> BoxFuture<'_, bool> {
        Box::pin(async { Ok(true) })
    }

    fn imported_rows_connection(&self) -> Option<&'static str> {
        None
    }

    fn prune_imported_rows<'a>(&'a self, _imports: &'a [String]) -> BoxFuture<'a, ()> {
        Box::pin(async { Ok(()) })
    }

    // `related` is the panel's nested resource, which the owner's record binds as the parent's pages bind it, so its
    // URLs and its write events name the owner's path.
    fn bind<'a>(
        &'a self,
        owner: &ErasedRecord<'_>,
        related: &'a dyn Resource<U>,
    ) -> laravel::Result<Box<dyn BoundRelation<U> + 'a>> {
        if related.identity().parent_model() != Some(self.owner_model()) {
            return Err(laravel::Error::msg(format!(
                "the relation manager of `{}` binds the resource `{}`, which isn't nested under `{}`",
                N::RELATION,
                related.identity().slug(),
                owner.resource(),
            )));
        }
        let parent: &<N::Parent as ModelResource>::Model = owner.downcast_ref()?;
        let key = route_key_of(parent)?;
        let path = format!("{}/{}", owner.resource(), key_segment(&key));
        let slug = related.identity().slug();
        bind_parent(slug, &key, &format!("{path}/{slug}"));
        let resource = related.nest(ParentRecord {
            record: ErasedRecord::owned(owner.resource(), parent.clone()),
            path,
            breadcrumbs: Vec::new(),
        })?;
        Ok(Box::new(Nested { resource }))
    }
}

/// The nested resource under the owner's record, which answers as the manager.
struct Nested<U> {
    resource: Arc<dyn Resource<U>>,
}

impl<U> Sealed for Nested<U> {}

#[warn(clippy::missing_trait_methods)]
impl<U: PanelUser> Resource<U> for Nested<U> {
    fn identity(&self) -> &dyn ResourceIdentity<U> {
        self.resource.identity()
    }
}

#[warn(clippy::missing_trait_methods)]
impl<U: PanelUser> ResourceCapabilities<U> for Nested<U> {
    fn navigation(&self) -> &dyn ResourceNavigation<U> {
        self.resource.navigation()
    }

    fn schema(&self) -> &dyn ResourceSchema<U> {
        self.resource.schema()
    }

    fn reads(&self) -> &dyn ResourceReads<U> {
        self.resource.reads()
    }

    fn authorization(&self) -> &dyn ResourceAuthorization<U> {
        self.resource.authorization()
    }

    fn actions(&self) -> &dyn ResourceActions<U> {
        self.resource.actions()
    }

    fn writes(&self) -> Option<&dyn ResourceWrites<U>> {
        self.resource.writes()
    }

    fn exports(&self) -> Option<&dyn ResourceExports<U>> {
        self.resource.exports()
    }

    fn imports(&self) -> Option<&dyn ResourceImports<U>> {
        self.resource.imports()
    }

    fn global_search(&self) -> Option<&dyn ResourceGlobalSearch<U>> {
        self.resource.global_search()
    }

    fn tenancy(&self) -> Option<&dyn ResourceTenancy> {
        self.resource.tenancy()
    }

    fn activity_log(&self) -> Option<&dyn ResourceActivityLog<U>> {
        self.resource.activity_log()
    }

    fn discussions(&self) -> Option<&dyn ResourceDiscussions<U>> {
        self.resource.discussions()
    }

    #[cfg(feature = "dev-mcp")]
    fn development(&self) -> Option<&dyn crate::resource::ResourceDevelopment<U>> {
        self.resource.development()
    }

    fn lens(&self, name: &str) -> Option<Arc<dyn Resource<U>>> {
        self.resource.lens(name)
    }

    fn nest(&self, parent: ParentRecord) -> laravel::Result<Arc<dyn Resource<U>>> {
        self.resource.nest(parent)
    }

    fn add_filters(&self, filters: PanelFilters) -> Option<Arc<dyn Resource<U>>> {
        self.resource.add_filters(filters)
    }
}

// The nested list's header creates, exports and imports; its records belong to the owner, so nothing links them.
impl<U: PanelUser> BoundRelation<U> for Nested<U> {
    fn badge(&self) -> BoxFuture<'_, Option<Badge>> {
        Box::pin(async { Ok(None) })
    }

    fn is_visible(&self) -> bool {
        true
    }

    fn header_actions_for<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Vec<ActionItem>> {
        Box::pin(async move {
            let authorization = self.resource.authorization();
            let mut items = Vec::new();
            if self.resource.writes().is_some() && authorization.can_create(user).await? {
                let model_label = self.resource.identity().model_label();
                items.push(ActionItem::from(ManagerAction::Create.to_schema(&model_label)));
            }
            items.extend(exchange_actions(
                self.resource.exports().is_some() && authorization.can(user, ResourceAbility::Export).await?,
                self.resource.imports().is_some() && authorization.can(user, ResourceAbility::Import).await?,
            ));
            Ok(items)
        })
    }

    fn link<'a>(
        &'a self,
        _user: &'a U,
        _action: &'a str,
        _keys: &'a [String],
        _input: &'a Map<String, Value>,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async { Err(laravel::abort(404)) })
    }

    fn linkable<'a>(
        &'a self,
        _user: &'a U,
        _action: &'a str,
        _search: Option<&'a str>,
    ) -> BoxFuture<'a, Vec<SelectOption>> {
        Box::pin(async { Err(laravel::abort(404)) })
    }

    fn linkable_table<'a>(&'a self, _user: &'a U, _action: &'a str) -> BoxFuture<'a, Narrowing> {
        Box::pin(async { Err(laravel::abort(404)) })
    }

    fn add_join_rows<'a>(&'a self, _user: &'a U, _records: &'a mut Value) -> BoxFuture<'a, ()> {
        Box::pin(async { Ok(()) })
    }
}
