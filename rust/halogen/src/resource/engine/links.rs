use std::fmt;

use laravel::db::Builder;
use laravel::model::{IntoKeys, JoinItem, ManyToMany, Model};
use serde_json::{Map, Value};

use super::finders::finds_every_key;
use super::related_values::{RelatedValue, Taken};
use super::writer::Writer;
use crate::events::FieldChange;
use crate::form::fields::relation::{RelatedKeys, invalid_choice};
use crate::form::input::FormInput;
use crate::form::spec::FormSpec;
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
}

// The keys of the records that the field links, as text in their order. The records that a save links must exist, so
// that a bad key is the field's error rather than a foreign key's violation.
impl RelatedValue for LinkFact {
    fn name(&self) -> &'static str {
        self.name
    }

    fn load<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Value> {
        Box::pin(async move {
            let keys = self.link.linked(record).await?;
            Ok(Value::Array(keys.into_iter().map(Value::String).collect()))
        })
    }

    fn check<'a>(
        &'a self,
        form: &'a FormSpec,
        writer: &'a dyn Writer,
        input: &'a FormInput,
        stored: Option<&'a Map<String, Value>>,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            if writer.has_related(self.name) {
                return Ok(());
            }
            let keys = input.attached(self.name, stored).unwrap_or_default();
            if self.link.finds_every_key(&keys).await? {
                Ok(())
            } else {
                Err(invalid_choice(form, self.name))
            }
        })
    }

    fn take(&self, form: &mut FormInput) -> Option<Taken> {
        form.take::<RelatedKeys>(self.name).map(|keys| Box::new(keys) as Taken)
    }

    fn write<'a>(
        &'a self,
        record: &'a ErasedRecord<'a>,
        taken: Taken,
        created: bool,
    ) -> BoxFuture<'a, Option<FieldChange>> {
        Box::pin(async move {
            let keys = *taken
                .downcast::<Vec<String>>()
                .map_err(|_| laravel::Error::msg("a link takes the keys of its records"))?;
            self.link.sync(self.name, record, keys, created).await
        })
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
