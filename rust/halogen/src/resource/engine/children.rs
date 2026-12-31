use std::any::TypeId;
use std::collections::BTreeMap;
use std::fmt;

use laravel::db::{self, Builder, Condition};
use laravel::model::{CreateBuilder, Model};
use laravel::validation::Unique;
use serde::Serialize;
use serde_json::{Map, Value};

use super::deletes::in_use;
use super::finders::key_value;
use super::model::ModelFacts;
use super::record_files::Table;
use super::related::missing_rule;
use super::related_values::{PrecedingWrite, RelatedFiles, RelatedValue, RelatedWrite, Taken};
use super::writer::{ChildAccess, Writer};
use super::writes::EditForm;
use crate::RecordAbility;
use crate::events::{FieldChange, MASKED};
use crate::form::input::{FormInput, to_wire};
use crate::form::passwords::{put_redacted, redact};
use crate::form::spec::FormSpec;
use crate::form::{
    Child, ChildMoment, ChildWrite, ChildWrites, Children, Field, FieldAccess, HasMany, ItemKeys, Items, Operation,
    kept_children_error,
};
use crate::model_database::is_null;
use crate::resource::{BoxFuture, ErasedRecord};
use crate::table::option_text;
use crate::tenancy::ownership::owner_of;

/// The condition that keeps the records of a model out of the trash of its resource in the panel, or
/// `None` where that keeps none.
pub type Untrashed = fn(TypeId) -> BoxFuture<'static, Option<Condition>>;

/// A has-many repeater of a resource's form, or of the items of another, whose items are the
/// related records of its relation, or a layout of the form over the one record of a relation.
pub struct ChildFact {
    path: &'static str,
    name: &'static str,
    records: Box<dyn ChildRecords>,
    nested: Vec<ChildFact>,
    one: Option<One>,
}

struct One {
    precedes: bool,
    unique: fn(&str) -> Option<Unique>,
}

