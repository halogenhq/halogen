use std::future::Future;

use laravel::auth::Access;

use crate::ResourcePage;
use crate::schema;

/// The model and the user of a resource, which its actions are typed by.
/// `#[halogen::resource]` implements it.
pub trait ModelResource: Send + Sync + 'static {
    /// The model whose records the resource manages.
    type Model: Send + Sync + 'static;
    /// The panel's user, whom the policy checks.
    type User: Send + Sync + 'static;

    /// Whether `user` may `ability` `record` under the resource's policy, which the built-in actions
    /// ask.
    fn check(
        user: &Self::User,
        record: &Self::Model,
        ability: RecordAbility,
    ) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Whether `user` may create a record under the resource's policy.
    fn check_create(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Whether `user` may copy `record` under the resource's policy: its `view` and its `create`, then its optional
    /// `replicate`, which [`ReplicateAction`](crate::action::ReplicateAction) asks.
    fn check_replicate(
        user: &Self::User,
        record: &Self::Model,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        async move {
            let viewed = Self::check(user, record, RecordAbility::View).await?;
            if viewed.allowed() {
                Self::check_create(user).await
            } else {
                Ok(viewed)
            }
        }
    }

    /// Whether `user` may export the resource's records, [`ResourceAbility::Export`], which
    /// [`ExportBulkAction`](crate::export::ExportBulkAction) asks. Denied unless the resource says
    /// otherwise, as a relation manager's records can't be exported.
    fn check_export(user: &Self::User) -> impl Future<Output = laravel::Result<Access>> + Send {
        let _ = user;
        async { Ok(Access::deny_as_not_found()) }
    }

    /// The URL of `page` in the request's panel, where the built-in actions redirect: the list, the
    /// create page, or a record's edit or View page.
    fn page_url(page: ResourcePage<'_, Self::Model>) -> laravel::Result<String>;

    /// Deletes `record` through the model, so that its hooks and events run, and dispatches
    /// [`RecordDeleted`](crate::events::RecordDeleted). A resource that [soft-deletes](SoftDeletes)
    /// its records sets the record's deletion time instead, which puts it in the trash.
    fn delete(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Whether the resource [soft-deletes](SoftDeletes) its records, which makes its built-in delete
    /// actions undoable: they skip their confirmation and offer to restore what they deleted.
    const SOFT_DELETES: bool = false;

    /// Whether `record` is in the trash: deleted by a resource that soft-deletes its records. Never
    /// for one that doesn't.
    fn is_trashed(record: &Self::Model) -> bool {
        let _ = record;
        false
    }
}

/// A resource that soft-deletes its records, as `#[halogen::resource(soft_deletes = Post::deleted_at)]`
/// declares it: its delete sets the column to the time of the delete, its lists leave such records out
/// unless a [`TrashedFilter`](crate::table::TrashedFilter) asks for them, and
/// [`RestoreAction`](crate::action::RestoreAction) and
/// [`ForceDeleteAction`](crate::action::ForceDeleteAction) bring a record back or delete it for good,
/// under the policy's `restore` and `force_delete`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` doesn't soft-delete its records",
    label = "restoring a record and deleting it for good need a resource that soft-deletes its records",
    note = "name the column of the deletion time, a nullable timestamp, as in \
            `#[halogen::resource(model = Post, policy = PostPolicy, soft_deletes = Post::deleted_at)]`"
)]
pub trait SoftDeletes: ModelResource {
    /// Takes `record` out of the trash through the model's setter of its deletion time, so that its
    /// hooks and events run, and dispatches [`RecordUpdated`](crate::events::RecordUpdated).
    fn restore(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Deletes `record` from the database through the model, so that its hooks and events run, and
    /// dispatches [`RecordDeleted`](crate::events::RecordDeleted).
    fn force_delete(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<()>> + Send;
}

/// What a policy lets a user do with a resource's records as a whole, which [`ResourceAuthorization::can`](super::ResourceAuthorization::can) asks:
/// the policy's `view_any` and `create`, and its optional `export` and `import`, `pub fn export(user: &User)`
/// and `pub fn import(user: &User)`, which return what `view_any` returns; without one of those, the ability
/// takes its default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResourceAbility {
    /// List the records: the policy's `view_any`.
    ViewAny,
    /// Create a record: the policy's `create`.
    Create,
    /// Download the list's records, or the selected ones: the policy's `view_any`, then its
    /// `export`, if any.
    Export,
    /// Write records from a file: the policy's `import`, or else its `create`, or its `view_any`
    /// for an import that only updates records. Each row is authorized again as the save it makes.
    Import,
}

/// What a policy lets a user do to a record, which [`ModelResource::check`] asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecordAbility {
    /// The policy's `view`, or its `update` when it has no `view`.
    View,
    /// The policy's `update`.
    Update,
    /// The policy's `delete`.
    Delete,
    /// The policy's `restore`, which a resource that soft-deletes its records requires.
    Restore,
    /// The policy's `force_delete`, which a resource that soft-deletes its records requires.
    ForceDelete,
}

/// The bound that `#[halogen::resource]` puts on a policy that lacks one of the methods a resource
/// authorizes with, so that the missing method is one error that names them all. No type
/// implements it.
#[diagnostic::on_unimplemented(
    message = "`{Self}` lacks a method that `#[halogen::resource]` authorizes with",
    label = "this policy needs `view_any`, `create`, `update` and `delete`",
    note = "a resource's policy has `pub fn view_any(user: &User)`, `pub fn create(user: &User)`, \
            `pub fn update(user: &User, record: &Post)` and `pub fn delete(user: &User, record: &Post)`, and for its \
            View page `pub fn view(user: &User, record: &Post)`, which `update` stands for when it lacks one",
    note = "a resource with `soft_deletes` also has `pub fn restore(user: &User, record: &Post)` and \
            `pub fn force_delete(user: &User, record: &Post)`",
    note = "a resource whose table is `reorderable` also has `pub fn reorder(user: &User)`",
    note = "each returns `bool`, `Access`, or a `laravel::Result` of either, and may be `async`"
)]
pub trait ResourcePolicy: sealed::Sealed {}

mod sealed {
    pub trait Sealed {}
}

/// What the policy lets a user do to a record, among the abilities that a page shows.
pub type Abilities = Vec<schema::props::RecordAbility>;
