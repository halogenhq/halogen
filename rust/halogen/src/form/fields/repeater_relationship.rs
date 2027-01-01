use std::any::{Any, TypeId, type_name};
use std::fmt;
use std::sync::Arc;

use laravel::auth::Access;
use laravel::model::{ManyToMany, Model};
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::relation::OPTIONS_LIMIT;
use super::repeater::{LinkedKey, Repeater};
use super::select::Select;
use crate::form::with_attribute;
use crate::form::{FormComponent, FormComponentSpec, FormInput, FormSpec, FormValue, relation_name};
use crate::i18n::Label;
use crate::model_column::{HasKey, HasQuery, HasRelation, ModelColumn, Position, Searchable};
use crate::resource::{BoxFuture, ErasedRecord, RecordOptions, ResourceWrites};
use crate::schema::names;
use crate::table::option_text;
use crate::{RecordAbility, Resource};

impl<M: Model, J: 'static> Repeater<M, J> {
    /// Repeats the links of `relation`, a `#[belongs_to_many]` relation whose join row has columns of its own, as
    /// `User::categories` over the join row `Beat`: each item chooses a related record in a select that heads it,
    /// labelled and searched by `title` as [`Select::relationship`](crate::form::Select::relationship) is, beside the
    /// join row's fields that [`schema`](Self::schema) lays out over a form of the join row. The field is named
    /// after the relation, and each item holds its record's key under the related model's key column.
    ///
    /// ```ignore
    /// Repeater::belongs_to_many(User::categories, Category::name)
    ///     .schema(|beat: Form<Beat>| beat.components((Toggle::new(Beat::lead_editor), DatePicker::new(Beat::since))))
    /// ```
    ///
    /// The edit page starts with the records that the record links, in the order of their keys, each with its join
    /// row. `#[halogen::resource]` links the record to exactly the chosen records with the relation's `sync`, after it
    /// writes the record and inside the save's transaction, writing each item's fields into its join row. A record
    /// appears once among the items, and each must exist and be one that the select offers, from the related
    /// model's resource in the panel, which the panel fails to boot without.
    #[track_caller]
    pub fn belongs_to_many<R, N, T>(_relation: R, title: T) -> Self
    where
        R: Fn(&M) -> ManyToMany<M, N, J> + 'static,
        N: Model,
        N::Key: FormValue,
        T: ModelColumn<N>,
        T::Value: Searchable,
    {
        let mut repeater = Self::list(relation_name::<R>(), false);
        repeater.spec.links = Some(LinkedKey {
            select: key_select::<J, N>,
            key: N::KEY_COLUMN,
            title: title.name(),
            label: None,
            laid_out: false,
        });
        // The links keep no order of their own.
        repeater.spec.without_reordering = true;
        repeater.headed()
    }

    // The items headed by their select alone, until the host's `schema` lays them out.
    fn headed(self) -> Self {
        let mut repeater = self.schema(|form| form);
        if let Some(links) = &mut repeater.spec.links {
            links.laid_out = false;
        }
        repeater
    }

    /// Labels the select that chooses each item's related record, which the related model's name labels unless
    /// set.
    ///
    /// # Panics
    ///
    /// After [`schema`](Self::schema), whose items the select heads: call it before. On a repeater that
    /// [`belongs_to_many`](Self::belongs_to_many) doesn't make, which has no such select.
    #[track_caller]
    pub fn related_label(mut self, label: impl Into<Label>) -> Self {
        let Some(links) = &mut self.spec.links else {
            panic!(
                "the `{}` repeater's `related_label` labels the select of a repeater over join rows: drop it, or make \
                 the repeater with `Repeater::belongs_to_many`",
                self.spec.field.name(),
            );
        };
        assert!(
            !links.laid_out,
            "the `{}` repeater's `related_label` comes after its `schema`, whose items the select heads: call it before",
            self.spec.field.name(),
        );
        links.label = Some(label.into());
        self.headed()
    }
}

// Required, since a join row links one record, and distinct, since the join table links a record once.
fn key_select<J: 'static, N: Model>(title: &'static str, label: Option<Label>) -> Box<dyn FormComponentSpec>
where
    N::Key: FormValue,
{
    let mut select = Select::<J, N::Key, N>::for_column(N::KEY_COLUMN);
    select
        .spec
        .field
        .set_relationship(RecordOptions::new(title, OPTIONS_LIMIT).of_model::<N>());
    select.spec.settle_details();
    let label = label.unwrap_or_else(|| Label::from(names::headline(crate::boot::short_name::<N>())));
    Box::new(select.label(label).required().distinct()).into_spec()
}

impl<M, N: HasQuery> Repeater<M, N> {
    /// Repeats the records that `relation`, a `#[has_many]` relation such as `Post::comments`,
    /// relates to the record, each in the item form of [`schema`](Self::schema), which is a form of
    /// the related model. The field is named after the relation.
    ///
    /// ```ignore
    /// Repeater::has_many(Post::comments)
    ///     .schema(|item: Form<Comment>| item.components([Textarea::new(Comment::body).required()]))
    ///     .item_label(Comment::body)
    ///     .order_column(Comment::position)
    /// ```
    ///
    /// The edit page starts with the record's related records, in the order of the
    /// [`order_column`](Self::order_column), else of their keys, each with its key. Each item is
    /// validated as a [`Repeater::new`] item is, and `#[halogen::resource]` writes them after the
    /// record, inside the save's transaction, through the related model's setters, so that its hooks
    /// and events run:
    ///
    /// - an item that carries the key of one of the record's related records updates it, unless
    ///   the item changes nothing, which writes nothing;
    /// - any other item, such as a new one, or a clone of another, creates a related record, through
    ///   the relation, which fills its foreign key in;
    /// - the related records that the save leaves out are deleted, unless the repeater is
    ///   [`without_deleting`](Self::without_deleting).
    ///
    /// An item's fields upload files as any item field does, and a has-many repeater in the item
    /// form repeats the related records of each item, which the save writes right after the item's
    /// own record, depth first. Deleting a related record deletes its own related records first, and
    /// a save that would delete those of a repeater that is `without_deleting` is a `403`.
    ///
    /// Each write is authorized, record by record, by the policy of the related model's resource in
    /// the panel: `create`, `update` or `delete`. A denial is a `403`, and like any failed write,
    /// rolls back the whole save, the record and every related record with it. The panel fails to
    /// boot without that resource. The hooks [`after_create`](Self::after_create),
    /// [`after_save`](Self::after_save), [`before_delete`](Self::before_delete) and
    /// [`after_delete`](Self::after_delete) run inside the same transaction.
    ///
    /// Choose a relation manager ([`RelationManager`](crate::relation_manager::RelationManager))
    /// instead when the related records are many, or need a table of their own to search, sort,
    /// filter or paginate, their resource's `query` scope, their own actions, or to be written one
    /// at a time. A has-many repeater suits a few records that only make sense with their owner, such
    /// as the lines of an order, which a user edits together with it in one save.
    #[track_caller]
    pub fn has_many<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R, Related = N>,
        N: HasKey,
    {
        let mut repeater = Self::list(relation_name::<R>(), false);
        repeater.spec.relation = Some(Relation::new(TypeId::of::<N>(), N::KEY_COLUMN));
        // Without an order column, the order of the items isn't kept.
        repeater.spec.without_reordering = true;
        repeater.spec.settle_items();
        repeater
    }