impl ChildFact {
    pub(in crate::resource) fn name(&self) -> &'static str {
        self.name
    }

    pub(in crate::resource) fn path(&self) -> &'static str {
        self.path
    }

    pub(in crate::resource) fn nested_children(&self) -> &[Self] {
        &self.nested
    }

    pub(super) fn table(&self) -> Table {
        self.records.table()
    }

    // Whether the field is a layout over the one record of the relation.
    pub(super) fn is_one(&self) -> bool {
        self.one.is_some()
    }

    // Whether the form's record holds the related record's key, so that a save writes the related record first.
    pub(super) fn precedes(&self) -> bool {
        self.one.as_ref().is_some_and(|one| one.precedes)
    }

    pub(super) fn is_required_by(&self, model: &ModelFacts) -> bool {
        self.precedes() && model.foreign_key(self.name).is_some_and(|foreign| foreign.required)
    }

    // The related model's columns that a create must set and that the layout's fields could leave out.
    pub(super) fn required(&self) -> Vec<&'static str> {
        self.records.required()
    }

    pub(super) fn has_unique_rule(&self, column: &str) -> bool {
        self.one.as_ref().is_some_and(|one| (one.unique)(column).is_some())
    }

    // The `unique` rule of the related model's `column`, without the record `own`.
    pub(super) fn unique_rule(&self, column: &str, own: Option<&ErasedRecord<'_>>) -> laravel::Result<Unique> {
        let rule = self.one.as_ref().and_then(|one| (one.unique)(column));
        self.records.unique(column, rule, own)
    }

    // The one related record that `parent` has, with its JSON, locked for the update when `lock`.
    pub(super) async fn load_one(
        &self,
        parent: &ErasedRecord<'_>,
        field: &HasMany,
        untrashed: Untrashed,
        lock: bool,
    ) -> laravel::Result<Option<(ErasedRecord<'static>, Value)>> {
        Ok(self.kept(parent, field, untrashed, lock).await?.into_iter().next())
    }

    // The related records of `parent` outside the trash, each with its JSON, locked for the update when `lock`.
    async fn kept(
        &self,
        parent: &ErasedRecord<'_>,
        field: &HasMany,
        untrashed: Untrashed,
        lock: bool,
    ) -> laravel::Result<Vec<(ErasedRecord<'static>, Value)>> {
        let untrashed = untrashed(field.related_model()).await?;
        self.records.load(parent, field, untrashed, lock).await
    }

    // The related records of `parent` that the field edits, each with its key as an item carries it.
    pub(in crate::resource) async fn keyed(
        &self,
        parent: &ErasedRecord<'_>,
        field: &HasMany,
        untrashed: Untrashed,
    ) -> laravel::Result<Vec<(Option<String>, ErasedRecord<'static>)>> {
        let records = self.kept(parent, field, untrashed, false).await?.into_iter();
        Ok(records
            .map(|(record, json)| (option_text(&json[field.key()]), record))
            .collect())
    }

    // Whether the related record that `parent` has is in the trash, once `load_one` found none.
    pub(super) async fn is_in_trash(
        &self,
        parent: &ErasedRecord<'_>,
        field: &HasMany,
        untrashed: Untrashed,
    ) -> laravel::Result<bool> {
        Ok(untrashed(field.related_model()).await?.is_some() && self.records.any(parent).await?)
    }

    // `child`, a related record, as the field's item, with those of the repeaters in it and what they leave out.
    async fn item(
        &self,
        child: &ErasedRecord<'_>,
        field: &HasMany,
        untrashed: Untrashed,
    ) -> laravel::Result<(Value, LeftOut)> {
        let mut left_out = LeftOut::default();
        let json = self.records.json(child)?;
        let item = item_of(self, (child, json), field, untrashed, false, &mut left_out, "").await?;
        Ok((item, left_out))
    }

    pub(super) fn key_of(&self, child: &ErasedRecord<'_>, field: &HasMany) -> laravel::Result<Value> {
        Ok(self.records.json(child)?[field.key()].take())
    }

    // Makes `value`, the items of the repeater `field`, those of a new record, for a writer with `access` to the fields
    // beside it: without their keys, and without the lists that the user may not write or whose records they may not
    // create, whose labels `left` takes unless the user doesn't see them.
    pub(super) fn renew<'a>(
        &'a self,
        writer: &'a dyn Writer,
        field: &'a Field,
        access: &'a FieldAccess,
        value: &'a mut Value,
        left: &'a mut Vec<String>,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let Some(items) = value.as_array_mut().filter(|items| !items.is_empty()) else {
                return Ok(());
            };
            if access.is_hidden(self.name) {
                items.clear();
                return Ok(());
            }
            let mut writes = field.is_writable_on(Operation::Create) && !access.is_read_only(self.name);
            if writes {
                writes = writer.child_policy(self.path)?.can_create().await?;
            }
            if !writes {
                items.clear();
                let label = field.label();
                if !left.contains(&label) {
                    left.push(label);
                }
                return Ok(());
            }
            let key = field.items().and_then(Items::key);
            let fields = item_fields(field);
            for item in items.iter_mut().filter_map(Value::as_object_mut) {
                if let Some(key) = key {
                    item.remove(key);
                }
                for nested in &self.nested {
                    if let Some(field) = fields.iter().copied().find(|field| field.name() == nested.name)
                        && let Some(value) = item.get_mut(nested.name)
                    {
                        nested
                            .renew(writer, field, access.items(self.name), value, left)
                            .await?;
                    }
                }
            }
            Ok(())
        })
    }

    /// The repeater at `path`, the field `name` of its form, whose items are the records that
    /// `relation` relates to a record of `P`: `create` inserts one from an item through the relation's
    /// query, `update` writes an item to one and `delete` deletes one, each through the related
    /// model's setters.
    pub fn new<P: Model, N: Model + Serialize>(
        path: &'static str,
        name: &'static str,
        relation: fn(&P) -> Builder<N>,
        create: for<'a> fn(Builder<N>, &'a mut Child) -> BoxFuture<'a, N>,
        update: for<'a> fn(&'a mut N, &'a mut Child) -> BoxFuture<'a, ()>,
        delete: fn(N) -> BoxFuture<'static, ()>,
    ) -> Self {
        Self {
            path,
            name,
            records: Box::new(ChildOf {
                path,
                relation,
                query: None,
                create,
                update,
                delete,
            }),
            nested: Vec::new(),
            one: None,
        }
    }

    /// The layout over the record that `relation`, a `#[belongs_to]` relation, relates to a record of
    /// `P`, which a save writes before that record: `create` inserts one through `query`, the related
    /// model's own, and `unique` gives the `unique` rule of a column.
    pub fn belongs_to<P: Model, N: Model + Serialize>(
        name: &'static str,
        relation: fn(&P) -> Builder<N>,
        query: fn() -> Builder<N>,
        create: for<'a> fn(Builder<N>, &'a mut Child) -> BoxFuture<'a, N>,
        update: for<'a> fn(&'a mut N, &'a mut Child) -> BoxFuture<'a, ()>,
        delete: fn(N) -> BoxFuture<'static, ()>,
        unique: fn(&str) -> Option<Unique>,
    ) -> Self {
        Self {
            path: name,
            name,
            records: Box::new(ChildOf {
                path: name,
                relation,
                query: Some(query),
                create,
                update,
                delete,
            }),
            nested: Vec::new(),
            one: Some(One { precedes: true, unique }),
        }
    }

    /// The layout over the one record of a `#[has_one]` relation, which a save writes after the form's
    /// record, and whose columns' `unique` rules `unique` gives.
    #[must_use]
    pub fn has_one(mut self, unique: fn(&str) -> Option<Unique>) -> Self {
        self.one = Some(One {
            precedes: false,
            unique,
        });
        self
    }

    /// With `nested`, the repeaters of its items.
    #[must_use]
    pub fn nested(mut self, nested: Vec<Self>) -> Self {
        self.nested = nested;
        self
    }
}

