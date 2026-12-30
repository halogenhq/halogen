use std::any::TypeId;
use std::marker::PhantomData;
use std::sync::Arc;

use serde_json::Value;

use crate::model_column::{HasRelation, ModelColumn, RelationValue};
use crate::resource::{ErasedRecord, RecordFn};

/// A relation that an infolist's relationship entries show, with what the View page reads of the
/// relation once it has loaded it, or the aggregate of its records that the page's query computes
/// with the record. `#[halogen::resource]` builds one for each relation that its `infolist()` writes
/// as a path, as in `TextEntry::relationship(Post::user, User::name)` or
/// `TextEntry::count(Venue::meetups)`, and builds the infolist with
/// [`Infolist::with_relations`](super::Infolist::with_relations).
pub struct EntryRelation<M> {
    spec: EntryRelationSpec,
    model: PhantomData<fn() -> M>,
}

/// What the infolist reads of an [`EntryRelation`].
pub struct EntryRelationSpec {
    relation: TypeId,
    kind: Kind,
}

impl std::fmt::Debug for EntryRelationSpec {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("EntryRelationSpec").finish_non_exhaustive()
    }
}

impl<M> std::fmt::Debug for EntryRelation<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("EntryRelation").finish_non_exhaustive()
    }
}

impl<M> From<EntryRelation<M>> for EntryRelationSpec {
    fn from(relation: EntryRelation<M>) -> Self {
        relation.spec
    }
}

/// The items that a [`RepeatableEntry`](super::RepeatableEntry) repeats its entries for.
pub(super) trait Items: Send + Sync {
    fn len(&self) -> usize;

    fn item<'a>(&'a self, entry: &'a str, index: usize) -> ErasedRecord<'a>;
}

impl<N: Send + Sync + 'static> Items for &[N] {
    fn len(&self) -> usize {
        <[N]>::len(self)
    }

    fn item<'a>(&'a self, entry: &'a str, index: usize) -> ErasedRecord<'a> {
        ErasedRecord::new(entry, &self[index])
    }
}

impl<N: Send + Sync + 'static> Items for Vec<N> {
    fn len(&self) -> usize {
        self.len()
    }

    fn item<'a>(&'a self, entry: &'a str, index: usize) -> ErasedRecord<'a> {
        ErasedRecord::new(entry, &self[index])
    }
}

pub(super) type RelatedItems = Arc<dyn for<'a> Fn(&'a ErasedRecord<'_>) -> Box<dyn Items + 'a> + Send + Sync>;

enum Kind {
    Column {
        model: TypeId,
        column: &'static str,
        key: &'static str,
        related: RecordFn<Value>,
        relates_one: bool,
    },
    Records {
        key: &'static str,
        records: RelatedItems,
    },
    Aggregate {
        value: RelationValue,
        key: &'static str,
    },
}

impl<M: 'static> EntryRelation<M> {
    fn of<R: 'static>(kind: Kind) -> Self {
        Self {
            spec: EntryRelationSpec {
                relation: TypeId::of::<R>(),
                kind,
            },
            model: PhantomData,
        }
    }

    /// The value of `column` of the records that `relation` relates, named `key`, as in `user__name`.
    /// `related` gives a record's related record, or its list of them, as JSON: `null` until the
    /// relation loads.
    pub fn column<R, Q, C>(_relation: R, column: C, key: &'static str, related: fn(&M) -> Value) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
    {
        Self::of::<R>(Kind::Column {
            model: TypeId::of::<<M as HasRelation<R>>::Related>(),
            column: column.name(),
            key,
            related: RecordFn::new(related),
            relates_one: true,
        })
    }

    /// Whether the relation of a [`column`](Self::column) relates one record, as it does by default.
    #[must_use]
    pub fn relates_one(mut self, one: bool) -> Self {
        if let Kind::Column { relates_one, .. } = &mut self.spec.kind {
            *relates_one = one;
        }
        self
    }

    /// The records that `relation` relates, named `key`, as in `comments`. `records` gives a
    /// record's related records once the relation has loaded.
    pub fn records<R, Q, N>(_relation: R, key: &'static str, records: for<'a> fn(&'a M) -> &'a [N]) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R, Related = N>,
        N: Send + Sync + 'static,
    {
        Self::of::<R>(Kind::Records {
            key,
            records: Arc::new(move |record| Box::new(records(record.typed()))),
        })
    }

    /// The aggregate `value` of the records that `relation` relates, such as their count, which the
    /// View page's query computes with the record and the record holds under `key`, as in
    /// `meetups_count`.
    pub fn aggregate<R, Q>(_relation: R, value: RelationValue, key: &'static str) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self::of::<R>(Kind::Aggregate { value, key })
    }
}

/// A column of a relation's records, as [`EntryRelation::column`] gives it.
pub(super) struct RelatedColumn {
    pub(super) model: TypeId,
    pub(super) key: &'static str,
    pub(super) related: RecordFn<Value>,
    pub(super) relates_one: bool,
}

pub(super) fn related_column(relations: &[EntryRelationSpec], relation: TypeId, column: &str) -> Option<RelatedColumn> {
    relations.iter().find_map(|known| match &known.kind {
        Kind::Column {
            model,
            column: name,
            key,
            related,
            relates_one,
        } if known.relation == relation && *name == column => Some(RelatedColumn {
            model: *model,
            key,
            related: related.clone(),
            relates_one: *relates_one,
        }),
        _ => None,
    })
}

pub(super) fn related_items(relations: &[EntryRelationSpec], relation: TypeId) -> Option<(&'static str, RelatedItems)> {
    relations.iter().find_map(|known| match &known.kind {
        Kind::Records { key, records } if known.relation == relation => Some((*key, records.clone())),
        _ => None,
    })
}

pub(super) fn aggregate_key(
    relations: &[EntryRelationSpec],
    relation: TypeId,
    value: RelationValue,
) -> Option<&'static str> {
    relations.iter().find_map(|known| match known.kind {
        Kind::Aggregate {
            value: known_value,
            key,
        } if known.relation == relation && known_value == value => Some(key),
        _ => None,
    })
}

pub(crate) fn column_of(related: Value, column: &str) -> Value {
    match related {
        Value::Array(records) => records
            .into_iter()
            .map(|record| column_of(record, column))
            .filter(|value| !value.is_null())
            .collect(),
        Value::Object(mut record) => record.remove(column).unwrap_or(Value::Null),
        _ => Value::Null,
    }
}