    /// Keeps the order of the items in `column`, an integer column of the related model, as in
    /// `order_column(Comment::position)`: each save writes each item's position, from 1, and the
    /// edit page lists the related records by it. It lets the user reorder the items.
    pub fn order_column<C>(mut self, column: C) -> Self
    where
        C: ModelColumn<N>,
        C::Value: Position,
    {
        if let Some(relation) = &mut self.spec.relation {
            relation.order_column = Some(column.name());
        }
        self.spec.without_reordering = false;
        self.spec.settle_items();
        self
    }

    /// Runs `hook` after the save creates a related record from an item, inside its transaction, as
    /// in `after_create(async |slot: &AgendaItem, user: &User| ..)`. An error rolls the whole save
    /// back. The panel fails to boot when `U` isn't its user.
    pub fn after_create<U, F>(self, hook: F) -> Self
    where
        N: Send + Sync,
        U: Send + Sync + 'static,
        F: for<'a> ChildHook<'a, N, U> + Send + Sync + 'static,
    {
        self.hook(ChildMoment::AfterCreate, ErasedHook::new::<N, U, F>(hook))
    }

    /// Runs `hook` after the save updates a related record from the item that carries its key, as
    /// [`after_create`](Self::after_create) runs its own. An item that changes nothing updates
    /// nothing, and runs no hook.
    pub fn after_save<U, F>(self, hook: F) -> Self
    where
        N: Send + Sync,
        U: Send + Sync + 'static,
        F: for<'a> ChildHook<'a, N, U> + Send + Sync + 'static,
    {
        self.hook(ChildMoment::AfterSave, ErasedHook::new::<N, U, F>(hook))
    }

    /// Runs `hook` before the save deletes a related record that it leaves out, once the policy
    /// allows it, as [`after_create`](Self::after_create) runs its own.
    pub fn before_delete<U, F>(self, hook: F) -> Self
    where
        N: Send + Sync,
        U: Send + Sync + 'static,
        F: for<'a> ChildHook<'a, N, U> + Send + Sync + 'static,
    {
        self.hook(ChildMoment::BeforeDelete, ErasedHook::new::<N, U, F>(hook))
    }

    /// Runs `hook` after the save deletes a related record that it leaves out, with the record as
    /// it was, as [`after_create`](Self::after_create) runs its own.
    pub fn after_delete<U, F>(self, hook: F) -> Self
    where
        N: Send + Sync,
        U: Send + Sync + 'static,
        F: for<'a> ChildHook<'a, N, U> + Send + Sync + 'static,
    {
        self.hook(ChildMoment::AfterDelete, ErasedHook::new::<N, U, F>(hook))
    }

    fn hook(mut self, moment: ChildMoment, hook: ErasedHook) -> Self {
        if let Some(relation) = &mut self.spec.relation {
            *relation.hooks.slot(moment) = Some(hook);
        }
        self.spec.settle_items();
        self
    }
}

/// A hook of a has-many repeater's related records, such as
/// [`after_create`](Repeater::after_create): an `async fn`, or an async closure, that takes the
/// related record and the user, whose future is `Send`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a hook of a `{N}` record for a `{U}`",
    label = "expected an async closure or function that takes `&{N}` and `&{U}`",
    note = "a has-many repeater's hook takes the repeater's related record: write it as \
            `async |record: &{N}, user: &{U}| {{ .. }}`, or as an `async fn` of those arguments, returning \
            `laravel::Result<()>`; its future must be `Send`"
)]
pub trait ChildHook<'a, N: 'a, U: 'a>: Fn(&'a N, &'a U) -> Self::Future {
    /// The hook's future.
    type Future: Future<Output = laravel::Result<()>> + Send + 'a;
}

impl<'a, N: 'a, U: 'a, F, Fut> ChildHook<'a, N, U> for F
where
    F: Fn(&'a N, &'a U) -> Fut,
    Fut: Future<Output = laravel::Result<()>> + Send + 'a,
{
    type Future = Fut;
}

/// The moment at which a has-many repeater's hook runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChildMoment {
    /// After an item creates its related record.
    AfterCreate,
    /// After an item updates its related record.
    AfterSave,
    /// Before a related record that the save leaves out is deleted.
    BeforeDelete,
    /// After a related record that the save leaves out is deleted.
    AfterDelete,
}

impl ChildMoment {
    const ALL: [Self; 4] = [
        Self::AfterCreate,
        Self::AfterSave,
        Self::BeforeDelete,
        Self::AfterDelete,
    ];

    fn setter(self) -> &'static str {
        match self {
            Self::AfterCreate => "after_create",
            Self::AfterSave => "after_save",
            Self::BeforeDelete => "before_delete",
            Self::AfterDelete => "after_delete",
        }
    }
}

type ErasedHookFn =
    dyn for<'a> Fn(&'a (dyn Any + Send + Sync), &'a (dyn Any + Send + Sync)) -> BoxFuture<'a, ()> + Send + Sync;

#[derive(Clone)]
struct ErasedHook {
    user: TypeId,
    user_type: &'static str,
    run: Arc<ErasedHookFn>,
}

impl ErasedHook {
    fn new<N, U, F>(hook: F) -> Self
    where
        N: Send + Sync + 'static,
        U: Send + Sync + 'static,
        F: for<'a> ChildHook<'a, N, U> + Send + Sync + 'static,
    {
        let hook = Arc::new(hook);
        Self {
            user: TypeId::of::<U>(),
            user_type: type_name::<U>(),
            run: Arc::new(move |record, user| {
                let hook = Arc::clone(&hook);
                Box::pin(async move {
                    let (Some(record), Some(user)) = (record.downcast_ref::<N>(), user.downcast_ref::<U>()) else {
                        return Err(laravel::abort_with(
                            500,
                            format!(
                                "a has-many repeater's hook takes a `{}` and a `{}`",
                                type_name::<N>(),
                                type_name::<U>()
                            ),
                        ));
                    };
                    hook(record, user).await
                })
            }),
        }
    }
}

