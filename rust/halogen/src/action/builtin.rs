use std::any::TypeId;
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::auth::Access;
use laravel::model::Column;
use serde_json::{Map, Value};

use super::definition::{ActionSpec, ForUser, default_label};
use super::{ActionDefinition, ActionName, ActionOf, ActionResult, BulkActionOf};
use crate::form::{ByRelation, relation_name};
use crate::relation_manager::{
    CreateAction, DetachAction, DetachBulkAction, DissociateAction, DissociateBulkAction, ManagerModal,
};
use crate::resource::{
    CreateWrite, DeleteWrite, ErasedRecord, ModelResource, RecordAbility, ReplacedCreate, ReplacedDelete, ReplacedSave,
    SaveWrite,
};
use crate::schema::BuiltinActionName;
use crate::{Color, HasRelation, Icon, PanelUser, PolicyAbility, ResourcePage};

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

/// Creates a copy of a record through the resource's create form, for the users whom the policy's `view` lets read the
/// record and whom its `create` allows, unless its optional `replicate` refuses, after the user confirms, then goes to the copy's edit page. The copy starts from
/// the record's values of the form's fields, as its edit page shows them, without passwords and files, which stay the
/// record's own, then leaves out the definition's [`excluded_attributes`](ActionDefinition::excluded_attributes) and
/// takes what [`mutate_record_data_with`](ActionDefinition::mutate_record_data_with) changes. The
/// create's validation, hooks and [`RecordCreated`](crate::events::RecordCreated) follow, as for the
/// create page's save, so an invalid copy, such as one whose unique slug the record holds, is a
/// `422` that writes nothing. The items of a repeater over a relation stay the record's own unless
/// [`copied_items`](ActionDefinition::copied_items) names it. The records that a `#[belongs_to_many]` field chooses, and
/// a related value that copies itself, such as a media collection's files, go to the copy unless `excluded_attributes`
/// names them or the user may not see or change the field. A relation manager's rows can't show it.
///
/// ```ignore
/// actions.add_with::<ReplicateAction>(|definition| {
///     definition
///         .label("Duplicate as next month's meetup")
///         .copied_items(Meetup::agenda_items)
///         .excluded_attributes([Attribute::related_value("photos")])
///         .mutate_record_data_with(|data, meetup: &Meetup| data.insert(Meetup::starts_at, next_month(meetup.starts_at)))
/// })
/// ```
#[derive(Debug)]
pub struct ReplicateAction;

/// An attribute of `M`'s records that a [`ReplicateAction`]'s copy goes without, which
/// [`excluded_attributes`](ActionDefinition::excluded_attributes) takes: a column of `M`, the field of a
/// `#[belongs_to_many]` relation, which [`relationship`](Self::relationship) names, or that of a related value, which
/// [`related_value`](Self::related_value) names.
pub struct Attribute<M> {
    name: &'static str,
    is_related_value: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> Attribute<M> {
    /// The field that chooses the records of `relation`, a `#[belongs_to_many]` relation, as in
    /// `relationship(Post::tags)`.
    pub fn relationship<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self {
            name: relation_name::<R>(),
            is_related_value: false,
            model: PhantomData,
        }
    }

    /// The field that [`CustomField::related`](crate::custom::CustomField::related) declares under `name`, whose
    /// related value no column of `M` holds: `related_value("photos")`.
    pub fn related_value(name: &'static str) -> Self {
        Self {
            name,
            is_related_value: true,
            model: PhantomData,
        }
    }
}

impl<M> fmt::Debug for Attribute<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Attribute").field(&self.name).finish()
    }
}

/// An attribute of `M`'s records: a column of `M`, or an [`Attribute<M>`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an attribute of `{M}`",
    label = "expected a column of `{M}` or an `Attribute<{M}>`",
    note = "a relation's field is `Attribute::relationship(Post::tags)`, and a related value's \
            `Attribute::related_value(\"photos\")`"
)]
pub trait IntoAttribute<M> {
    /// The attribute.
    fn into_attribute(self) -> Attribute<M>;
}

impl<M, T> IntoAttribute<M> for Column<M, T> {
    fn into_attribute(self) -> Attribute<M> {
        Attribute {
            name: self.name(),
            is_related_value: false,
            model: PhantomData,
        }
    }
}

impl<M> IntoAttribute<M> for Attribute<M> {
    fn into_attribute(self) -> Attribute<M> {
        self
    }
}

/// Attributes of `M`'s records: a tuple of up to 32, or an array or `Vec` of one type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of attributes of `{M}`",
    label = "expected a tuple, array or `Vec` of `{M}`'s columns or `Attribute<{M}>`s",
    note = "write the attributes as a tuple to mix them: `(Meetup::slides, Attribute::related_value(\"photos\"))`"
)]
pub trait IntoAttributes<M> {
    /// The attributes.
    fn into_attributes(self) -> Vec<Attribute<M>>;
}

