//! Halogen's built-in actions, which every resource can add as it adds its own: they are types that
//! implement the same traits, typed by the resource, so a test runs them as
//! `call_action::<PostResource, DeleteAction>(post.id, ())`. A relation manager's rows and toolbar
//! take them too, with its own [`DetachAction`], [`DissociateAction`], [`DetachBulkAction`] and
//! [`DissociateBulkAction`], which unlink records from the owner that only the manager knows.

use std::any::{Any, TypeId, type_name};
use std::sync::Arc;

use laravel::auth::Access;
use serde_json::{Map, Value};

use super::{Action, ActionDefinition, ActionName, ActionResult, BulkAction};
use crate::form::FormData;
use crate::http::PanelUser;
use crate::relation_manager::{
    CreateAction, DetachAction, DetachBulkAction, DissociateAction, DissociateBulkAction, ManagerModal,
};
use crate::resource::{
    CreateWrite, DeleteWrite, ModelResource, RecordAbility, ReplacedCreate, ReplacedDelete, ReplacedSave, SaveWrite,
};
use crate::schema::BuiltinActionName;
use crate::{Color, Icon, ResourcePage};

/// Opens a record's edit page, for the users whom the policy's `update` allows.
#[derive(Debug)]
pub struct EditAction;

/// Opens a record's View page, for the users whom the policy's `view` allows, or its `update` when it
/// has no `view`.
#[derive(Debug)]
pub struct ViewAction;

/// Deletes a record, after the user confirms, for the users whom the policy's `delete` allows, then
/// goes to the list. The edit page shows it in its header. On a resource that
/// [soft-deletes](crate::SoftDeletes) its records, it puts the record in the trash at once, without
/// asking, and its toast stays until the user closes it, with a Restore for the users whom the
/// policy's `restore` allows; it doesn't show on a record in the trash.
#[derive(Debug)]
pub struct DeleteAction;

/// Deletes the selected records, after the user confirms, each under the policy's `delete`. It is
/// named `delete` among the bulk actions. On a resource that soft-deletes its records, it puts them in
/// the trash at once, offers to restore them as [`DeleteAction`] does, and refuses a record already
/// in the trash.
#[derive(Debug)]
pub struct DeleteBulkAction;

/// Creates a copy of a record through the resource's create form, for the users whom the policy's
/// `create` allows, after the user confirms, then goes to the copy's edit page. The copy starts from
/// the record's values of the form's fields, as its edit page shows them, without passwords, then
/// leaves out the definition's [`excluded_attributes`](ActionDefinition::excluded_attributes) and
/// takes what [`mutate_record_data_with`](ActionDefinition::mutate_record_data_with) changes. The
/// create's validation, hooks and [`RecordCreated`](crate::events::RecordCreated) follow, as for the
/// create page's save, so an invalid copy, such as one whose unique slug the record holds, is a
/// `422` that writes nothing. A has-many repeater's records stay the record's own.
///
/// ```ignore
/// actions.add_with::<ReplicateAction>(|definition| {
///     definition
///         .label("Duplicate as next month's meetup")
///         .excluded_attributes((Meetup::slides,))
///         .mutate_record_data_with(|data, meetup: &Meetup| data.insert(Meetup::starts_at, next_month(meetup.starts_at)))
/// })
/// ```
#[derive(Debug)]
pub struct ReplicateAction;

/// What a copy of a record of the model `M` leaves out and changes, which a
/// [`ReplicateAction`]'s definition sets.
pub struct Replica<M> {
    pub(super) excluded: Vec<&'static str>,
    pub(super) mutate: Option<BoxMutation<M>>,
}

impl<M> std::fmt::Debug for Replica<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Replica").finish_non_exhaustive()
    }
}

/// A copy's change to its values, from `mutate_record_data_with`.
type BoxMutation<M> = Box<dyn Fn(&mut FormData<M>, &M) + Send + Sync>;

impl<M> Default for Replica<M> {
    fn default() -> Self {
        Self {
            excluded: Vec::new(),
            mutate: None,
        }
    }
}

impl<M> Replica<M> {
    /// Whether the replica leaves out or changes anything, which only a `ReplicateAction` may.
    pub(super) fn is_set(&self) -> bool {
        !self.excluded.is_empty() || self.mutate.is_some()
    }