#[derive(Clone, Default)]
struct ChildHooks {
    after_create: Option<ErasedHook>,
    after_save: Option<ErasedHook>,
    before_delete: Option<ErasedHook>,
    after_delete: Option<ErasedHook>,
}

impl ChildHooks {
    fn slot(&mut self, moment: ChildMoment) -> &mut Option<ErasedHook> {
        match moment {
            ChildMoment::AfterCreate => &mut self.after_create,
            ChildMoment::AfterSave => &mut self.after_save,
            ChildMoment::BeforeDelete => &mut self.before_delete,
            ChildMoment::AfterDelete => &mut self.after_delete,
        }
    }

    fn of(&self, moment: ChildMoment) -> Option<&ErasedHook> {
        match moment {
            ChildMoment::AfterCreate => self.after_create.as_ref(),
            ChildMoment::AfterSave => self.after_save.as_ref(),
            ChildMoment::BeforeDelete => self.before_delete.as_ref(),
            ChildMoment::AfterDelete => self.after_delete.as_ref(),
        }
    }
}

impl fmt::Debug for ChildHooks {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let set: Vec<&str> = ChildMoment::ALL
            .into_iter()
            .filter(|moment| self.of(*moment).is_some())
            .map(ChildMoment::setter)
            .collect();
        formatter.debug_tuple("ChildHooks").field(&set).finish()
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Relation {
    pub(super) related: TypeId,
    key: &'static str,
    order_column: Option<&'static str>,
    hooks: ChildHooks,
}

impl Relation {
    pub(crate) fn new(related: TypeId, key: &'static str) -> Self {
        Self {
            related,
            key,
            order_column: None,
            hooks: ChildHooks::default(),
        }
    }
}

/// What `#[halogen::resource]` writes the items of a has-many repeater with (see
/// [`Repeater::has_many`]), or the one record of a layout over a relation (see
/// [`Group::belongs_to`](crate::form::Group::belongs_to)), which the form finds by the field's path.
#[derive(Debug, Clone)]
pub struct HasMany {
    pub(super) relation: Relation,
    pub(super) is_one: bool,
    pub(super) fields: Vec<&'static str>,
    pub(super) shown: Vec<&'static str>,
    pub(super) is_deletable: bool,
    pub(super) max_items_for_processing: Option<usize>,
    pub(super) nested: Vec<(&'static str, HasMany)>,
}

impl HasMany {
    /// The related model, whose resource in the panel authorizes the writes.
    pub fn related_model(&self) -> TypeId {
        self.relation.related
    }

    /// Whether the field edits the one record of its relation, whose values are an object rather than a
    /// list of items.
    pub(crate) fn is_one(&self) -> bool {
        self.is_one
    }

    /// The name of the related model's key column, under which an item carries its record's key.
    pub fn key(&self) -> &'static str {
        self.relation.key
    }

    /// The names of the item form's fields that are columns of the related model.
    pub fn fields(&self) -> &[&'static str] {
        &self.fields
    }

    /// The column that keeps the order of the items.
    pub fn order_column(&self) -> Option<&'static str> {
        self.relation.order_column
    }

    /// Whether a save deletes the related records that it leaves out.
    pub(crate) fn is_deletable(&self) -> bool {
        self.is_deletable
    }

    /// The has-many repeater `field` of the item form, which repeats each item's own related records.
    pub fn has_many(&self, field: &str) -> Option<&HasMany> {
        self.nested
            .iter()
            .find(|(name, _)| *name == field)
            .map(|(_, nested)| nested)
    }

    /// How many related records the edit page reads at most: one more than the field processes, so
    /// that one too many is the `413` of a list that holds too many items.
    pub fn limit(&self) -> Option<u64> {
        self.max_items_for_processing
            .map(|max| u64::try_from(max).unwrap_or(u64::MAX).saturating_add(1))
    }

    /// `record`, the JSON of a related record, as an item: its key and the values of the item form's
    /// fields and entries, without its passwords.
    pub fn project(&self, record: Value) -> Value {
        match record {
            Value::Object(mut values) => {
                values.retain(|name, _| name == self.relation.key || self.shown.contains(&name.as_str()));
                Value::Object(values)
            }
            record => record,
        }
    }

    /// Runs the repeater's hook of `moment`, if it has one, on `record`, one of its related records,
    /// for `user`.
    pub(crate) async fn run_hook(
        &self,
        moment: ChildMoment,
        record: &(dyn Any + Send + Sync),
        user: &(dyn Any + Send + Sync),
    ) -> laravel::Result<()> {
        match self.relation.hooks.of(moment) {
            Some(hook) => (hook.run)(record, user).await,
            None => Ok(()),
        }
    }

    /// Why the repeater at `path`, or one in its items, can't run its hooks for the panel's user
    /// `U`: a hook that takes a user of another type.
    pub fn hook_problems<U: 'static>(&self, path: &str) -> Vec<String> {
        let mut problems: Vec<String> = ChildMoment::ALL
            .into_iter()
            .filter_map(|moment| Some((moment, self.relation.hooks.of(moment)?)))
            .filter(|(_, hook)| hook.user != TypeId::of::<U>())
            .map(|(moment, hook)| {
                format!(
                    "the `{path}` repeater's `{}` takes a `{}`, but the panel's user is a `{}`: take the \
                     panel's user",
                    moment.setter(),
                    hook.user_type,
                    type_name::<U>(),
                )
            })
            .collect();
        for (name, nested) in &self.nested {
            problems.extend(nested.hook_problems::<U>(&format!("{path}.{name}")));
        }
        problems
    }

    fn keys(&self, held: Option<&Value>) -> Vec<ItemKeys> {
        held.map_or(&[][..], |held| entries(held, self.is_one))
            .iter()
            .map(|item| ItemKeys {
                key: item.get(self.relation.key).and_then(option_text),
                lists: self
                    .nested
                    .iter()
                    .map(|(name, nested)| (*name, nested.keys(item.get(*name))))
                    .collect(),
            })
            .collect()
    }
}

impl FormSpec {
    /// The has-many repeater at `path`: a field of the form, as `agenda_items`, or a has-many
    /// repeater in the items of another, as `agenda_items.talks`.
    pub fn has_many(&self, path: &str) -> Option<&HasMany> {
        let mut names = path.split('.');
        let first = names.next()?;
        let top = self
            .fields()
            .find(|candidate| candidate.name() == first)
            .and_then(|field| field.items()?.has_many())?;
        names.try_fold(top, |has_many, name| has_many.has_many(name))
    }
}