impl<M, A: IntoAttribute<M>, const N: usize> IntoAttributes<M> for [A; N] {
    fn into_attributes(self) -> Vec<Attribute<M>> {
        self.into_iter().map(IntoAttribute::into_attribute).collect()
    }
}

impl<M, A: IntoAttribute<M>> IntoAttributes<M> for Vec<A> {
    fn into_attributes(self) -> Vec<Attribute<M>> {
        self.into_iter().map(IntoAttribute::into_attribute).collect()
    }
}

macro_rules! tuple_attributes {
    ($($a:ident),+) => {
        impl<M, $($a: IntoAttribute<M>),+> IntoAttributes<M> for ($($a,)+) {
            fn into_attributes(self) -> Vec<Attribute<M>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($a,)+) = self;
                vec![$($a.into_attribute()),+]
            }
        }
    };
}

crate::form::tuples!(tuple_attributes);

/// Relations of `M`: one, such as `Order::lines`, or a tuple of up to eight.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a relation of `{M}`",
    label = "expected a relation of `{M}`, or a tuple of them"
)]
pub trait IntoRelations<M, By> {
    /// The relations' names.
    fn into_relations(self) -> Vec<&'static str>;
}

impl<M, R, Q> IntoRelations<M, ByRelation<Q>> for R
where
    R: Fn(&M) -> Q + 'static,
    M: HasRelation<R>,
{
    fn into_relations(self) -> Vec<&'static str> {
        vec![relation_name::<R>()]
    }
}

macro_rules! tuple_relations {
    ($(($r:ident, $q:ident)),+) => {
        impl<M, $($r, $q),+> IntoRelations<M, ($(ByRelation<$q>,)+)> for ($($r,)+)
        where
            $($r: Fn(&M) -> $q + 'static, M: HasRelation<$r>,)+
        {
            fn into_relations(self) -> Vec<&'static str> {
                vec![$(relation_name::<$r>()),+]
            }
        }
    };
}

tuple_relations!((R1, Q1));
tuple_relations!((R1, Q1), (R2, Q2));
tuple_relations!((R1, Q1), (R2, Q2), (R3, Q3));
tuple_relations!((R1, Q1), (R2, Q2), (R3, Q3), (R4, Q4));
tuple_relations!((R1, Q1), (R2, Q2), (R3, Q3), (R4, Q4), (R5, Q5));
tuple_relations!((R1, Q1), (R2, Q2), (R3, Q3), (R4, Q4), (R5, Q5), (R6, Q6));
tuple_relations!((R1, Q1), (R2, Q2), (R3, Q3), (R4, Q4), (R5, Q5), (R6, Q6), (R7, Q7));
tuple_relations!(
    (R1, Q1),
    (R2, Q2),
    (R3, Q3),
    (R4, Q4),
    (R5, Q5),
    (R6, Q6),
    (R7, Q7),
    (R8, Q8)
);

// What a `ReplicateAction` leaves out of a copy, takes beside the record's own values, and changes in it.
#[derive(Default)]
pub(crate) struct Replica {
    excluded: Vec<&'static str>,
    excluded_related_values: Vec<&'static str>,
    copied_items: Vec<&'static str>,
    pub(super) mutate: Option<Box<Mutation>>,
}

