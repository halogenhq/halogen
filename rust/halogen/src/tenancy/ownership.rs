//! Whose a resource's records are in a panel with tenants, which `#[halogen::resource]` declares:
//! the tenant's own, through a column that holds its key (`tenant_ownership_relationship =
//! Post::publication_id`), a parent record that a tenant owns (`= Comment::post`) or a join table to
//! the tenants (`= Venue::publications`); or every tenant's, with `without_tenant_scope`.
//!
//! The resource's generated code puts the tenant's condition on each of its queries, before its
//! `query` hook, and writes the tenant into what it creates. The panel's boot checks that every
//! resource of a panel with tenants declared its ownership, and that what it declared holds there.
//!
//! laravel-rust has no global scopes, so a record owned through its parent reads its parent's
//! condition from the owners that the tenant-owned resources register for their models as they are
//! built, by model: [`register_owner`] and [`owner_of`].

use std::any::{Any, TypeId, type_name};
use std::collections::HashMap;
use std::sync::{LazyLock, RwLock};

use serde_json::Value;

use crate::form::Form;
use crate::panel::AnyPanel;
use crate::resource::BoxFuture;
use crate::table::Table;

/// Whose a resource's records are in a panel with tenants, as `#[halogen::resource]` declares it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TenantOwnership {
    /// The resource declares nothing, which only a panel without tenants takes.
    Undeclared,
    /// `without_tenant_scope`: every tenant shares the records, as Filament's
    /// `$isScopedToTenant = false`.
    Shared,
    /// A resource over a [record store](crate::store::RecordStore), whose store keeps to the request's
    /// tenant itself, reading it with [`key`](crate::tenancy::key).
    Store,
    /// Each record belongs to a tenant of the type `tenant`, `by` a column, a parent or a join table.
    Owned {
        /// The tenants' model.
        tenant: TenantType,
        /// What holds the record's tenant.
        by: Ownership,
    },
}

/// The model of a panel's tenants, by its type and its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TenantType {
    pub(crate) id: TypeId,
    pub(crate) name: &'static str,
}

impl TenantType {
    /// The tenants of the type `T`.
    pub fn of<T: 'static>() -> Self {
        Self {
            id: TypeId::of::<T>(),
            name: crate::boot::short_name::<T>(),
        }
    }
}

/// What holds the tenant of a tenant-owned record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ownership {
    /// A column that holds the tenant's key, such as `publication_id`.
    Column(&'static str),
    /// A `#[belongs_to]` relation, such as `post`, to a record of the model `model` that a tenant owns.
    Parent {
        /// The relation's name.
        relation: &'static str,
        /// The parent's model.
        model: TypeId,
        /// The parent's model's name.
        model_name: &'static str,
    },
    /// A `#[belongs_to_many]` relation to the tenants, such as `publications`, whose join table links
    /// the record to each tenant that shares it.
    Pivot(&'static str),
}

impl Ownership {
    /// How the problems name it: `the column `publication_id``, `the relation `post``.
    fn describe(self) -> String {
        match self {
            Self::Column(column) => format!("the column `{column}`"),
            Self::Parent { relation, .. } => format!("its parent `{relation}`"),
            Self::Pivot(relation) => format!("the join table of `{relation}`"),
        }
    }
}

/// What a tenant-owned resource registers for its model `M`, as the generated code types it: the
/// condition `C` that keeps the request's tenant's records, the change to a create `B` that writes
/// the tenant in, and what links a created record to the tenant through a join table.
pub struct ModelOwner<M, C, B> {
    /// The condition of the request's tenant's records, or none when no tenant was identified.
    pub condition: fn() -> Option<C>,
    /// Writes the request's tenant into a create.
    pub fill: fn(B) -> laravel::Result<B>,
    /// Links a created record to the request's tenant, when a join table holds its owners.
    pub attach: for<'a> fn(&'a M) -> BoxFuture<'a, ()>,
}

