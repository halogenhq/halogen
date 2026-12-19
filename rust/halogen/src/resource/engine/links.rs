use std::fmt;

use laravel::db::Builder;
use laravel::model::{IntoKeys, JoinItem, JoinRow, JoinValues, ManyToMany, Model};
use serde::Serialize;
use serde_json::{Map, Value};

use super::finders::finds_every_key;
use super::related_values::{RelatedFiles, RelatedValue, RelatedWrite, Taken};
use super::writer::Writer;
use super::writes::EditForm;
use crate::events::FieldChange;
use crate::form::ItemKeys;
use crate::form::fields::relation::{RelatedKeys, invalid_choice};
use crate::form::input::{FormInput, to_wire};
use crate::form::item_values;
use crate::form::spec::FormSpec;
use crate::resource::writes::linked_change;
use crate::resource::{BoxFuture, ErasedRecord, parse_key};
use crate::table::option_text;

/// A `#[belongs_to_many]` field of a resource's form, which links the record to the related records
/// that it chooses: a select of their keys, or a repeater of their join rows.
pub struct LinkFact {
    name: &'static str,
    link: Box<dyn Link>,
}

/// The values of a join row that one item of a repeater over join rows writes, from the item's fields, which its
/// form validated.
pub type JoinRowValues<J> = fn(&mut Map<String, Value>) -> laravel::Result<JoinValues<J>>;

impl LinkFact {
    /// The field `name`, which links through `relation`, whose related records `query` reads.
    pub fn new<M, N, J>(name: &'static str, relation: fn(&M) -> ManyToMany<M, N, J>, query: fn() -> Builder<N>) -> Self
    where
        M: Model,
        N: Model,
        J: JoinItem<N>,
        Vec<N::Key>: IntoKeys<N, J::Values>,
    {
        Self {
            name,
            link: Box::new(LinkOf { relation, query }),
        }
    }

    /// The repeater `name` over the join rows of `relation`, whose related records `query` reads: each item holds a
    /// related record's key under the related model's key column, and the join row's `columns`, which `values`
    /// writes.
    pub fn rows<M, N, J>(
        name: &'static str,
        relation: fn(&M) -> ManyToMany<M, N, J>,
        query: fn() -> Builder<N>,
        columns: Vec<&'static str>,
        values: JoinRowValues<J>,
    ) -> Self
    where
        M: Model,
        N: Model,
        N::Key: Serialize,
        J: JoinRow + JoinItem<N, Values = JoinValues<J>> + Serialize,
        Vec<(N::Key, JoinValues<J>)>: IntoKeys<N, JoinValues<J>>,
    {
        Self {
            name,
            link: Box::new(RowsOf {
                relation,
                query,
                columns,
                values,
            }),
        }
    }
}

// The keys of the records that the field links, as text in their order. The records that a save links must exist, so
// that a bad key is the field's error rather than a foreign key's violation.
impl RelatedValue for LinkFact {
    fn name(&self) -> &'static str {
        self.name
    }

    fn load<'a>(
        &'a self,
        edit: &'a EditForm<'a>,
        record: &'a ErasedRecord<'a>,
        _: bool,
    ) -> BoxFuture<'a, Option<Value>> {
        Box::pin(async move {
            if !edit.form.fields().any(|field| field.name() == self.name) {
                return Ok(None);
            }
            self.link.load(record).await.map(Some)
        })
    }

    fn moves_version(&self) -> bool {
        true
    }

    fn check<'a>(
        &'a self,
        form: &'a FormSpec,
        writer: &'a dyn Writer,
        input: &'a FormInput,
        _: Option<&'a ErasedRecord<'a>>,
        stored: Option<&'a Map<String, Value>>,
        _: &'a RelatedFiles,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            if writer.has_related(self.name) {
                return Ok(());
            }
            let keys = self.link.chosen(input, self.name, stored);
            if self.link.finds_every_key(&keys).await? {
                Ok(())
            } else {
                Err(invalid_choice(form, self.name, &crate::form::Wording::current().await))
            }
        })
    }

    fn take(&self, _: &EditForm<'_>, form: &mut FormInput, _: &ItemKeys) -> Option<Taken> {
        self.link.take(form, self.name)
    }

    fn write<'a>(&'a self, write: RelatedWrite<'a>, taken: Taken) -> BoxFuture<'a, Option<FieldChange>> {
        self.link.sync(self.name, write.record, taken, write.created)
    }
}

impl fmt::Debug for LinkFact {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LinkFact")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

trait Link: Send + Sync {
    // The field's value for `record`, as the edit page holds it.
    fn load<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Value>;

    // The keys that `input` chooses, which must exist: those that it adds to `stored`, the record's.
    fn chosen(&self, input: &FormInput, name: &str, stored: Option<&Map<String, Value>>) -> Vec<String>;

    fn take(&self, form: &mut FormInput, name: &str) -> Option<Taken>;

    fn sync<'a>(
        &'a self,
        name: &'a str,
        record: &'a ErasedRecord<'a>,
        taken: Taken,
        created: bool,
    ) -> BoxFuture<'a, Option<FieldChange>>;

    fn finds_every_key<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, bool>;
}

struct LinkOf<M: Model, N: Model, J> {
    relation: fn(&M) -> ManyToMany<M, N, J>,
    query: fn() -> Builder<N>,
}