    /// The input of the copy of `record`, from `values`, the record's values of the form's fields:
    /// without the excluded columns, and as the mutation changes them.
    pub fn input(&self, mut values: Map<String, Value>, record: &M) -> Map<String, Value> {
        for column in &self.excluded {
            values.remove(*column);
        }
        let Some(mutate) = &self.mutate else {
            return values;
        };
        let mut data = FormData::from_values(values);
        mutate(&mut data, record);
        data.into_values()
    }
}

/// The action of a form [`Section`](crate::form::Section)'s footer that saves the section's fields alone, as in
/// `Section::new("Password").footer_actions([SaveSectionAction])`. The edit page shows it: it sends
/// the section's fields with the version that the page opened at, through the update that the
/// page's own save makes, under the same policy, validation, hooks and version check, and stays on
/// the edit page. The user's changes to the other fields stay in the form, unsaved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SaveSectionAction;

impl CreateAction {
    /// Creates the related record through `write` in place of the relation's insert, for this
    /// relation manager's header alone (S-AC-27), as in
    /// `actions.add_with::<CreateAction>(CreateAction::create_with(Self::reuse_tag))`. The related
    /// resource's own Create page keeps its write.
    ///
    /// The manager's write path still authorizes, validates, runs `mutate_before_create`, opens the
    /// transaction, then calls `write` with the form's valid values and the user, and runs the after
    /// hooks, the write events and the log. The record that `write` returns is related to the owner:
    /// attached through a `#[belongs_to_many]` relation, whose manager offers `AttachAction`, or with
    /// the owner's key in the data for the manager's `foreign_key`; a manager with neither fails to
    /// boot.
    pub fn create_with<M, U, F>(write: F) -> impl FnOnce(ManagerModal<M>) -> ManagerModal<M>
    where
        M: Send + 'static,
        U: Send + Sync + 'static,
        F: for<'a> CreateWrite<'a, M, U> + Send + Sync + 'static,
    {
        let write = ReplacedCreate::new(write);
        move |modal| modal.replace_write(Arc::new(write))
    }
}

impl EditAction {
    /// Saves the record through `write` in place of the model's update, where the action edits in a
    /// modal: a relation manager's rows and a simple resource's list (S-AC-27), as in
    /// `actions.add_with::<EditAction>(EditAction::save_with(Self::rename))`. A resource whose
    /// `EditAction` opens its edit page fails to boot with it: the page's save takes the resource's
    /// `save_record`.
    ///
    /// The write path still authorizes, checks the version, validates, runs `mutate_before_save`,
    /// opens the transaction, then calls `write` with the record as it is stored, the form's valid
    /// values and the user, and runs the after hooks, the write events and the log.
    pub fn save_with<M, U, F>(write: F) -> impl FnOnce(ActionDefinition<M>) -> ActionDefinition<M>
    where
        M: Send + 'static,
        U: Send + Sync + 'static,
        F: for<'a> SaveWrite<'a, M, U> + Send + Sync + 'static,
    {
        let write = ReplacedSave::new(write);
        move |mut definition| {
            definition.write = Some(Box::new(write));
            definition
        }
    }
}

impl DeleteAction {
    /// Deletes the record through `write` in place of the model's delete, for this action alone
    /// (S-AC-27), as in `actions.add_with::<DeleteAction>(DeleteAction::delete_with(Self::retire))`.
    ///
    /// The write path still authorizes, opens the transaction, runs `before_delete`, then calls
    /// `write` with the record and the user, and runs `after_delete`, `RecordDeleted` and the log.
    pub fn delete_with<M, U, F>(write: F) -> impl FnOnce(ActionDefinition<M>) -> ActionDefinition<M>
    where
        M: Send + 'static,
        U: Send + Sync + 'static,
        F: for<'a> DeleteWrite<'a, M, U> + Send + Sync + 'static,
    {
        let write = ReplacedDelete::new(write);
        move |mut definition| {
            definition.write = Some(Box::new(write));
            definition
        }
    }