/// The keys of the related records that a save's input carries, which validation drops, so a save
/// reads them first: for the record, the items of each of the form's has-many repeaters, and for
/// each item, its key and the items of the has-many repeaters inside it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ItemKeys {
    key: Option<String>,
    lists: Vec<(&'static str, Vec<ItemKeys>)>,
}

impl ItemKeys {
    /// The keys that `input`, a save's input or an edit record, carries for the has-many repeaters
    /// of `form`.
    pub fn of(form: &FormSpec, input: &Map<String, Value>) -> Self {
        Self {
            key: None,
            lists: form
                .fields()
                .filter_map(|field| {
                    let has_many = field.items()?.has_many()?;
                    Some((field.name(), has_many.keys(input.get(field.name()))))
                })
                .collect(),
        }
    }

    /// The key of the item's record as text, `None` for an item that carries none.
    pub fn key(&self) -> Option<&str> {
        self.key.as_deref()
    }

    /// The related record whose key the item at `path` carries, such as `agenda_items.1.talks.0`, among those that
    /// `record`, the form's stored record, holds. None for any other item.
    pub(crate) fn stored<'r>(
        &self,
        form: &FormSpec,
        path: &str,
        record: &'r Map<String, Value>,
    ) -> Option<&'r Map<String, Value>> {
        let (mut keys, mut stored, mut outer) = (self, record, None::<&HasMany>);
        let mut steps = path.split('.');
        while let Some(field) = steps.next() {
            let has_many = match outer {
                Some(outer) => outer.has_many(field),
                None => form.has_many(field),
            }?;
            if has_many.is_one {
                keys = keys.list(field).first()?;
                stored = stored.get(field)?.as_object()?;
                outer = Some(has_many);
                continue;
            }
            keys = keys.list(field).get(steps.next()?.parse::<usize>().ok()?)?;
            let key = keys.key()?;
            stored = stored
                .get(field)?
                .as_array()?
                .iter()
                .filter_map(Value::as_object)
                .find(|record| record.get(has_many.key()).and_then(option_text).as_deref() == Some(key))?;
            outer = Some(has_many);
        }
        Some(stored)
    }

    /// The keys of the items of the has-many repeater `field`.
    pub fn list(&self, field: &str) -> &[ItemKeys] {
        self.lists
            .iter()
            .find(|(name, _)| *name == field)
            .map_or(&[], |(_, items)| items.as_slice())
    }
}

/// The items that a save writes through a has-many repeater, in order, each with the key of the
/// related record that it updates, if any (see [`Repeater::has_many`]).
#[derive(Debug)]
pub(crate) struct Children {
    items: Vec<Child>,
}

impl Children {
    /// Takes the validated items of `field`, the has-many repeater `has_many`, from `form`, each with
    /// the key that `keys` read from the input before validation, in order. None when the input
    /// doesn't write the field.
    pub(crate) fn take(form: &mut FormInput, field: &'static str, has_many: &HasMany, keys: &ItemKeys) -> Option<Self> {
        let items = if has_many.is_one {
            vec![form.take::<RecordValues>(field)?]
        } else {
            form.take::<ItemValues>(field)?
        };
        Some(Self::of(field, items, has_many, keys.list(field), form.invalid()))
    }

    // `invalid` words a value that doesn't decode.
    fn of(path: &str, items: Vec<Map<String, Value>>, has_many: &HasMany, keys: &[ItemKeys], invalid: &str) -> Self {
        Self {
            items: items
                .into_iter()
                .enumerate()
                .map(|(index, mut values)| {
                    let keys = keys.get(index).cloned().unwrap_or_default();
                    let nested = has_many
                        .nested
                        .iter()
                        .filter_map(|(name, _)| match values.remove(*name)? {
                            Value::Array(items) => Some((*name, items.into_iter().filter_map(object).collect())),
                            _ => None,
                        })
                        .collect();
                    Child {
                        path: if has_many.is_one {
                            path.to_owned()
                        } else {
                            format!("{path}.{index}")
                        },
                        index,
                        key: keys.key.clone(),
                        keys,
                        values,
                        nested,
                        errors: InvalidInput::new(),
                        invalid: invalid.to_owned(),
                    }
                })
                .collect(),
        }
    }

    /// The one item of a related record's layout over `stored`, the record that the relation has, with
    /// its JSON, whose key column is `key`: it updates that record whether or not it carries its key,
    /// or creates one where the relation has none.
    pub(crate) fn pair_one<N>(mut self, stored: Option<(N, Value)>, key: &str) -> Option<ChildWrite<N>> {
        if let (Some(item), Some((_, json))) = (self.items.first_mut(), &stored) {
            item.key = json.get(key).and_then(option_text);
        }
        self.pair(stored.into_iter().collect(), key, None).writes.pop()
    }

    /// Keeps the records of `stored`, each with its JSON, whose keys under `key` are among `checked`:
    /// those that the save's version check saw and locked. A record that another save added since
    /// then is neither updated nor deleted.
    pub(crate) fn retain_checked<N>(stored: &mut Vec<(N, Value)>, key: &str, checked: &[ItemKeys]) {
        stored.retain(|(_, json)| {
            let stored_key = json.get(key).and_then(option_text);
            stored_key.is_some() && checked.iter().any(|checked| checked.key == stored_key)
        });
    }

    /// The writes of the items over `stored`, the related records that the record has, each with its
    /// JSON, whose key column is `key`. Each item that carries the key of a stored record, and is the
    /// first to, updates it, unless its values and its position in `order_column` are the record's
    /// already, which keeps it as it is. Every other item creates a record. The stored records that
    /// no item carries are left out.
    pub(crate) fn pair<N>(self, stored: Vec<(N, Value)>, key: &str, order_column: Option<&str>) -> ChildWrites<N> {
        let mut stored: Vec<Option<(N, Value)>> = stored.into_iter().map(Some).collect();
        let mut writes = Vec::new();
        for item in self.items {
            let found = item.key.as_deref().and_then(|carried| {
                stored.iter_mut().find(|record| {
                    record
                        .as_ref()
                        .is_some_and(|(_, json)| json.get(key).and_then(option_text).as_deref() == Some(carried))
                })
            });
            match found.and_then(Option::take) {
                Some((record, json)) if item.is_unchanged(&json, order_column) => {
                    writes.push(ChildWrite::Keep(item, record));
                }
                Some((record, _)) => writes.push(ChildWrite::Update(item, record)),
                None => writes.push(ChildWrite::Create(item)),
            }
        }
        ChildWrites {
            writes,
            left_out: stored.into_iter().flatten().map(|(record, _)| record).collect(),
        }
    }
}