impl<M, N, J> Link for LinkOf<M, N, J>
where
    M: Model,
    N: Model,
    J: JoinItem<N>,
    Vec<N::Key>: IntoKeys<N, J::Values>,
{
    fn load<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let key = N::META.key;
            let keys = (self.relation)(record.downcast_ref()?)
                .query()
                .order_by(key)
                .pluck(key)
                .await?;
            Ok(Value::Array(
                keys.iter().map(|key| Value::String(key.to_string())).collect(),
            ))
        })
    }

    fn chosen(&self, input: &FormInput, name: &str, stored: Option<&Map<String, Value>>) -> Vec<String> {
        input.attached(name, stored).unwrap_or_default()
    }

    fn take(&self, form: &mut FormInput, name: &str) -> Option<Taken> {
        form.take::<RelatedKeys>(name).map(|keys| Box::new(keys) as Taken)
    }

    fn sync<'a>(
        &'a self,
        name: &'a str,
        record: &'a ErasedRecord<'a>,
        taken: Taken,
        created: bool,
    ) -> BoxFuture<'a, Option<FieldChange>> {
        Box::pin(async move {
            let keys = *taken
                .downcast::<Vec<String>>()
                .map_err(|_| laravel::Error::msg("a link takes the keys of its records"))?;
            let record = record.downcast_ref()?;
            let before = if created {
                None
            } else {
                let keys = (self.relation)(record).query().pluck(N::META.key).await?;
                Some(keys.iter().map(ToString::to_string).collect())
            };
            let keys = keys
                .iter()
                .map(|key| parse_key::<N::Key>(key))
                .collect::<laravel::Result<Vec<_>>>()?;
            let synced = (self.relation)(record).sync(keys).await?;
            Ok(linked_change(name, before, &synced))
        })
    }

    fn finds_every_key<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, bool> {
        Box::pin(finds_every_key((self.query)(), keys))
    }
}

struct RowsOf<M: Model, N: Model, J> {
    relation: fn(&M) -> ManyToMany<M, N, J>,
    query: fn() -> Builder<N>,
    columns: Vec<&'static str>,
    values: JoinRowValues<J>,
}

impl<M, N, J> RowsOf<M, N, J>
where
    M: Model,
    N: Model,
    N::Key: Serialize,
    J: JoinRow + JoinItem<N, Values = JoinValues<J>> + Serialize,
{
    // Each linked record's key under the related model's key column, beside the join row's columns that the items
    // show, in the order of the keys.
    async fn items(&self, record: &M) -> laravel::Result<Vec<Value>> {
        let key = N::META.key;
        let rows = (self.relation)(record)
            .joined()
            .query(|query| query.order_by(key))
            .get()
            .await?;
        let mut items = Vec::with_capacity(rows.len());
        for row in &rows {
            let Value::Object(mut join) = serde_json::to_value(&row.join)? else {
                return Err(laravel::Error::msg("a join row serializes as an object"));
            };
            let mut item: Map<String, Value> = self
                .columns
                .iter()
                .filter_map(|column| Some(((*column).to_owned(), join.remove(*column)?)))
                .collect();
            item.insert(key.name().to_owned(), serde_json::to_value(key.get(&row.model))?);
            items.push(to_wire(Value::Object(item)));
        }
        Ok(items)
    }
}

// The items as the edit page holds them, so the activity log and the version compare what a reader sees.
impl<M, N, J> Link for RowsOf<M, N, J>
where
    M: Model,
    N: Model,
    N::Key: Serialize,
    J: JoinRow + JoinItem<N, Values = JoinValues<J>> + Serialize,
    Vec<(N::Key, JoinValues<J>)>: IntoKeys<N, JoinValues<J>>,
{
    fn load<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Value> {
        Box::pin(async move { Ok(Value::Array(self.items(record.downcast_ref()?).await?)) })
    }

    fn chosen(&self, input: &FormInput, name: &str, _: Option<&Map<String, Value>>) -> Vec<String> {
        let key = N::META.key.name();
        input
            .value(name)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|item| option_text(item.get(key)?))
            .collect()
    }

    fn take(&self, form: &mut FormInput, name: &str) -> Option<Taken> {
        item_values(form, name).map(|items| Box::new(items) as Taken)
    }

    fn sync<'a>(
        &'a self,
        name: &'a str,
        record: &'a ErasedRecord<'a>,
        taken: Taken,
        created: bool,
    ) -> BoxFuture<'a, Option<FieldChange>> {
        Box::pin(async move {
            let items = *taken
                .downcast::<Vec<Map<String, Value>>>()
                .map_err(|_| laravel::Error::msg("a repeater over join rows takes its items"))?;
            let record = record.downcast_ref::<M>()?;
            let old = if created {
                Value::Null
            } else {
                Value::Array(self.items(record).await?)
            };
            let key = N::META.key.name();
            let mut rows = Vec::with_capacity(items.len());
            for mut item in items {
                let linked = item
                    .remove(key)
                    .as_ref()
                    .and_then(option_text)
                    .ok_or_else(|| laravel::Error::msg(format!("an item of `{name}` names no record")))?;
                rows.push((parse_key::<N::Key>(&linked)?, (self.values)(&mut item)?));
            }
            (self.relation)(record).sync(rows).await?;
            let new = Value::Array(self.items(record).await?);
            Ok((old != new).then(|| FieldChange {
                field: name.to_owned(),
                label: None,
                old,
                new,
            }))
        })
    }

    fn finds_every_key<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, bool> {
        Box::pin(finds_every_key((self.query)(), keys))
    }
}