impl<M, C, B> std::fmt::Debug for ModelOwner<M, C, B> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ModelOwner").finish_non_exhaustive()
    }
}

impl<M, C, B> Clone for ModelOwner<M, C, B> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M, C, B> Copy for ModelOwner<M, C, B> {}

/// A model's owner, as its first tenant-owned resource registered it.
struct Registered {
    resource: &'static str,
    /// The tenants' type, as `type_name` names it, which the request's tenant is compared with.
    tenant: &'static str,
    by: Ownership,
    owner: Box<dyn Any + Send + Sync>,
}

static OWNERS: LazyLock<RwLock<HashMap<TypeId, Registered>>> = LazyLock::new(RwLock::default);

/// Registers how the tenant-owned resource `resource` owns the records of its model `M` for the
/// tenants of the type `T`, which a resource owned through a record of `M`, and a relation manager
/// or a shared resource that creates one, read back with [`owner_of`]. The problem, when another
/// resource registered `M` with other tenants or another ownership, which the resource's boot
/// reports.
pub fn register_owner<M: 'static, T: 'static, C: 'static, B: 'static>(
    resource: &'static str,
    by: Ownership,
    owner: ModelOwner<M, C, B>,
) -> Option<String> {
    let mut owners = OWNERS.write().unwrap_or_else(|poisoned| poisoned.into_inner());
    let tenant = type_name::<T>();
    match owners.get(&TypeId::of::<M>()) {
        Some(registered) if registered.tenant == tenant && registered.by == by => None,
        Some(registered) => Some(format!(
            "{resource} owns its `{}` records by {}, which {} owns by {}: a model's records have one owner in \
             every panel",
            crate::boot::short_name::<M>(),
            by.describe(),
            registered.resource,
            registered.by.describe(),
        )),
        None => {
            owners.insert(
                TypeId::of::<M>(),
                Registered {
                    resource,
                    tenant,
                    by,
                    owner: Box::new(owner),
                },
            );
            None
        }
    }
}

/// The owner of the records of `M` that a tenant-owned resource registered, when it owns them for
/// the tenants of the type `T`, or with `None`, for the request's tenant's type. None when no
/// resource registered `M` for them, or no tenant was identified.
pub fn owner_of<M: 'static, C: 'static, B: 'static>(tenant: Option<&str>) -> Option<ModelOwner<M, C, B>> {
    let current = crate::tenancy::current();
    let tenant = match tenant {
        Some(tenant) => tenant.to_owned(),
        None => current?.model,
    };
    let owners = OWNERS.read().unwrap_or_else(|poisoned| poisoned.into_inner());
    let registered = owners.get(&TypeId::of::<M>())?;
    (registered.tenant == tenant)
        .then(|| registered.owner.downcast_ref::<ModelOwner<M, C, B>>().copied())
        .flatten()
}