impl fmt::Debug for ChildFact {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ChildFact")
            .field("path", &self.path)
            .field("nested", &self.nested)
            .finish_non_exhaustive()
    }
}

trait ChildRecords: Send + Sync {
    fn table(&self) -> Table;

    fn load<'a>(
        &'a self,
        parent: &'a ErasedRecord<'a>,
        field: &'a HasMany,
        untrashed: Option<Condition>,
        lock: bool,
    ) -> BoxFuture<'a, Vec<(ErasedRecord<'static>, Value)>>;

    fn all<'a>(
        &'a self,
        parent: &'a ErasedRecord<'a>,
        untrashed: Option<Condition>,
    ) -> BoxFuture<'a, Vec<ErasedRecord<'static>>>;

    fn any<'a>(&'a self, parent: &'a ErasedRecord<'a>) -> BoxFuture<'a, bool>;

    // Without a `parent`, as a `#[belongs_to]` relation's record, the related model's own query creates it.
    fn create<'a>(
        &'a self,
        parent: Option<&'a ErasedRecord<'a>>,
        item: &'a mut Child,
    ) -> BoxFuture<'a, ErasedRecord<'static>>;

    fn update<'a>(&'a self, child: &'a mut ErasedRecord<'static>, item: &'a mut Child) -> BoxFuture<'a, ()>;

    fn json(&self, child: &ErasedRecord<'_>) -> laravel::Result<Value>;

    // The value of `child`'s `column`, or `None` when it holds none.
    fn column_value(&self, child: &ErasedRecord<'_>, column: &str) -> laravel::Result<Option<db::Value<'static>>>;

    fn required(&self) -> Vec<&'static str>;

    fn unique(&self, column: &str, rule: Option<Unique>, own: Option<&ErasedRecord<'_>>) -> laravel::Result<Unique>;

    fn delete(&self, child: ErasedRecord<'static>) -> BoxFuture<'static, ()>;

    fn copy(&self, child: &ErasedRecord<'_>) -> laravel::Result<ErasedRecord<'static>>;
}

struct ChildOf<P, N> {
    path: &'static str,
    relation: fn(&P) -> Builder<N>,
    query: Option<fn() -> Builder<N>>,
    create: for<'a> fn(Builder<N>, &'a mut Child) -> BoxFuture<'a, N>,
    update: for<'a> fn(&'a mut N, &'a mut Child) -> BoxFuture<'a, ()>,
    delete: fn(N) -> BoxFuture<'static, ()>,
}

impl<P: Model, N: Model + Serialize> ChildRecords for ChildOf<P, N> {
    fn table(&self) -> Table {
        Table {
            connection: N::META.connection,
            name: N::META.table,
            columns: N::META.columns.iter().map(|column| column.name).collect(),
        }
    }

    fn load<'a>(
        &'a self,
        parent: &'a ErasedRecord<'a>,
        field: &'a HasMany,
        untrashed: Option<Condition>,
        lock: bool,
    ) -> BoxFuture<'a, Vec<(ErasedRecord<'static>, Value)>> {
        Box::pin(async move {
            let related = outside((self.relation)(parent.downcast_ref()?), untrashed);
            let records = related_records(related, field, lock).await?;
            Ok(records
                .into_iter()
                .map(|(record, json)| (ErasedRecord::owned(self.path, record), json))
                .collect())
        })
    }

    fn all<'a>(
        &'a self,
        parent: &'a ErasedRecord<'a>,
        untrashed: Option<Condition>,
    ) -> BoxFuture<'a, Vec<ErasedRecord<'static>>> {
        Box::pin(async move {
            let records = outside((self.relation)(parent.downcast_ref()?), untrashed)
                .get()
                .await?;
            Ok(records
                .into_iter()
                .map(|record| ErasedRecord::owned(self.path, record))
                .collect())
        })
    }

    fn any<'a>(&'a self, parent: &'a ErasedRecord<'a>) -> BoxFuture<'a, bool> {
        Box::pin(async move { (self.relation)(parent.downcast_ref()?).exists().await })
    }

    fn create<'a>(
        &'a self,
        parent: Option<&'a ErasedRecord<'a>>,
        item: &'a mut Child,
    ) -> BoxFuture<'a, ErasedRecord<'static>> {
        Box::pin(async move {
            let query = match (self.query, parent) {
                (Some(query), _) => query(),
                (None, Some(parent)) => (self.relation)(parent.downcast_ref()?),
                (None, None) => {
                    return Err(laravel::Error::msg(format!(
                        "the `{}` relation's record needs the record that it belongs to",
                        self.path
                    )));
                }
            };
            let child = (self.create)(query, item).await?;
            if let Some(owner) = owner_of::<N, Condition, CreateBuilder<N>>(None) {
                (owner.attach)(&child, false).await?;
            }
            Ok(ErasedRecord::owned(self.path, child))
        })
    }

    fn json(&self, child: &ErasedRecord<'_>) -> laravel::Result<Value> {
        Ok(to_wire(serde_json::to_value(child.downcast_ref::<N>()?)?))
    }

    fn column_value(&self, child: &ErasedRecord<'_>, name: &str) -> laravel::Result<Option<db::Value<'static>>> {
        let child = child.downcast_ref::<N>()?;
        let column = N::META.columns.iter().find(|column| column.name == name);
        Ok(column
            .map(|column| (column.value)(child).into_owned())
            .filter(|value| !is_null(value) && !matches!(value, db::Value::Text(Some(text)) if text.is_empty())))
    }

    // Without a has-one's foreign key, which its relation fills in.
    fn required(&self) -> Vec<&'static str> {
        N::META
            .columns
            .iter()
            .filter(|column| column.required && (self.query.is_some() || column.relations.is_empty()))
            .map(|column| column.name)
            .collect()
    }

    fn unique(&self, column: &str, rule: Option<Unique>, own: Option<&ErasedRecord<'_>>) -> laravel::Result<Unique> {
        let rule = rule.ok_or_else(|| missing_rule::<N>(column))?;
        let rule = match owner_of::<N, Condition, CreateBuilder<N>>(None).and_then(|owner| (owner.condition)()) {
            Some(tenant) => rule.filter(tenant),
            None => rule,
        };
        Ok(match own {
            Some(own) => rule
                .ignore(key_value(own.downcast_ref::<N>()?))
                .ignore_column(N::META.key.name()),
            None => rule,
        })
    }

    fn update<'a>(&'a self, child: &'a mut ErasedRecord<'static>, item: &'a mut Child) -> BoxFuture<'a, ()> {
        match child.downcast_mut() {
            Ok(child) => (self.update)(child, item),
            Err(error) => Box::pin(async { Err(error) }),
        }
    }

    fn delete(&self, child: ErasedRecord<'static>) -> BoxFuture<'static, ()> {
        match child.downcast() {
            Ok(child) => (self.delete)(child),
            Err(error) => Box::pin(async { Err(error) }),
        }
    }

    fn copy(&self, child: &ErasedRecord<'_>) -> laravel::Result<ErasedRecord<'static>> {
        Ok(ErasedRecord::owned(self.path, child.downcast_ref::<N>()?.clone()))
    }
}

/// A create of a related record through `query`, with the request's tenant written in when a
/// tenant-owned resource owns the model.
///
/// # Errors
///
/// When the owner can't write the tenant in.
pub fn tenant_create<N: Model>(query: Builder<N>) -> laravel::Result<N::Create> {
    let create = query.create();
    match owner_of::<N, Condition, CreateBuilder<N>>(None) {
        Some(owner) => Ok((owner.fill)(create.into())?.into()),
        None => Ok(create),
    }
}

fn outside<N: Model>(query: Builder<N>, untrashed: Option<Condition>) -> Builder<N> {
    match untrashed {
        Some(untrashed) => query.filter(untrashed),
        None => query,
    }
}

// The related records that `query` finds, with their JSON, in the order of the repeater's order column, else of their
// keys, as many as the repeater reads, locked for the update when `lock`.
async fn related_records<N: Model + Serialize>(
    query: Builder<N>,
    field: &HasMany,
    lock: bool,
) -> laravel::Result<Vec<(N, Value)>> {
    let mut query = query;
    if lock {
        query = query.lock_for_update();
    }
    if let Some(order) = field.order_column() {
        query = query.order_by(db::col(format!("{}.{order}", N::META.table)).order(db::Direction::Asc));
    }
    query = query.order_by(N::META.key);
    if let Some(limit) = field.is_one().then_some(1).or(field.limit()) {
        query = query.limit(limit);
    }
    query
        .get()
        .await?
        .into_iter()
        .map(|record| {
            let json = to_wire(serde_json::to_value(&record)?);
            Ok((record, json))
        })
        .collect()
}

// The items of a has-many repeater, or the record of a layout over a `#[has_one]` relation, which the save writes once
// the record is written, or over a `#[belongs_to]` relation, which it writes before. A version check locks them until
// the save's transaction ends, so that no other save changes or deletes them before it writes its items.
impl RelatedValue for ChildFact {
    fn name(&self) -> &'static str {
        self.name
    }

    fn load<'a>(
        &'a self,
        edit: &'a EditForm<'a>,
        record: &'a ErasedRecord<'a>,
        lock: bool,
    ) -> BoxFuture<'a, Option<Value>> {
        Box::pin(async move {
            match edit.form.has_many(self.name) {
                Some(field) => Ok(Some(load_children(self, record, field, edit.untrashed, lock).await?.0)),
                None => Ok(None),
            }
        })
    }

    fn access<'a>(
        &'a self,
        edit: &'a EditForm<'a>,
        writer: &'a dyn Writer,
        record: Option<&'a ErasedRecord<'a>>,
        access: &'a mut FieldAccess,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            match self.layout(edit.form) {
                Some(field) => self.layout_access(edit, field, writer, record, access).await,
                None => Ok(()),
            }
        })
    }

    fn is_required_by(&self, model: &ModelFacts) -> bool {
        ChildFact::is_required_by(self, model)
    }

    fn pairs_items(&self) -> bool {
        true
    }

    fn check<'a>(
        &'a self,
        form: &'a FormSpec,
        writer: &'a dyn Writer,
        input: &'a FormInput,
        record: Option<&'a ErasedRecord<'a>>,
        _: Option<&'a Map<String, Value>>,
        _: &'a RelatedFiles,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            match self.layout(form) {
                Some(field) => self.check_unique(form, field, writer, input, record).await,
                None => Ok(()),
            }
        })
    }

    fn is_overtaken(&self, edit: &EditForm<'_>, form: &FormInput, keys: &ItemKeys, stored: &Value) -> bool {
        self.layout(edit.form)
            .is_some_and(|field| self.names_another(field, form, keys, stored))
    }

    fn take(&self, edit: &EditForm<'_>, form: &mut FormInput, keys: &ItemKeys) -> Option<Taken> {
        let field = edit.form.has_many(self.name)?;
        Children::take(form, self.name, field, keys).map(|items| Box::new(items) as Taken)
    }

    fn write<'a>(&'a self, write: RelatedWrite<'a>, taken: Taken) -> BoxFuture<'a, Option<FieldChange>> {
        Box::pin(async move {
            let items = *taken
                .downcast::<Children>()
                .map_err(|_| laravel::Error::msg("a has-many repeater takes its items"))?;
            let Some(field) = write.edit.form.has_many(self.name) else {
                return Ok(None);
            };
            let untrashed = write.edit.untrashed;
            let (old, before) = if write.created {
                (Value::Null, LeftOut::default())
            } else {
                load_children(self, write.record, field, untrashed, false).await?
            };
            let checked = write.checked.map(|checked| checked.list(self.name));
            if !write_items(write.writer, self, write.record, items, field, write.created, checked).await? {
                return Ok(None);
            }
            let (new, after) = load_children(self, write.record, field, untrashed, false).await?;
            let mut change = FieldChange {
                field: self.name.to_owned(),
                label: None,
                old,
                new,
                ..FieldChange::default()
            };
            after.tell(&before, write.edit.form, &mut change);
            Ok(Some(change))
        })
    }

    fn precedes(&self) -> bool {
        ChildFact::precedes(self)
    }

    // A record that the layout creates gives the record its foreign key.
    fn write_before<'a>(
        &'a self,
        write: PrecedingWrite<'a>,
        form: &'a mut FormInput,
        taken: Taken,
    ) -> BoxFuture<'a, Option<FieldChange>> {
        Box::pin(async move {
            let items = *taken
                .downcast::<Children>()
                .map_err(|_| laravel::Error::msg("a layout takes its record's values"))?;
            let Some(field) = write.edit.form.has_many(self.name) else {
                return Ok(None);
            };
            let untrashed = write.edit.untrashed;
            let (stored, (old, before)) = match write.record {
                Some(record) => (
                    self.load_one(record, field, untrashed, false).await?,
                    load_children(self, record, field, untrashed, false).await?,
                ),
                None => (None, (Value::Null, LeftOut::default())),
            };
            let creates = stored.is_none();
            let Some(item) = items.pair_one(stored, field.key()) else {
                return Ok(None);
            };
            let checked = write.checked.map(|checked| checked.list(self.name));
            let mut policy = write.writer.child_policy(self.path)?;
            let (related, wrote) = write_item(write.writer, self, None, item, field, &mut *policy, checked).await?;
            let change = if wrote {
                let (new, after) = self.item(&related, field, untrashed).await?;
                let mut change = FieldChange {
                    field: self.name.to_owned(),
                    label: None,
                    old,
                    new,
                    ..FieldChange::default()
                };
                after.tell(&before, write.edit.form, &mut change);
                Some(change)
            } else {
                None
            };
            if creates {
                let foreign = write.edit.model.and_then(|model| model.foreign_key(self.name));
                let foreign = foreign.map(|foreign| foreign.name);
                form.relate(self.name, foreign.zip(Some(self.key_of(&related, field)?)), related);
            }
            Ok(change)
        })
    }
}

