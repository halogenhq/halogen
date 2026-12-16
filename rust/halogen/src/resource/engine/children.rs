use std::fmt;

use laravel::db::{self, Builder};
use laravel::model::Model;
use serde::Serialize;
use serde_json::{Map, Value};

use super::writer::{ChildAccess, Writer};
use super::writes::EditForm;
use crate::RecordAbility;
use crate::events::FieldChange;
use crate::form::input::{FormInput, to_wire};
use crate::form::{Child, ChildMoment, ChildWrite, ChildWrites, Children, HasMany, ItemKeys, kept_children_error};
use crate::resource::{BoxFuture, ErasedRecord};

/// A has-many repeater of a resource's form, or of the items of another, whose items are the
/// related records of its relation.
pub struct ChildFact {
    path: &'static str,
    name: &'static str,
    records: Box<dyn ChildRecords>,
    nested: Vec<ChildFact>,
}

impl ChildFact {
    pub(super) fn name(&self) -> &'static str {
        self.name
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
                create,
                update,
                delete,
            }),
            nested: Vec::new(),
        }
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
    fn load<'a>(
        &'a self,
        parent: &'a ErasedRecord<'a>,
        field: &'a HasMany,
        lock: bool,
    ) -> BoxFuture<'a, Vec<(ErasedRecord<'static>, Value)>>;

    fn all<'a>(&'a self, parent: &'a ErasedRecord<'a>) -> BoxFuture<'a, Vec<ErasedRecord<'static>>>;

    fn create<'a>(&'a self, parent: &'a ErasedRecord<'a>, item: &'a mut Child) -> BoxFuture<'a, ErasedRecord<'static>>;

    fn update<'a>(&'a self, child: &'a mut ErasedRecord<'static>, item: &'a mut Child) -> BoxFuture<'a, ()>;

    fn delete(&self, child: ErasedRecord<'static>) -> BoxFuture<'static, ()>;

    fn copy(&self, child: &ErasedRecord<'_>) -> laravel::Result<ErasedRecord<'static>>;
}

struct ChildOf<P, N> {
    path: &'static str,
    relation: fn(&P) -> Builder<N>,
    create: for<'a> fn(Builder<N>, &'a mut Child) -> BoxFuture<'a, N>,
    update: for<'a> fn(&'a mut N, &'a mut Child) -> BoxFuture<'a, ()>,
    delete: fn(N) -> BoxFuture<'static, ()>,
}