/// The problems of a tenant-owned resource that its `new` finds: a form field, a filter or a column
/// that writes or filters what holds the tenant, `owning` (the column, or the join table's relation,
/// with the relations whose key the column is), which the panel sets from the request's tenant and
/// never lets a user choose; a resource owned through a parent that no `#[belongs_to]` relation
/// reaches, when `owning` is empty; and a unique field of a resource owned through a parent, whose
/// table holds no tenant to scope the check by.
pub fn tenant_problems<M: 'static>(
    resource: &str,
    ownership: TenantOwnership,
    owning: &[&str],
    form: &Form<M>,
    table: &Table<M>,
) -> Vec<String> {
    let TenantOwnership::Owned { by, .. } = ownership else {
        return Vec::new();
    };
    let mut problems = Vec::new();
    if let Ownership::Parent { relation, .. } = by {
        if owning.is_empty() {
            problems.push(format!(
                "{resource} is owned through `{relation}`, which isn't a `#[belongs_to]` relation: a record is owned \
                 through the one parent record that its foreign key names"
            ));
        }
        for field in form
            .fields()
            .filter(|field| field.is_unique() && !field.has_unique_in())
        {
            problems.push(format!(
                "{resource} checks that `{}` is unique, across every tenant, since its records are owned through \
                 `{relation}`: own them by a column of the tenant's key, or check the value with a rule of its own",
                field.name(),
            ));
        }
        return problems;
    }
    let what = by.describe();
    for field in form.fields().filter(|field| owning.contains(&field.name())) {
        problems.push(format!(
            "{resource}'s form field `{}` writes {what}, which holds the record's tenant: the panel writes it from the \
             request's tenant, so remove the field",
            field.name(),
        ));
    }
    for column in table.iter_columns() {
        let writes = column.is_editable() && owning.contains(&column.name());
        let searches = (column.is_searchable() || column.is_searchable_individually())
            && column.search_columns().iter().any(|name| owning.contains(name));
        if writes || searches {
            problems.push(format!(
                "{resource}'s column `{}` {} {what}, which holds the record's tenant: the list already keeps to the \
                 request's tenant, so drop the column's {}",
                column.name(),
                if writes { "writes" } else { "searches" },
                if writes { "editing" } else { "search" },
            ));
        }
    }
    for filter in table.to_schema().filters {
        let relation = filter
            .props
            .get("relationship")
            .and_then(|relationship| relationship.get("name"))
            .and_then(Value::as_str);
        let constraints = filter
            .props
            .get("constraints")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|constraint| constraint.get("name").and_then(Value::as_str));
        let filters = owning.contains(&filter.name.as_str())
            || relation.is_some_and(|relation| owning.contains(&relation))
            || constraints.into_iter().any(|name| owning.contains(&name));
        if filters {
            problems.push(format!(
                "{resource}'s filter `{}` filters by {what}, which holds the record's tenant: the list already keeps \
                 to the request's tenant, so remove the filter",
                filter.name,
            ));
        }
    }
    problems
}

/// A resource of a panel, as the panel's ownership checks see it.
pub(crate) struct PanelResource<'a> {
    pub(crate) slug: &'a str,
    pub(crate) model: TypeId,
    pub(crate) ownership: TenantOwnership,
}

/// The problems of the ownership of a panel's resources: in a panel with tenants, a resource that
/// declared none; a tenant-owned resource in a panel without tenants or with tenants of another
/// type; and a resource owned through a parent whose model no tenant-owned resource of the panel
/// holds.
pub(crate) fn panel_problems<U>(panel: &AnyPanel<U>) -> Vec<String> {
    let resources: Vec<PanelResource<'_>> = panel
        .resources
        .iter()
        .map(|resource| PanelResource {
            slug: resource.identity().slug(),
            model: resource.identity().model(),
            ownership: resource
                .tenancy()
                .map_or(TenantOwnership::Undeclared, |tenancy| tenancy.tenant_ownership()),
        })
        .collect();
    problems(panel.tenancy.model(), &resources)
}

fn problems(tenants: Option<(TypeId, &'static str)>, resources: &[PanelResource<'_>]) -> Vec<String> {
    let mut problems = Vec::new();
    for resource in resources {
        let slug = resource.slug;
        match (resource.ownership, tenants) {
            (TenantOwnership::Undeclared, Some((_, tenants))) => problems.push(format!(
                "the `{slug}` resource doesn't say whose its records are, in a panel whose tenants are `{tenants}`: \
                 own them with `tenant = {tenants}, tenant_ownership_relationship = ..`, or share them between every \
                 tenant with `without_tenant_scope`"
            )),
            (TenantOwnership::Owned { tenant, .. }, None) => problems.push(format!(
                "the `{slug}` resource's records belong to a `{}`, and the panel has no tenants: name them with \
                 `.tenant::<{}>()`, or remove `tenant` from the resource",
                tenant.name, tenant.name,
            )),
            (TenantOwnership::Owned { tenant, .. }, Some((id, tenants))) if tenant.id != id => {
                problems.push(format!(
                    "the `{slug}` resource's records belong to a `{}`, and the panel's tenants are `{tenants}`",
                    tenant.name,
                ));
            }
            (
                TenantOwnership::Owned {
                    tenant,
                    by:
                        Ownership::Parent {
                            relation,
                            model,
                            model_name,
                        },
                },
                Some(_),
            ) => {
                let owned = resources.iter().any(|parent| {
                    parent.model == model
                        && matches!(parent.ownership, TenantOwnership::Owned { tenant: parent_tenant, .. } if parent_tenant == tenant)
                });
                if !owned {
                    problems.push(format!(
                        "the `{slug}` resource's records are owned through `{relation}`, and the panel has no resource \
                         of `{model_name}` whose records a `{}` owns: add one, whose condition the records keep to",
                        tenant.name,
                    ));
                }
            }
            _ => {}
        }
    }
    problems
}