// The columns of the related records that a field edits and that their items leave out, a password's and one that the
// model doesn't serialize, each by its path: the record's key and the field's name in a list, and the name alone in a
// layout.
#[derive(Default)]
struct LeftOut(BTreeMap<String, Option<db::Value<'static>>>);

impl LeftOut {
    // Whether the write changed a column under `path` from `before`. That of a record that it deleted went with the
    // record.
    fn changed(&self, before: &Self, path: &str) -> bool {
        self.0
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .any(|(name, value)| before.held(name) != value.as_ref())
    }

    fn held(&self, name: &str) -> Option<&db::Value<'static>> {
        self.0.get(name)?.as_ref()
    }

    // Masks what `change` says of the related records, once the write changed such a column of theirs from `before`: a
    // list whole, and in a layout's record each column that changed.
    fn tell(&self, before: &Self, form: &FormSpec, change: &mut FieldChange) {
        let Some(field) = field_of(form, &change.field) else {
            return;
        };
        if !field.items().is_some_and(Items::is_one) {
            if self.changed(before, "") {
                redact(&mut change.old);
                redact(&mut change.new);
            }
            return;
        }
        for field in item_fields(field) {
            let name = field.name();
            if before.held(name) != self.held(name) {
                let held = |left_out: &Self| left_out.held(name).map_or(Value::Null, |_| MASKED.into());
                put_redacted(&mut change.old, name, held(before));
                put_redacted(&mut change.new, name, held(self));
            } else if self.changed(before, &format!("{name}/")) {
                for record in [&mut change.old, &mut change.new] {
                    let list = record.get(name).cloned().unwrap_or_default();
                    put_redacted(record, name, list);
                }
            }
        }
    }
}