impl<P: Model, N: Model + Serialize> ChildRecords for ChildOf<P, N> {
    fn load<'a>(
        &'a self,
        parent: &'a ErasedRecord<'a>,
        field: &'a HasMany,
        lock: bool,
    ) -> BoxFuture<'a, Vec<(ErasedRecord<'static>, Value)>> {
        Box::pin(async move {
            let records = related_records((self.relation)(parent.downcast_ref()?), field, lock).await?;
            Ok(records
                .into_iter()
                .map(|(record, json)| (ErasedRecord::owned(self.path, record), json))
                .collect())
        })
    }

    fn all<'a>(&'a self, parent: &'a ErasedRecord<'a>) -> BoxFuture<'a, Vec<ErasedRecord<'static>>> {
        Box::pin(async move {
            let records = (self.relation)(parent.downcast_ref()?).get().await?;
            Ok(records
                .into_iter()
                .map(|record| ErasedRecord::owned(self.path, record))
                .collect())
        })
    }

    fn create<'a>(&'a self, parent: &'a ErasedRecord<'a>, item: &'a mut Child) -> BoxFuture<'a, ErasedRecord<'static>> {
        Box::pin(async move {
            let child = (self.create)((self.relation)(parent.downcast_ref()?), item).await?;
            Ok(ErasedRecord::owned(self.path, child))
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
    if let Some(limit) = field.limit() {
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

// The keys of the related records that the items of `input` carry, which the has-many repeaters' writes pair them
// with, read before the validation drops them.
pub(crate) fn item_keys(edit: &EditForm<'_>, input: &Map<String, Value>) -> ItemKeys {
    if edit.writes.children.is_empty() {
        ItemKeys::default()
    } else {
        ItemKeys::of(edit.form, input)
    }
}

// The items that the input writes through each has-many repeater, in the form's order, with the keys that the save read
// from the input: `None` for a repeater that it doesn't write.
pub(crate) fn take_children(edit: &EditForm<'_>, form: &mut FormInput, keys: &ItemKeys) -> Vec<Option<Children>> {
    edit.writes
        .children
        .iter()
        .map(|fact| {
            edit.form
                .has_many(fact.name)
                .and_then(|field| Children::take(form, fact.name, field, keys))
        })
        .collect()
}

// Writes the items that `take_children` took as the related records of `record`, which the save `created` or updated,
// inside the save's transaction. An update whose version check locked the related records passes the keys it saw, as
// `checked`. Returns the changes of the repeaters whose records changed: their items before, `null` on a create, and
// after.
pub(crate) async fn write_children(
    edit: &EditForm<'_>,
    writer: &dyn Writer,
    record: &ErasedRecord<'_>,
    children: Vec<Option<Children>>,
    created: bool,
    checked: Option<ItemKeys>,
) -> laravel::Result<Vec<FieldChange>> {
    let mut changes = Vec::new();
    for (fact, items) in edit.writes.children.iter().zip(children) {
        let (Some(items), Some(field)) = (items, edit.form.has_many(fact.name)) else {
            continue;
        };
        let old = if created {
            Value::Null
        } else {
            load_children(fact, record, field, false).await?
        };
        let checked = checked.as_ref().map(|checked| checked.list(fact.name));
        if write_items(writer, fact, record, items, field, created, checked).await? {
            changes.push(FieldChange {
                field: fact.name.to_owned(),
                old,
                new: load_children(fact, record, field, false).await?,
            });
        }
    }
    Ok(changes)
}

// Adds the related records of each of the form's has-many repeaters to `json`, the JSON of `record`, as their items, as
// the edit page shows them when `format`, else as they are stored. A version check `lock`s them until the save's
// transaction ends, so that no other save changes or deletes them before it writes its items.
pub(crate) async fn add_children(
    edit: &EditForm<'_>,
    record: &ErasedRecord<'_>,
    json: &mut Value,
    lock: bool,
    format: bool,
) -> laravel::Result<()> {
    let mut children = Map::new();
    for fact in &edit.writes.children {
        if let Some(field) = edit.form.has_many(fact.name) {
            children.insert(fact.name.to_owned(), load_children(fact, record, field, lock).await?);
        }
    }
    let children = if format {
        edit.form.format_states(Value::Object(children))?
    } else {
        Value::Object(children)
    };
    if let (Value::Object(json), Value::Object(children)) = (json, children) {
        json.extend(children);
    }
    Ok(())
}

// The related records of the repeater that `field` describes, which `parent` has, as its items, each with those of the
// repeaters in its items, locked for the update when `lock`.
fn load_children<'a>(
    fact: &'a ChildFact,
    parent: &'a ErasedRecord<'a>,
    field: &'a HasMany,
    lock: bool,
) -> BoxFuture<'a, Value> {
    Box::pin(async move {
        let mut items = Vec::new();
        for (record, json) in fact.records.load(parent, field, lock).await? {
            let mut item = field.project(json);
            for nested in &fact.nested {
                if let (Value::Object(values), Some(nested_field)) = (&mut item, field.has_many(nested.name)) {
                    let loaded = load_children(nested, &record, nested_field, lock).await?;
                    values.insert(nested.name.to_owned(), loaded);
                }
            }
            items.push(item);
        }
        Ok(Value::Array(items))
    })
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
            fact.records.load(parent, field, false).await?
        };
        if let Some(checked) = checked {
            Children::retain_checked(&mut stored, key, checked);
        }
        let ChildWrites { writes, left_out } = items.pair(stored, key, field.order_column());
        let deletes = if field.is_deletable() { left_out } else { Vec::new() };
        let mut wrote = !deletes.is_empty();
        let user = writer.user().as_any();
        for write in writes {
            match write {
                ChildWrite::Update(mut item, mut child) => {
                    policy.authorize(&child, RecordAbility::Update).await?;
                    let nested = take_nested(fact, field, &mut item, checked);
                    fact.records.update(&mut child, &mut item).await?;
                    field.run_hook(ChildMoment::AfterSave, child.as_any(), user).await?;
                    wrote = true;
                    wrote |= write_nested(writer, fact, &child, nested, false).await?;
                }
                ChildWrite::Create(mut item) => {
                    policy.authorize_create().await?;
                    let nested = take_nested(fact, field, &mut item, checked);
                    let child = fact.records.create(parent, &mut item).await?;
                    field.run_hook(ChildMoment::AfterCreate, child.as_any(), user).await?;
                    wrote = true;
                    wrote |= write_nested(writer, fact, &child, nested, true).await?;
                }
                ChildWrite::Keep(mut item, child) => {
                    let nested = take_nested(fact, field, &mut item, checked);
                    wrote |= write_nested(writer, fact, &child, nested, false).await?;
                }
            }
        }
        for child in deletes {
            delete_child(writer, fact, &*policy, field, child).await?;
        }
        Ok(wrote)
    })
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
        fact.records.delete(child).await?;
        field.run_hook(ChildMoment::AfterDelete, deleted.as_any(), user).await
    })
}

// Deletes the related records of the repeater that `field` describes, which `parent` has, as the save deletes `parent`:
// a `403` when the repeater keeps its records.
fn delete_all<'a>(
    writer: &'a dyn Writer,
    fact: &'a ChildFact,
    parent: &'a ErasedRecord<'a>,
    field: &'a HasMany,
) -> BoxFuture<'a, ()> {
    Box::pin(async move {
        let children = fact.records.all(parent).await?;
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