/// What a save writes through a has-many repeater (see [`Children::pair`]).
#[derive(Debug)]
pub(crate) struct ChildWrites<N> {
    /// The creates, updates and kept records, in the order of the items.
    pub(crate) writes: Vec<ChildWrite<N>>,
    /// The related records that no item carries, which a deletable repeater deletes.
    pub(crate) left_out: Vec<N>,
}

/// One item's write.
#[derive(Debug)]
pub(crate) enum ChildWrite<N> {
    /// The item creates a related record.
    Create(Child),
    /// The item updates the related record that it carries the key of.
    Update(Child, N),
    /// The item changes nothing of the related record that it carries the key of, which stays as it
    /// is, while the repeaters in the item still write its own related records.
    Keep(Child, N),
}

/// An item of a has-many repeater that a save writes, whose values decode as it writes them.
#[derive(Debug)]
pub struct Child {
    path: String,
    index: usize,
    key: Option<String>,
    keys: ItemKeys,
    values: Map<String, Value>,
    nested: Vec<(&'static str, Vec<Map<String, Value>>)>,
    errors: InvalidInput,
    invalid: String,
}

impl Child {
    /// The decoded value of the item's field `column`. `None` when the item doesn't write it, or
    /// when it doesn't decode, which records an error under the item's path, such as
    /// `comments.1.body`, that [`finish`](Self::finish) reports.
    pub fn take<T: FormValue>(&mut self, column: &str) -> Option<T::Input> {
        let input = T::decode(self.values.remove(column)?);
        if input.is_none() {
            let field = format!("{}.{column}", self.path);
            self.errors.add(field, with_attribute(&self.invalid, column));
        }
        input
    }

    /// The item's position, from 1, as the type of the order column.
    pub fn position<T: Position>(&self) -> laravel::Result<T> {
        T::at(self.index + 1).ok_or_else(|| {
            laravel::abort_with(
                413,
                format!("The `{}` item's position doesn't fit its order column.", self.path),
            )
        })
    }

    /// Takes the items of `field`, the has-many repeater `has_many` of the item form, which the save
    /// writes as the related records of the item's own, under paths such as
    /// `agenda_items.1.talks.0`. None when the item doesn't write the field.
    pub(crate) fn children(&mut self, field: &'static str, has_many: &HasMany) -> Option<Children> {
        let position = self.nested.iter().position(|(name, _)| *name == field)?;
        let (_, items) = self.nested.swap_remove(position);
        let path = format!("{}.{field}", self.path);
        Some(Children::of(
            &path,
            items,
            has_many,
            self.keys.list(field),
            &self.invalid,
        ))
    }

    /// The keys that the version check saw of the records of the has-many repeater `field` that the
    /// item's record holds, among `checked`, the records that it saw of the item's repeater. None
    /// for the item that creates its record, which holds none yet.
    pub(crate) fn checked<'a>(&self, checked: &'a [ItemKeys], field: &str) -> &'a [ItemKeys] {
        checked
            .iter()
            .find(|record| record.key.is_some() && record.key == self.key)
            .map_or(&[], |record| record.list(field))
    }

    /// Fails with the item's errors, if any value didn't decode.
    pub fn finish(&mut self) -> laravel::Result<()> {
        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(std::mem::replace(&mut self.errors, InvalidInput::new()).into())
        }
    }

    fn is_unchanged(&self, record: &Value, order_column: Option<&str>) -> bool {
        self.values.iter().all(|(name, value)| record.get(name) == Some(value))
            && order_column.is_none_or(|column| record.get(column) == Some(&Value::from(self.index + 1)))
    }
}

/// The policy of a has-many repeater's related records: their resource's in the panel, which
/// authorizes each write of a save as `user`.
pub(crate) struct ChildPolicy<'a, U> {
    resource: &'a dyn Resource<U>,
    user: &'a U,
    can_create: Option<bool>,
}

impl<'a, U> std::fmt::Debug for ChildPolicy<'a, U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChildPolicy")
            .field("can_create", &self.can_create)
            .finish_non_exhaustive()
    }
}