    /// What a delete of a record of `R` answers once it has deleted it: its toast, the list, and on
    /// a resource that soft-deletes its records, the restore that undoes it.
    pub async fn deleted<R: ModelResource<User: PanelUser>>() -> laravel::Result<ActionResult> {
        let panel = crate::panel::current::<R::User>().await?;
        let result =
            ActionResult::success(panel.trans("resources.deleted", &[])).redirect(R::page_url(ResourcePage::Index)?);
        Ok(match R::SOFT_DELETES {
            true => result.undo::<super::RestoreAction>(),
            false => result,
        })
    }
}

/// The write that a record action's `save_with` or `delete_with` puts in place of the model's, typed by its resource.
pub(super) enum ReplacedWrite<R: ModelResource> {
    Save(ReplacedSave<R::Model, R::User>),
    Delete(ReplacedDelete<R::Model, R::User>),
}

impl<R: ModelResource> ReplacedWrite<R> {
    /// The write that the definition of the action `A` holds.
    ///
    /// # Panics
    ///
    /// When `A` is neither `EditAction` nor `DeleteAction`, or the write takes another model or user
    /// than the resource's.
    pub(super) fn new<A: 'static>(write: Box<dyn Any + Send + Sync>) -> Self {
        let action = type_name::<A>();
        let wrong_types = format!(
            "the write that `{action}` makes in place of the model's takes a `{}` and a `{}`, the resource's model and the panel's user",
            type_name::<R::Model>(),
            type_name::<R::User>()
        );
        if TypeId::of::<A>() == TypeId::of::<EditAction>() {
            return Self::Save(*write.downcast().unwrap_or_else(|_| panic!("{wrong_types}")));
        }
        if TypeId::of::<A>() == TypeId::of::<DeleteAction>() {
            return Self::Delete(*write.downcast().unwrap_or_else(|_| panic!("{wrong_types}")));
        }
        panic!(
            "the action `{action}` writes nothing to replace: only `EditAction` takes `save_with` and `DeleteAction` `delete_with`"
        )
    }
}

impl ActionName for EditAction {
    const NAME: &'static str = BuiltinActionName::Edit.as_str();
}

impl ActionName for ViewAction {
    const NAME: &'static str = BuiltinActionName::View.as_str();
}

impl ActionName for DeleteAction {
    const NAME: &'static str = BuiltinActionName::Delete.as_str();
}

impl ActionName for ReplicateAction {
    const NAME: &'static str = "replicate";
}

impl ActionName for DeleteBulkAction {
    const NAME: &'static str = BuiltinActionName::Delete.as_str();
}

impl ActionName for DetachAction {
    const NAME: &'static str = BuiltinActionName::Detach.as_str();
}

impl ActionName for DissociateAction {
    const NAME: &'static str = BuiltinActionName::Dissociate.as_str();
}

impl ActionName for DetachBulkAction {
    const NAME: &'static str = BuiltinActionName::Detach.as_str();
}

impl ActionName for DissociateBulkAction {
    const NAME: &'static str = BuiltinActionName::Dissociate.as_str();
}

impl<R: ModelResource> Action<R> for EditAction {
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        definition
            .icon(Icon::Pencil)
            .url_with(|record| R::page_url(ResourcePage::Edit(record)).ok())
    }

    async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
        R::check(user, record, RecordAbility::Update).await
    }

    async fn handle(record: &mut R::Model, _user: &R::User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none().redirect(R::page_url(ResourcePage::Edit(record))?))
    }
}

impl<R: ModelResource> Action<R> for ViewAction {
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        definition
            .icon(Icon::Eye)
            .url_with(|record| R::page_url(ResourcePage::View(record)).ok())
    }

    async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
        R::check(user, record, RecordAbility::View).await
    }

    async fn handle(record: &mut R::Model, _user: &R::User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none().redirect(R::page_url(ResourcePage::View(record))?))
    }
}

impl<R: ModelResource<User: PanelUser>> Action<R> for DeleteAction {
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        let definition = definition.icon(Icon::Trash).color(Color::Danger).destructive();
        // A delete that the trash keeps is undone from its toast, so it doesn't ask first (D40).
        match R::SOFT_DELETES {
            true => definition.visible_with(|record| !R::is_trashed(record)),
            false => definition.requires_confirmation(),
        }
    }

    async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
        if R::is_trashed(record) {
            return Ok(Access::deny_as_not_found());
        }
        R::check(user, record, RecordAbility::Delete).await
    }

    async fn handle(record: &mut R::Model, user: &R::User, _input: ()) -> laravel::Result<ActionResult> {
        R::delete(user, record).await?;
        Self::deleted::<R>().await
    }
}

