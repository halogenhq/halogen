use std::fmt;

use laravel::db::Builder;
use laravel::model::{IntoKeys, JoinItem, ManyToMany, Model};
use serde_json::Value;

use super::finders::finds_every_key;
use super::writes::EditForm;
use crate::events::FieldChange;
use crate::form::fields::relation::RelatedKeys;
use crate::form::input::FormInput;
use crate::resource::writes::linked_change;
use crate::resource::{BoxFuture, ErasedRecord, parse_key};

/// A `#[belongs_to_many]` field of a resource's form, which links the record to the related records
/// that it chooses.
pub struct LinkFact {
    name: &'static str,
    link: Box<dyn Link>,
}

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

    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    // The keys of the records that the field links to `record`, as text, in their order.
    pub(crate) async fn linked(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        let keys = self.link.linked(record).await?;
        Ok(Value::Array(keys.into_iter().map(Value::String).collect()))
    }

    pub(crate) async fn finds_every_key(&self, keys: &[String]) -> laravel::Result<bool> {
        self.link.finds_every_key(keys).await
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
    fn linked<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Vec<String>>;

    fn sync<'a>(
        &'a self,
        name: &'a str,
        record: &'a ErasedRecord<'a>,
        keys: Vec<String>,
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
    fn linked<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Vec<String>> {
        Box::pin(async move {
            let key = N::META.key;
            let keys = (self.relation)(record.downcast_ref()?)
                .query()
                .order_by(key)
                .pluck(key)
                .await?;
            Ok(keys.iter().map(ToString::to_string).collect())
        })
    }

    fn sync<'a>(
        &'a self,
        name: &'a str,
        record: &'a ErasedRecord<'a>,
        keys: Vec<String>,
        created: bool,
    ) -> BoxFuture<'a, Option<FieldChange>> {
        Box::pin(async move {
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

// The keys that the input links through each `#[belongs_to_many]` field, in the form's order: `None` for a field that
// it doesn't write.
pub(crate) fn take_links(edit: &EditForm<'_>, form: &mut FormInput) -> Vec<Option<Vec<String>>> {
    edit.writes
        .links
        .iter()
        .map(|link| form.take::<RelatedKeys>(link.name))
        .collect()
}

// Links `record`, which the save `created` or updated, to exactly the records of `links` through each relation's
// `sync`, inside the save's transaction. Returns the changes of the fields whose keys changed: their keys before, `null`
// on a create, and after.
pub(crate) async fn sync_links(
    edit: &EditForm<'_>,
    record: &ErasedRecord<'_>,
    links: Vec<Option<Vec<String>>>,
    created: bool,
) -> laravel::Result<Vec<FieldChange>> {
    let mut changes = Vec::new();
    for (link, keys) in edit.writes.links.iter().zip(links) {
        if let Some(keys) = keys {
            changes.extend(link.link.sync(link.name, record, keys, created).await?);
        }
    }
    Ok(changes)
}

// Adds the keys that `record` links through each of the form's `#[belongs_to_many]` fields to `json`, its JSON.
pub(crate) async fn add_links(edit: &EditForm<'_>, record: &ErasedRecord<'_>, json: &mut Value) -> laravel::Result<()> {
    if let Value::Object(json) = json {
        for link in &edit.writes.links {
            let keys = link.linked(record).await?;
            if edit.form.fields().any(|field| field.name() == link.name) {
                json.insert(link.name.to_owned(), keys);
            }
        }
    }
    Ok(())
}