impl<'a, U: Sync> ChildPolicy<'a, U> {
    /// The policy of the related records of the repeater at `path`, as `agenda_items` or
    /// `agenda_items.talks`, from `related`, the resources of the form's relationships by field
    /// path. The panel checks at boot that it has the resource, so a missing one is a `500`.
    pub(crate) fn new(related: &[(&str, &'a dyn Resource<U>)], path: &str, user: &'a U) -> laravel::Result<Self> {
        let (_, resource) = related.iter().find(|(name, _)| *name == path).ok_or_else(|| {
            laravel::Error::msg(format!(
                "the related records of `{path}` have no resource in the panel, whose policy authorizes their writes"
            ))
        })?;
        Ok(Self {
            resource: *resource,
            user,
            can_create: None,
        })
    }

    /// Fails with a `403` unless the policy lets the user create a related record, which it asks
    /// once per policy.
    pub(crate) async fn authorize_create(&mut self) -> laravel::Result<()> {
        if self.can_create().await? {
            Ok(())
        } else {
            Err(laravel::abort(403))
        }
    }

    pub(crate) async fn can_create(&mut self) -> laravel::Result<bool> {
        Ok(match self.can_create {
            Some(allowed) => allowed,
            None => *self
                .can_create
                .insert(self.resource.authorization().can_create(self.user).await?),
        })
    }

    /// Fails with the policy's denial, a `403`, unless it lets the user `ability` `record`, a
    /// related record.
    pub(crate) async fn authorize(&self, record: &ErasedRecord<'_>, ability: RecordAbility) -> laravel::Result<()> {
        self.access(record, ability).await?.authorize()
    }

    /// What the policy says of `ability` on `record`, a related record.
    pub(crate) async fn access(&self, record: &ErasedRecord<'_>, ability: RecordAbility) -> laravel::Result<Access> {
        let record = record.of_resource(self.resource.identity().slug());
        self.resource.authorization().access(self.user, &record, ability).await
    }

    /// Puts `record`, a related record, in the trash of its resource, whose hooks don't run, or gives
    /// it back when the resource keeps none.
    pub(crate) async fn trash(&self, record: ErasedRecord<'static>) -> laravel::Result<Option<ErasedRecord<'static>>> {
        let writes = self.resource.writes().and_then(ResourceWrites::edit_form);
        let Some(trash) = writes.and_then(|form| form.writes.trash.as_ref()) else {
            return Ok(Some(record));
        };
        trash.put(record).await?;
        Ok(None)
    }
}

/// The `403` of a save that would delete the related records of the repeater at `path`, which is
/// `without_deleting`, as it deletes the record that holds them.
pub(crate) fn kept_children_error(path: &str) -> laravel::Error {
    laravel::abort_with(
        403,
        format!("The record can't be deleted: the `{path}` repeater keeps the related records it holds."),
    )
}

fn object(value: Value) -> Option<Map<String, Value>> {
    match value {
        Value::Object(values) => Some(values),
        _ => None,
    }
}

// The items that `value` holds: a list's, or where a layout edits one related record, that record alone.
pub(crate) fn entries(value: &Value, one: bool) -> &[Value] {
    match value {
        Value::Array(items) if !one => items,
        Value::Object(_) if one => std::slice::from_ref(value),
        _ => &[],
    }
}

pub(crate) fn entries_mut(value: &mut Value, one: bool) -> &mut [Value] {
    if one {
        return if value.is_object() {
            std::slice::from_mut(value)
        } else {
            &mut []
        };
    }
    value.as_array_mut().map_or(&mut [], Vec::as_mut_slice)
}

pub(crate) struct RecordValues;

impl FormValue for RecordValues {
    type Input = Map<String, Value>;

    fn decode(value: Value) -> Option<Self::Input> {
        object(value)
    }

    fn encode(input: Self::Input) -> Value {
        Value::Object(input)
    }
}

/// The items of the list `field` that `form` validated, each as its fields' values. None when the input doesn't
/// write the field.
pub(crate) fn item_values(form: &mut FormInput, field: &str) -> Option<Vec<Map<String, Value>>> {
    form.take::<ItemValues>(field)
}

struct ItemValues;

impl FormValue for ItemValues {
    type Input = Vec<Map<String, Value>>;

    const LIST: bool = true;

    fn decode(value: Value) -> Option<Self::Input> {
        match value {
            Value::Array(items) => items.into_iter().map(object).collect(),
            _ => None,
        }
    }

    fn encode(input: Self::Input) -> Value {
        Value::Array(input.into_iter().map(Value::Object).collect())
    }
}

#[cfg(test)]
mod tests {
    use laravel::validation::Rule;
    use serde_json::json;

    use super::*;
    use crate::entries::TextEntry;
    use crate::form::{FileUpload, Form, FormComponentSpec, Operation, TextInput};
    use crate::model_column::fixtures::{Comment, Post, User};
    use crate::ready::ready;

    impl HasQuery for Comment {
        type Query = Vec<String>;
    }

    impl HasKey for Comment {
        type Key = i64;

        const KEY_COLUMN: &'static str = "id";
    }

    impl Comment {
        pub(crate) fn replies(&self) -> Vec<Post> {
            Vec::new()
        }
    }

    impl<R: Fn(&Comment) -> Vec<N>, N: 'static> HasRelation<R> for Comment {
        type Related = N;
    }

    fn comments() -> Repeater<Post, Comment> {
        Repeater::has_many(Post::comments).schema(|item| {
            item.components((
                TextInput::new(Comment::VOTES).required().max_value(10),
                TextInput::new(Comment::RATING),
            ))
        })
    }

    fn threads() -> Repeater<Post, Comment> {
        Repeater::has_many(Post::comments).schema(|item| {
            item.components((
                TextInput::new(Comment::VOTES),
                Repeater::has_many(Comment::replies).schema(|reply| reply.components((TextInput::new(Post::TITLE),))),
            ))
        })
    }

    fn schema(repeater: &Repeater<Post, Comment>) -> Value {
        serde_json::to_value(repeater.spec.to_schema()).unwrap()
    }

    fn values(value: Value) -> Map<String, Value> {
        object(value).expect("an object")
    }

    fn child(index: usize, key: Option<&str>, values: Value) -> Child {
        Child {
            path: format!("comments.{index}"),
            index,
            key: key.map(Into::into),
            keys: ItemKeys {
                key: key.map(Into::into),
                lists: Vec::new(),
            },
            values: self::values(values),
            nested: Vec::new(),
            errors: InvalidInput::new(),
            invalid: "The :attribute field is invalid.".to_owned(),
        }
    }

    fn keyed(key: Option<&str>, lists: Vec<(&'static str, Vec<ItemKeys>)>) -> ItemKeys {
        ItemKeys {
            key: key.map(Into::into),
            lists,
        }
    }

    fn shapes(writes: &[ChildWrite<&'static str>]) -> Vec<(usize, Option<&'static str>, bool)> {
        writes
            .iter()
            .map(|write| match write {
                ChildWrite::Create(item) => (item.index, None, false),
                ChildWrite::Update(item, record) => (item.index, Some(*record), false),
                ChildWrite::Keep(item, record) => (item.index, Some(*record), true),
            })
            .collect()
    }

    fn error_keys(error: &laravel::Error) -> Vec<String> {
        let invalid = error.downcast_ref::<InvalidInput>().expect("field errors");
        invalid.errors().keys().cloned().collect()
    }

    #[test]
    fn the_field_is_named_after_the_relation_and_keeps_no_order_without_a_column() {
        let repeater = comments();
        let schema = schema(&repeater);
        assert_eq!(
            (&schema["component"], &schema["name"], &schema["default"]),
            (&json!("Repeater"), &json!("comments"), &json!([]))
        );
        assert_eq!(schema["withoutReordering"], json!(true));
        assert_eq!(schema["children"][0]["name"], json!("votes"));

        let form = Form::<Post>::new().components((repeater,));
        let has_many = form.spec.has_many("comments").expect("a has-many repeater");
        assert_eq!(has_many.related_model(), TypeId::of::<Comment>());
        assert_eq!(has_many.key(), "id");
        assert_eq!(has_many.fields(), ["votes", "rating"]);
        assert_eq!(has_many.order_column(), None);
        assert!(has_many.is_deletable());
        assert_eq!(has_many.limit(), Some(501));
    }

    #[test]
    fn an_order_column_lets_the_user_reorder_the_items() {
        let repeater = comments().order_column(Comment::VOTES).without_deleting();
        assert!(schema(&repeater).get("withoutReordering").is_none());
        let form = Form::<Post>::new().components((repeater.max_items_for_processing(1000),));
        let has_many = form.spec.has_many("comments").unwrap();
        assert_eq!(has_many.order_column(), Some("votes"));
        assert!(!has_many.is_deletable());
        assert_eq!(has_many.limit(), Some(1001));
    }

    #[test]
    fn no_other_field_is_a_has_many_repeater() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE),));
        assert!(form.spec.has_many("title").is_none());
        assert!(form.spec.has_many("comments").is_none());
    }