pub(super) fn field_of<'a>(form: &'a FormSpec, name: &str) -> Option<&'a Field> {
    form.fields().find(|field| field.name() == name)
}

fn item_fields(field: &Field) -> Vec<&Field> {
    let kinds = field.items().map(Items::kinds).unwrap_or_default();
    kinds.into_iter().flat_map(|kind| kind.form.fields()).collect()
}

// The related records of the repeater that `field` describes, which `parent` has, as its items, each with those of the
// repeaters in its items, locked for the update when `lock`, and what they leave out. A layout's one record is that
// item alone, or `null`.
async fn load_children(
    fact: &ChildFact,
    parent: &ErasedRecord<'_>,
    field: &HasMany,
    untrashed: Untrashed,
    lock: bool,
) -> laravel::Result<(Value, LeftOut)> {
    let mut left_out = LeftOut::default();
    let items = load_items(fact, parent, field, untrashed, lock, &mut left_out, "").await?;
    Ok((items, left_out))
}

fn load_items<'a>(
    fact: &'a ChildFact,
    parent: &'a ErasedRecord<'a>,
    field: &'a HasMany,
    untrashed: Untrashed,
    lock: bool,
    left_out: &'a mut LeftOut,
    path: &'a str,
) -> BoxFuture<'a, Value> {
    Box::pin(async move {
        let mut items = Vec::new();
        for (record, json) in fact.kept(parent, field, untrashed, lock).await? {
            let path = if field.is_one() {
                path.to_owned()
            } else {
                format!("{path}{}/", json[field.key()])
            };
            items.push(item_of(fact, (&record, json), field, untrashed, lock, left_out, &path).await?);
        }
        Ok(if field.is_one() {
            items.pop().unwrap_or_default()
        } else {
            Value::Array(items)
        })
    })
}