/// The key of the request's tenant and its type, which a cached widget's key holds, so that two
/// tenants never share its data.
pub(crate) fn cache_scope() -> Option<(String, Value)> {
    let current = crate::tenancy::current()?;
    let key = laravel::context::get_hidden::<Value>(super::KEY)?;
    Some((current.model, key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::TextInput;
    use crate::model_column::fixtures::Post;
    use crate::table::{SelectFilter, TextColumn, ToggleColumn};

    struct Publication;
    struct Team;
    struct Comment;

    const POST_ID: TypeId = TypeId::of::<Post>();

    fn owned_by(by: Ownership) -> TenantOwnership {
        TenantOwnership::Owned {
            tenant: TenantType::of::<Publication>(),
            by,
        }
    }

    fn resource(slug: &'static str, model: TypeId, ownership: TenantOwnership) -> PanelResource<'static> {
        PanelResource { slug, model, ownership }
    }

    fn publications() -> Option<(TypeId, &'static str)> {
        Some((TypeId::of::<Publication>(), "Publication"))
    }

    fn through_post() -> TenantOwnership {
        owned_by(Ownership::Parent {
            relation: "post",
            model: POST_ID,
            model_name: "Post",
        })
    }

    #[test]
    fn a_resource_of_a_tenant_panel_declares_whose_its_records_are() {
        let problems = problems(
            publications(),
            &[
                resource("posts", POST_ID, owned_by(Ownership::Column("publication_id"))),
                resource("staff", TypeId::of::<Team>(), TenantOwnership::Shared),
                resource("media", TypeId::of::<Team>(), TenantOwnership::Store),
                resource("redirects", TypeId::of::<Comment>(), TenantOwnership::Undeclared),
            ],
        );
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].starts_with("the `redirects` resource doesn't say whose its records are"));
        assert!(problems[0].contains("without_tenant_scope"));
    }

    #[test]
    fn a_tenant_owned_resource_needs_the_panels_tenants() {
        let posts = [resource(
            "posts",
            POST_ID,
            owned_by(Ownership::Column("publication_id")),
        )];
        let without = problems(None, &posts);
        assert_eq!(without.len(), 1);
        assert!(without[0].contains("the panel has no tenants: name them with `.tenant::<Publication>()`"));
        let other = problems(Some((TypeId::of::<Team>(), "Team")), &posts);
        assert_eq!(other.len(), 1);
        assert!(other[0].ends_with("the panel's tenants are `Team`"));
        assert!(problems(None, &[resource("staff", POST_ID, TenantOwnership::Shared)]).is_empty());
    }

    #[test]
    fn a_record_owned_through_its_parent_needs_the_parents_tenant_owned_resource() {
        let comments = resource("comments", TypeId::of::<Comment>(), through_post());
        let alone = problems(publications(), &[comments]);
        assert_eq!(alone.len(), 1);
        assert!(alone[0].contains("the panel has no resource of `Post` whose records a `Publication` owns"));
        let shared_posts = problems(
            publications(),
            &[
                resource("posts", POST_ID, TenantOwnership::Shared),
                resource("comments", TypeId::of::<Comment>(), through_post()),
            ],
        );
        assert_eq!(shared_posts.len(), 1, "a shared parent owns nothing");
        let owned_posts = problems(
            publications(),
            &[
                resource("posts", POST_ID, owned_by(Ownership::Column("publication_id"))),
                resource("comments", TypeId::of::<Comment>(), through_post()),
            ],
        );
        assert!(owned_posts.is_empty(), "{owned_posts:?}");
    }

    #[test]
    fn nothing_writes_or_filters_the_ownership_column() {
        // `title` stands for the ownership column.
        let form = Form::<Post>::new().components((TextInput::new(Post::BODY), TextInput::new(Post::TITLE)));
        let table = Table::<Post>::new()
            .columns((
                TextColumn::new(Post::BODY).searchable(),
                TextColumn::new(Post::TITLE).searchable(),
                ToggleColumn::new(Post::PUBLISHED),
            ))
            .filters([SelectFilter::new(Post::TITLE).options([("forge", "The Forge")])]);
        let problems = tenant_problems(
            "PostResource",
            owned_by(Ownership::Column("title")),
            &["title"],
            &form,
            &table,
        );
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(problems[0].starts_with("PostResource's form field `title` writes the column"));
        assert!(problems[1].starts_with("PostResource's column `title` searches"));
        assert!(problems[2].starts_with("PostResource's filter `title` filters"));
        assert!(
            tenant_problems("PostResource", TenantOwnership::Shared, &["title"], &form, &table).is_empty(),
            "a shared resource's columns are its own"
        );
    }

    #[test]
    fn a_record_owned_through_its_parent_checks_nothing_unique_and_needs_a_belongs_to_relation() {
        // `title` stands for the parent's foreign key, which the form writes.
        let form = Form::<Post>::new().components((TextInput::new(Post::BODY).unique(), TextInput::new(Post::TITLE)));
        let table = Table::<Post>::new();
        let problems = tenant_problems("CommentResource", through_post(), &["title"], &form, &table);
        assert_eq!(
            problems.len(),
            1,
            "the parent's foreign key is the form's to write: {problems:?}"
        );
        assert!(problems[0].starts_with("CommentResource checks that `body` is unique, across every tenant"));
        let unrelated = tenant_problems("CommentResource", through_post(), &[], &Form::<Post>::new(), &table);
        assert_eq!(unrelated.len(), 1);
        assert!(unrelated[0].contains("which isn't a `#[belongs_to]` relation"));
    }

    #[test]
    fn a_model_has_one_owner() {
        struct Owned;
        fn condition() -> Option<&'static str> {
            Some("publication_id = 1")
        }
        fn fill(create: Vec<&'static str>) -> laravel::Result<Vec<&'static str>> {
            Ok(create)
        }
        fn attach(_: &Owned) -> BoxFuture<'_, ()> {
            Box::pin(async { Ok(()) })
        }
        let owner = ModelOwner::<Owned, &'static str, Vec<&'static str>> {
            condition,
            fill,
            attach,
        };
        let column = Ownership::Column("publication_id");
        assert_eq!(
            register_owner::<Owned, Publication, _, _>("PostResource", column, owner),
            None
        );
        assert_eq!(
            register_owner::<Owned, Publication, _, _>("DraftResource", column, owner),
            None,
            "a second resource of the model owns it alike"
        );
        let problem = register_owner::<Owned, Team, _, _>("TeamPostResource", column, owner).unwrap();
        assert!(problem.starts_with("TeamPostResource owns its `Owned` records by the column `publication_id`"));
        let found = owner_of::<Owned, &'static str, Vec<&'static str>>(Some(type_name::<Publication>())).unwrap();
        assert_eq!((found.condition)(), Some("publication_id = 1"));
        assert!(owner_of::<Owned, &'static str, Vec<&'static str>>(Some(type_name::<Team>())).is_none());
        assert!(
            owner_of::<Owned, &'static str, Vec<&'static str>>(None).is_none(),
            "no tenant was identified"
        );
    }
}