    #[test]
    fn a_record_shows_as_an_item_of_its_key_and_its_fields() {
        let form = Form::<Post>::new().components((comments(),));
        let record = json!({ "id": 3, "post_id": 1, "votes": 2, "rating": null, "created_at": "2026-12-03" });
        assert_eq!(
            form.spec.has_many("comments").unwrap().project(record),
            json!({ "id": 3, "votes": 2, "rating": null })
        );
    }

    #[test]
    fn an_item_shows_its_entries_but_not_its_passwords() {
        let repeater = Repeater::has_many(Post::comments).schema(|item| {
            item.components((
                TextInput::new(Comment::VOTES),
                TextInput::new(Comment::PIN).password(),
                TextEntry::new(Comment::RATING),
            ))
        });
        let form = Form::<Post>::new().components((repeater,));
        let has_many = form.spec.has_many("comments").unwrap();
        assert_eq!(has_many.fields(), ["votes", "pin"]);
        let record = json!({ "id": 3, "votes": 2, "pin": "1234", "rating": 4.5 });
        assert_eq!(has_many.project(record), json!({ "id": 3, "votes": 2, "rating": 4.5 }));
    }

    #[test]
    fn an_item_uploads_files_into_a_column_of_its_record() {
        let repeater = Repeater::has_many(Post::comments)
            .schema(|item| item.components((TextInput::new(Comment::VOTES), FileUpload::new(Comment::PIN))));
        let form = Form::<Post>::new().components((repeater,));
        let has_many = form.spec.has_many("comments").unwrap();
        assert_eq!(has_many.fields(), ["votes", "pin"]);
        assert_eq!(
            has_many.project(json!({ "id": 3, "pin": "decks/a.pdf", "votes": 1, "post_id": 2 })),
            json!({ "id": 3, "pin": "decks/a.pdf", "votes": 1 })
        );
    }

    #[test]
    fn each_item_is_validated_as_a_repeater_item_which_drops_its_key() {
        let form = Form::<Post>::new().components((comments(),));
        let validate = |input: Value| {
            ready(form.spec.validate(Operation::Edit, values(input), None, |_| -> Rule {
                unreachable!("no field is unique")
            }))
        };
        let error = validate(json!({ "comments": [{ "id": 3, "votes": 2 }, { "votes": 11 }] })).unwrap_err();
        assert_eq!(error_keys(&error), ["comments.1.votes"]);
        let written = validate(json!({ "comments": [{ "id": 3, "votes": 2 }] })).unwrap();
        assert_eq!(Value::Object(written), json!({ "comments": [{ "votes": 2 }] }));

        let input = values(json!({ "comments": [{ "id": 3, "votes": 2 }, { "votes": 1 }, { "id": "x7" }] }));
        let keys = ItemKeys::of(&form.spec, &input);
        assert_eq!(
            keys.list("comments").iter().map(ItemKeys::key).collect::<Vec<_>>(),
            [Some("3"), None, Some("x7")]
        );
        assert!(keys.list("tags").is_empty());
    }

    #[test]
    fn a_has_many_repeater_in_the_items_repeats_each_items_related_records() {
        let form = Form::<Post>::new().components((threads(),));
        let comments = form.spec.has_many("comments").unwrap();
        assert_eq!(
            comments.fields(),
            ["votes"],
            "a nested repeater is no column of the item"
        );
        let replies = form
            .spec
            .has_many("comments.replies")
            .expect("a nested has-many repeater");
        assert_eq!(replies.related_model(), TypeId::of::<Post>());
        assert_eq!(replies.fields(), ["title"]);
        assert!(form.spec.has_many("comments.votes").is_none());

        let input = values(json!({
            "comments": [
                { "id": 1, "votes": 2, "replies": [{ "id": 7, "title": "Yes" }, { "title": "No" }] },
                { "votes": 3, "replies": [{ "id": 9, "title": "Maybe" }] },
            ],
        }));
        let keys = ItemKeys::of(&form.spec, &input);
        assert_eq!(
            keys.list("comments"),
            [
                keyed(
                    Some("1"),
                    vec![("replies", vec![keyed(Some("7"), Vec::new()), keyed(None, Vec::new())])]
                ),
                keyed(None, vec![("replies", vec![keyed(Some("9"), Vec::new())])]),
            ]
        );

        let validated = ready(form.spec.validate(Operation::Edit, input, None, |_| -> Rule {
            unreachable!("no field is unique")
        }))
        .unwrap();
        let items = ItemValues::decode(validated["comments"].clone()).expect("the comments' items");
        let children = Children::of(
            "comments",
            items,
            comments,
            keys.list("comments"),
            "The :attribute field is invalid.",
        );
        let mut items = children.items.into_iter();
        let mut first = items.next().unwrap();
        assert_eq!(Value::Object(first.values.clone()), json!({ "votes": 2 }));
        let replies = first.children("replies", replies).expect("the item writes its replies");
        let paths: Vec<(&str, Option<&str>)> = replies
            .items
            .iter()
            .map(|reply| (reply.path.as_str(), reply.key.as_deref()))
            .collect();
        assert_eq!(
            paths,
            [("comments.0.replies.0", Some("7")), ("comments.0.replies.1", None)]
        );
        assert!(first.children("replies", comments).is_none(), "taken once");
    }

    #[test]
    fn a_list_in_the_items_holds_no_more_items_than_it_processes() {
        let repeater = Repeater::has_many(Post::comments).schema(|item| {
            item.components((Repeater::has_many(Comment::replies)
                .schema(|reply| reply.components((TextInput::new(Post::TITLE),)))
                .max_items_for_processing(1),))
        });
        let form = Form::<Post>::new().components((repeater,));
        let one = values(json!({ "comments": [{ "replies": [{ "title": "A" }] }] }));
        assert!(form.spec.check_items_for_processing(&one).is_ok());
        let two = values(json!({ "comments": [{ "replies": [{ "title": "A" }] }, { "replies": [{}, {}] }] }));
        assert_eq!(
            form.spec
                .check_items_for_processing(&two)
                .unwrap_err()
                .status()
                .as_u16(),
            413
        );
    }