impl<R: ModelResource> Action<R> for ReplicateAction {
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        definition.icon(Icon::Copy).requires_confirmation()
    }

    async fn authorize(user: &R::User, _record: &R::Model) -> laravel::Result<Access> {
        R::check_create(user).await
    }

    /// The resource makes the copy through its create form, rather than the action's run.
    async fn handle(_record: &mut R::Model, _user: &R::User, _input: ()) -> laravel::Result<ActionResult> {
        Err(laravel::Error::msg(
            "a `ReplicateAction` runs through its resource, which creates the copy",
        ))
    }
}

impl<R: ModelResource> BulkAction<R> for DeleteBulkAction {
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        let definition = definition
            .icon(Icon::Trash)
            .color(Color::Danger)
            .destructive()
            .deselect_records_after_completion();
        match R::SOFT_DELETES {
            true => definition,
            false => definition.requires_confirmation(),
        }
    }

    async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
        if R::is_trashed(record) {
            return Ok(Access::deny_as_not_found());
        }
        R::check(user, record, RecordAbility::Delete).await
    }

    async fn handle(record: &mut R::Model, user: &R::User, _input: &()) -> laravel::Result<()> {
        R::delete(user, record).await
    }
}

/// The error of a run of an action that unlinks a record from its owner outside the relation manager
/// that knows the owner.
fn unlinks_through_its_manager() -> laravel::Error {
    laravel::Error::msg("an action that unlinks a record runs through its relation manager, which knows the owner")
}

macro_rules! unlink_actions {
    ($($action:ty, $bulk:ty;)*) => {
        $(
            impl<R: ModelResource> Action<R> for $action {
                type Input = ();

                fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
                    definition
                        .icon(Icon::LinkOff)
                        .color(Color::Danger)
                        .requires_confirmation()
                        .destructive()
                }

                async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
                    R::check(user, record, RecordAbility::Update).await
                }

                /// The relation manager unlinks the record, rather than the action's run.
                async fn handle(_record: &mut R::Model, _user: &R::User, _input: ()) -> laravel::Result<ActionResult> {
                    Err(unlinks_through_its_manager())
                }
            }

            impl<R: ModelResource> BulkAction<R> for $bulk {
                type Input = ();

                fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
                    definition
                        .icon(Icon::LinkOff)
                        .color(Color::Danger)
                        .requires_confirmation()
                        .destructive()
                        .deselect_records_after_completion()
                }

                async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
                    R::check(user, record, RecordAbility::Update).await
                }

                /// The relation manager unlinks the records, rather than the action's run.
                async fn handle(_record: &mut R::Model, _user: &R::User, _input: &()) -> laravel::Result<()> {
                    Err(unlinks_through_its_manager())
                }
            }
        )*
    };
}

unlink_actions! {
    DetachAction, DetachBulkAction;
    DissociateAction, DissociateBulkAction;
}

/// Asserts that an action named `name`, of the type `A`, doesn't take the name of a built-in action
/// that it isn't, which the renderer would show as the built-in.
///
/// # Panics
///
/// When it does.
pub(super) fn assert_not_builtin<A: 'static>(name: &str) {
    let builtins = [
        TypeId::of::<EditAction>(),
        TypeId::of::<ViewAction>(),
        TypeId::of::<DeleteAction>(),
        TypeId::of::<DeleteBulkAction>(),
        TypeId::of::<crate::export::ExportBulkAction>(),
        TypeId::of::<DetachAction>(),
        TypeId::of::<DissociateAction>(),
        TypeId::of::<DetachBulkAction>(),
        TypeId::of::<DissociateBulkAction>(),
        TypeId::of::<super::RestoreAction>(),
        TypeId::of::<super::RestoreBulkAction>(),
        TypeId::of::<super::ForceDeleteAction>(),
        TypeId::of::<super::ForceDeleteBulkAction>(),
    ];
    assert!(
        builtins.contains(&TypeId::of::<A>()) || BuiltinActionName::ALL.iter().all(|builtin| builtin.as_str() != name),
        "the action `{name}` takes the name of a built-in action: rename its type",
    );
}