async fn item_of(
    fact: &ChildFact,
    (record, json): (&ErasedRecord<'_>, Value),
    field: &HasMany,
    untrashed: Untrashed,
    lock: bool,
    left_out: &mut LeftOut,
    path: &str,
) -> laravel::Result<Value> {
    let mut item = field.project(json);
    for name in field.fields().iter().filter(|name| item.get(**name).is_none()) {
        let value = fact.records.column_value(record, name)?;
        left_out.0.insert(format!("{path}{name}"), value);
    }
    for nested in &fact.nested {
        if let (Value::Object(values), Some(nested_field)) = (&mut item, field.has_many(nested.name)) {
            let path = format!("{path}{}/", nested.name);
            let loaded = load_items(nested, record, nested_field, untrashed, lock, left_out, &path).await?;
            values.insert(nested.name.to_owned(), loaded);
        }
    }
    Ok(item)
}

// The items of the repeaters in an item, with the repeater that takes them and the keys that a version check saw.
type Nested<'a> = Vec<Option<(&'a HasMany, Children, Option<&'a [ItemKeys]>)>>;

// Writes `items`, the items of the repeater that `field` describes, as the related records of `parent`, which the save
// `created` or updated, each authorized by the policy of its model's resource, and those of the repeaters in each item
// right after it. An update whose version check locked the related records passes the keys it saw as `checked`: the
// items pair with those records only, so that one that another save added since stays as it is. Returns whether it
// wrote any record.
fn write_items<'a>(
    writer: &'a dyn Writer,
    fact: &'a ChildFact,
    parent: &'a ErasedRecord<'a>,
    items: Children,
    field: &'a HasMany,
    created: bool,
    checked: Option<&'a [ItemKeys]>,
) -> BoxFuture<'a, bool> {
    Box::pin(async move {
        let key = field.key();
        let mut policy = writer.child_policy(fact.path)?;
        let mut stored = if created {
            Vec::new()
        } else {
            fact.kept(parent, field, writer.untrashed(), false).await?
        };
        if let Some(checked) = checked {
            Children::retain_checked(&mut stored, key, checked);
        }
        let ChildWrites { writes, left_out } = if field.is_one() {
            ChildWrites {
                writes: items.pair_one(stored.into_iter().next(), key).into_iter().collect(),
                left_out: Vec::new(),
            }
        } else {
            items.pair(stored, key, field.order_column())
        };
        let deletes = if field.is_deletable() { left_out } else { Vec::new() };
        let mut wrote = !deletes.is_empty();
        // An item may take a value of a deleted one that the database keeps unique.
        for child in deletes {
            delete_child(writer, fact, &*policy, field, child).await?;
        }
        for write in writes {
            wrote |= write_item(writer, fact, Some(parent), write, field, &mut *policy, checked)
                .await?
                .1;
        }
        Ok(wrote)
    })
}