    #[test]
    fn items_update_the_records_whose_keys_they_carry_once_and_create_the_others() {
        let stored = vec![
            ("one", json!({ "id": 1, "votes": 1 })),
            ("two", json!({ "id": 2, "votes": 2 })),
            ("three", json!({ "id": 3, "votes": 3 })),
        ];
        let children = Children {
            items: vec![
                child(0, Some("2"), json!({ "votes": 5 })),
                child(1, Some("1"), json!({ "votes": 1 })),
                child(2, Some("1"), json!({ "votes": 1 })),
                child(3, Some("99"), json!({ "votes": 4 })),
                child(4, None, json!({ "votes": 6 })),
            ],
        };
        let ChildWrites { writes, left_out } = children.pair(stored, "id", None);
        assert_eq!(
            shapes(&writes),
            [
                (0, Some("two"), false),
                (1, Some("one"), true),
                (2, None, false),
                (3, None, false),
                (4, None, false)
            ],
            "the first item to carry a record's key, which changes nothing, keeps it"
        );
        assert_eq!(left_out, ["three"]);
    }

    #[test]
    fn a_layouts_values_update_the_one_record_whatever_key_they_carry() {
        let one = |key: Option<&str>, votes: i64| Children {
            items: vec![child(0, key, json!({ "votes": votes }))],
        };
        let stored = || Some(("one", json!({ "id": 1, "votes": 1 })));
        let shape = |write: Option<ChildWrite<&'static str>>| shapes(write.as_slice());
        assert_eq!(shape(one(None, 5).pair_one(stored(), "id")), [(0, Some("one"), false)]);
        assert_eq!(
            shape(one(Some("1"), 1).pair_one(stored(), "id")),
            [(0, Some("one"), true)]
        );
        assert_eq!(shape(one(None, 5).pair_one(None, "id")), [(0, None, false)]);
    }

    #[test]
    fn only_the_records_that_the_version_check_saw_are_paired() {
        let mut stored = vec![
            ("one", json!({ "id": 1, "votes": 1 })),
            ("added", json!({ "id": 2, "votes": 2 })),
            ("three", json!({ "id": "3", "votes": 3 })),
        ];
        let checked = [
            keyed(Some("1"), Vec::new()),
            keyed(Some("3"), Vec::new()),
            keyed(None, Vec::new()),
        ];
        Children::retain_checked(&mut stored, "id", &checked);
        assert_eq!(
            stored.iter().map(|(record, _)| *record).collect::<Vec<_>>(),
            ["one", "three"]
        );
    }

    #[test]
    fn a_nested_list_pairs_with_what_the_check_saw_of_its_own_record() {
        let checked = [
            keyed(Some("1"), vec![("replies", vec![keyed(Some("7"), Vec::new())])]),
            keyed(Some("2"), vec![("replies", vec![keyed(Some("9"), Vec::new())])]),
        ];
        let item = child(0, Some("2"), json!({}));
        assert_eq!(item.checked(&checked, "replies"), [keyed(Some("9"), Vec::new())]);
        assert!(child(1, None, json!({})).checked(&checked, "replies").is_empty());

        let mut stored = vec![("seven", json!({ "id": 7 })), ("nine", json!({ "id": 9 }))];
        Children::retain_checked(&mut stored, "id", item.checked(&checked, "replies"));
        assert_eq!(stored.iter().map(|(record, _)| *record).collect::<Vec<_>>(), ["nine"]);
    }

    #[test]
    fn an_item_that_moves_changes_its_record_when_the_order_is_kept() {
        let stored = vec![
            ("one", json!({ "id": 1, "votes": 1, "position": 1 })),
            ("two", json!({ "id": 2, "votes": 2, "position": 2 })),
        ];
        let children = || Children {
            items: vec![
                child(0, Some("2"), json!({ "votes": 2 })),
                child(1, Some("1"), json!({ "votes": 1 })),
            ],
        };
        let moved = children().pair(stored.clone(), "id", Some("position"));
        assert_eq!(
            shapes(&moved.writes),
            [(0, Some("two"), false), (1, Some("one"), false)]
        );
        let unordered = children().pair(stored, "id", None);
        assert_eq!(
            shapes(&unordered.writes),
            [(0, Some("two"), true), (1, Some("one"), true)]
        );
        assert!(unordered.left_out.is_empty());
    }

    #[test]
    fn an_item_decodes_its_values_and_reports_those_that_do_not_under_its_path() {
        let mut item = child(1, None, json!({ "votes": "7", "rating": "high" }));
        assert_eq!(item.take::<i32>("votes"), Some(7));
        assert_eq!(item.take::<Option<f64>>("rating"), None);
        assert_eq!(item.take::<i32>("missing"), None);
        assert_eq!(item.position::<i16>().unwrap(), 2);
        assert_eq!(item.position::<Option<i64>>().unwrap(), Some(2));
        assert_eq!(error_keys(&item.finish().unwrap_err()), ["comments.1.rating"]);

        let last = child(i16::MAX as usize, None, json!({}));
        assert_eq!(last.position::<i16>().unwrap_err().status().as_u16(), 413);
    }

    #[test]
    fn hooks_run_on_the_related_record_for_the_panels_user() {
        let repeater = comments().after_create(async |comment: &Comment, user: &User| {
            let _ = (comment, user);
            Err(laravel::abort_with(409, "created"))
        });
        let form = Form::<Post>::new().components((repeater,));
        let has_many = form.spec.has_many("comments").unwrap();
        let error = ready(has_many.run_hook(ChildMoment::AfterCreate, &Comment, &User)).unwrap_err();
        assert_eq!(error.status().as_u16(), 409);
        assert!(ready(has_many.run_hook(ChildMoment::AfterSave, &Comment, &User)).is_ok());
        assert_eq!(
            ready(has_many.run_hook(ChildMoment::AfterCreate, &Comment, &Post))
                .unwrap_err()
                .status()
                .as_u16(),
            500
        );
        assert!(has_many.hook_problems::<User>("comments").is_empty());
    }

    #[test]
    fn a_hook_that_takes_another_user_keeps_the_panel_from_booting() {
        let repeater = Repeater::has_many(Post::comments).schema(|item| {
            item.components((Repeater::has_many(Comment::replies)
                .schema(|reply| reply.components((TextInput::new(Post::TITLE),)))
                .after_delete(async |_: &Post, _: &Post| Ok(())),))
        });
        let form = Form::<Post>::new().components((repeater,));
        let problems = form
            .spec
            .has_many("comments")
            .unwrap()
            .hook_problems::<User>("comments");
        assert_eq!(problems.len(), 1);
        assert!(
            problems[0].starts_with("the `comments.replies` repeater's `after_delete` takes a `"),
            "{problems:?}"
        );
    }

    #[test]
    #[should_panic(expected = "the `comments` field of the `posts` repeater's items can't be a has-many repeater")]
    fn a_json_list_can_not_repeat_related_records() {
        let _ = Repeater::<Comment, Post>::list("posts", false).schema(|item| item.components((comments(),)));
    }
}