type Mutation = dyn Fn(Map<String, Value>, &ErasedRecord<'_>) -> Map<String, Value> + Send + Sync;

impl Replica {
    pub(super) fn is_set(&self) -> bool {
        !self.excluded.is_empty()
            || !self.excluded_related_values.is_empty()
            || !self.copied_items.is_empty()
            || self.mutate.is_some()
    }

    pub(super) fn exclude<M>(&mut self, attribute: Attribute<M>) {
        if attribute.is_related_value {
            self.excluded_related_values.push(attribute.name);
        } else {
            self.excluded.push(attribute.name);
        }
    }

    pub(super) fn copy_items(&mut self, relations: Vec<&'static str>) {
        self.copied_items.extend(relations);
    }

    pub(crate) fn excludes(&self, name: &str) -> bool {
        self.excluded.contains(&name)
    }

    // The relations whose repeaters' items the copy takes.
    pub(crate) fn copied_items(&self) -> &[&'static str] {
        &self.copied_items
    }

    // The fields of the related values that the copy goes without.
    pub(crate) fn excluded_related_values(&self) -> &[&'static str] {
        &self.excluded_related_values
    }

    // The input of the copy of `record`, from `values`, the record's values of the form's fields.
    pub(crate) fn input(&self, mut values: Map<String, Value>, record: &ErasedRecord<'_>) -> Map<String, Value> {
        for column in &self.excluded {
            values.remove(*column);
        }
        match &self.mutate {
            Some(mutate) => mutate(values, record),
            None => values,
        }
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
    /// transaction, then calls `write` with the form's valid values, its extra input and the user, and
    /// runs the after hooks, the write events and the log. The record that `write` returns is related to the owner:
    /// attached through a `#[belongs_to_many]` relation, whose manager offers `AttachAction`, or with
    /// the owner's key in the data for the manager's `foreign_key`; a manager with neither fails to
    /// boot.
    pub fn create_with<M, I, U, F>(write: F) -> impl FnOnce(ManagerModal<M>) -> ManagerModal<M>
    where
        M: Send + Sync + 'static,
        I: Send + Sync + 'static,
        U: Send + Sync + 'static,
        F: for<'a> CreateWrite<'a, M, I, U> + Send + Sync + 'static,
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
    /// values, its extra input and the user, and runs the after hooks, the write events and the log.
    pub fn save_with<M, I, U, F>(write: F) -> impl FnOnce(ActionDefinition<M>) -> ActionDefinition<M>
    where
        M: Send + Sync + 'static,
        I: Send + Sync + 'static,
        U: Send + Sync + 'static,
        F: for<'a> SaveWrite<'a, M, I, U> + Send + Sync + 'static,
    {
        let write = ReplacedSave::new(write);
        move |mut definition| {
            definition.spec.write = Some(ForUser::new::<U, _>(write));
            definition
        }
    }
}

impl DeleteAction {
    /// Deletes the record through `write` in place of the model's delete, for this action and not the bulk one
    /// (S-AC-27), as in `actions.add_with::<DeleteAction>(DeleteAction::delete_with(Self::retire))`.
    ///
    /// The write path still authorizes, opens the transaction, runs `before_delete`, then calls
    /// `write` with the record and the user, and runs `after_delete`, `RecordDeleted` and the log.
    ///
    /// The `DeleteAction`s of a resource's rows and its record pages' headers share one URL, so the panel boots only
    /// when each has the same `write`: the same function, or a closure that captures nothing. The Edit page has a
    /// `DeleteAction` unless the resource declares `edit_header_actions`.
    pub fn delete_with<M, U, F>(write: F) -> impl FnOnce(ActionDefinition<M>) -> ActionDefinition<M>
    where
        M: Send + Sync + 'static,
        U: Send + Sync + 'static,
        F: for<'a> DeleteWrite<'a, M, U> + Send + Sync + 'static,
    {
        let write = ReplacedDelete::new(write);
        move |mut definition| {
            definition.spec.write = Some(ForUser::new::<U, _>(write));
            definition
        }
    }

    // What a delete of a record answers once it has deleted it: the list, whose URL is `index`, and the restore that
    // undoes it, for a record that went to the `trash`. The run toasts the record that it deleted.
    pub(crate) fn deleted(index: String, trash: bool) -> ActionResult {
        let result = ActionResult::none().redirect(index);
        if trash {
            result.undo::<super::RestoreAction>()
        } else {
            result
        }
    }
}

pub(super) enum ReplacedWrite<U> {
    Save(ReplacedSave<U>),
    Delete(ReplacedDelete<U>),
}

impl<U: 'static> ReplacedWrite<U> {
    // The write that the definition of `action`, whose type is named `source`, replaces.
    pub(super) fn of(action: TypeId, source: &str, write: ForUser) -> Self {
        let mismatch = |user: &str, panel_user: &str| {
            format!(
                "the write that `{source}` makes in place of the model's takes a `{user}`, but the panel's user is a \
                 `{panel_user}`: take the panel's user"
            )
        };
        if action == TypeId::of::<EditAction>() {
            return Self::Save(write.take::<U, _>(mismatch));
        }
        if action == TypeId::of::<DeleteAction>() {
            return Self::Delete(write.take::<U, _>(mismatch));
        }
        panic!(
            "the action `{source}` writes nothing to replace: only `EditAction` takes `save_with` and `DeleteAction` \
             `delete_with`"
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

impl<R: ModelResource> ActionOf<R> for EditAction {
    type Model = R::Model;
    type User = R::User;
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

impl<R: ModelResource> ActionOf<R> for ViewAction {
    type Model = R::Model;
    type User = R::User;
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

impl<R: ModelResource<User: PanelUser>> ActionOf<R> for DeleteAction {
    type Model = R::Model;
    type User = R::User;
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        let definition = definition.icon(Icon::Trash).color(Color::Danger).destructive();
        // A delete that the trash keeps is undone from its toast, so it doesn't ask first (D40).
        if R::SOFT_DELETES {
            definition.visible_with(|record| !R::is_trashed(record))
        } else {
            definition.requires_confirmation()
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
        Ok(Self::deleted(R::page_url(ResourcePage::Index)?, R::SOFT_DELETES))
    }
}

impl<R: ModelResource> ActionOf<R> for ReplicateAction {
    type Model = R::Model;
    type User = R::User;
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        definition.icon(Icon::Copy).requires_confirmation()
    }

    async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
        R::check_replicate(user, record).await
    }

    /// The resource makes the copy through its create form, rather than the action's run.
    async fn handle(_record: &mut R::Model, _user: &R::User, _input: ()) -> laravel::Result<ActionResult> {
        Err(laravel::Error::msg(
            "a `ReplicateAction` runs through its resource, which creates the copy",
        ))
    }
}

impl<R: ModelResource> BulkActionOf<R> for DeleteBulkAction {
    type Model = R::Model;
    type User = R::User;
    type Input = ();

    fn definition(definition: ActionDefinition<R::Model>) -> ActionDefinition<R::Model> {
        let definition = definition
            .icon(Icon::Trash)
            .color(Color::Danger)
            .destructive()
            .deselect_records_after_completion();
        if R::SOFT_DELETES {
            definition
        } else {
            definition.requires_confirmation()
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

fn unlinks_through_its_manager() -> laravel::Error {
    laravel::Error::msg("an action that unlinks a record runs through its relation manager, which knows the owner")
}

macro_rules! unlink_actions {
    ($($action:ty, $bulk:ty;)*) => {
        $(
            impl<R: ModelResource> ActionOf<R> for $action {
                type Model = R::Model;
                type User = R::User;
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

            impl<R: ModelResource> BulkActionOf<R> for $bulk {
                type Model = R::Model;
                type User = R::User;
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

// The renderer would show it as the built-in.
// `replicates` tells the one built-in whose name an application's own action may take.
#[track_caller]
pub(super) fn assert_own_transaction(name: &str, definition: &ActionSpec, replicates: bool) {
    let is_builtin = replicates || BuiltinActionName::ALL.iter().any(|builtin| builtin.as_str() == name);
    assert!(
        !(is_builtin && definition.without_database_transactions),
        "the built-in action `{name}` writes as its resource does: remove its `without_database_transactions`, and set \
         `database_transactions = false` on the resource",
    );
}

// The built-ins that ask their resource's policy, whose methods the panel's hooks answer already.
fn asks_the_policy(action: TypeId) -> bool {
    [
        TypeId::of::<EditAction>(),
        TypeId::of::<ViewAction>(),
        TypeId::of::<DeleteAction>(),
        TypeId::of::<ReplicateAction>(),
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
    ]
    .contains(&action)
}

#[track_caller]
pub(super) fn assert_not_builtin(action: TypeId, name: &str) {
    assert!(
        asks_the_policy(action) || BuiltinActionName::ALL.iter().all(|builtin| builtin.as_str() != name),
        "the action `{name}` takes the name of a built-in action: rename its type",
    );
}

/// The action `A`'s own `authorize`, named by its type, which the panel's hooks answer first: none for
/// a built-in that asks its resource's policy, and for an action that names no type.
pub(crate) fn own_ability<A: ActionName + 'static>(takes_record: bool) -> Option<PolicyAbility> {
    PolicyAbility::authorize(A::OWNER, takes_record).filter(|_| !asks_the_policy(TypeId::of::<A>()))
}

// The renderer words a built-in with its default label by its name in the panel's catalog, so the server does too where
// it words one.
pub(crate) fn builtin_label_key(name: &str, label: &str) -> Option<&'static str> {
    if name == <ReplicateAction as ActionName>::NAME {
        return (label == "Duplicate").then_some("actions.replicate");
    }
    let builtin = BuiltinActionName::ALL
        .into_iter()
        .find(|builtin| builtin.as_str() == name)?;
    let is_default = match builtin {
        BuiltinActionName::Create => label.starts_with("New "),
        _ => label == default_label(name),
    };
    if !is_default {
        return None;
    }
    Some(match builtin {
        BuiltinActionName::Edit => "actions.edit",
        BuiltinActionName::View => "actions.view",
        BuiltinActionName::Delete => "actions.delete",
        BuiltinActionName::Create => "actions.create",
        BuiltinActionName::Attach => "actions.attach",
        BuiltinActionName::Detach => "actions.detach",
        BuiltinActionName::Associate => "actions.associate",
        BuiltinActionName::Dissociate => "actions.dissociate",
        BuiltinActionName::Export => "table.export",
        BuiltinActionName::Import => "table.import",
        BuiltinActionName::Restore => "actions.restore",
        BuiltinActionName::ForceDelete => "actions.force_delete",
    })
}