// Writes one item as a related record of `parent`, which it returns with whether the item, or one of the repeaters in
// it, wrote any.
pub(super) async fn write_item(
    writer: &dyn Writer,
    fact: &ChildFact,
    parent: Option<&ErasedRecord<'_>>,
    write: ChildWrite<ErasedRecord<'static>>,
    field: &HasMany,
    policy: &mut (dyn ChildAccess + '_),
    checked: Option<&[ItemKeys]>,
) -> laravel::Result<(ErasedRecord<'static>, bool)> {
    let user = writer.user().as_any();
    match write {
        ChildWrite::Update(mut item, mut child) => {
            policy.authorize(&child, RecordAbility::Update).await?;
            let nested = take_nested(fact, field, &mut item, checked);
            fact.records.update(&mut child, &mut item).await?;
            field.run_hook(ChildMoment::AfterSave, child.as_any(), user).await?;
            write_nested(writer, fact, &child, nested, false).await?;
            Ok((child, true))
        }
        ChildWrite::Create(mut item) => {
            policy.authorize_create().await?;
            let nested = take_nested(fact, field, &mut item, checked);
            let child = fact.records.create(parent, &mut item).await?;
            field.run_hook(ChildMoment::AfterCreate, child.as_any(), user).await?;
            write_nested(writer, fact, &child, nested, true).await?;
            Ok((child, true))
        }
        ChildWrite::Keep(mut item, child) => {
            let nested = take_nested(fact, field, &mut item, checked);
            let wrote = write_nested(writer, fact, &child, nested, false).await?;
            Ok((child, wrote))
        }
    }
}

// The items of the repeaters in `item`, which their writes take before the item's own values.
fn take_nested<'a>(
    fact: &ChildFact,
    field: &'a HasMany,
    item: &mut Child,
    checked: Option<&'a [ItemKeys]>,
) -> Nested<'a> {
    fact.nested
        .iter()
        .map(|nested| {
            let nested_field = field.has_many(nested.name)?;
            let checked = checked.map(|checked| item.checked(checked, nested.name));
            let items = item.children(nested.name, nested_field)?;
            Some((nested_field, items, checked))
        })
        .collect()
}

async fn write_nested(
    writer: &dyn Writer,
    fact: &ChildFact,
    child: &ErasedRecord<'_>,
    nested: Nested<'_>,
    created: bool,
) -> laravel::Result<bool> {
    let mut wrote = false;
    for (nested_fact, taken) in fact.nested.iter().zip(nested) {
        if let Some((field, items, checked)) = taken {
            wrote |= write_items(writer, nested_fact, child, items, field, created, checked).await?;
        }
    }
    Ok(wrote)
}

fn delete_child<'a>(
    writer: &'a dyn Writer,
    fact: &'a ChildFact,
    policy: &'a dyn ChildAccess,
    field: &'a HasMany,
    child: ErasedRecord<'static>,
) -> BoxFuture<'a, ()> {
    Box::pin(async move {
        let user = writer.user().as_any();
        policy.authorize(&child, RecordAbility::Delete).await?;
        field.run_hook(ChildMoment::BeforeDelete, child.as_any(), user).await?;
        for nested in &fact.nested {
            if let Some(nested_field) = field.has_many(nested.name) {
                delete_all(writer, nested, &child, nested_field).await?;
            }
        }
        let deleted = fact.records.copy(&child)?;
        let written = match policy.trash(child).await {
            Ok(Some(child)) => fact.records.delete(child).await,
            written => written.map(drop),
        };
        in_use(written).await?;
        field.run_hook(ChildMoment::AfterDelete, deleted.as_any(), user).await
    })
}

// Deletes the related records of the repeater that `field` describes, which `parent` has outside the trash, as the save
// deletes `parent`: a `403` when the repeater keeps its records.
fn delete_all<'a>(
    writer: &'a dyn Writer,
    fact: &'a ChildFact,
    parent: &'a ErasedRecord<'a>,
    field: &'a HasMany,
) -> BoxFuture<'a, ()> {
    Box::pin(async move {
        let untrashed = writer.untrashed()(field.related_model()).await?;
        let children = fact.records.all(parent, untrashed).await?;
        if !children.is_empty() && !field.is_deletable() {
            return Err(kept_children_error(fact.path));
        }
        let policy = writer.child_policy(fact.path)?;
        for child in children {
            delete_child(writer, fact, &*policy, field, child).await?;
        }
        Ok(())
    })
}
