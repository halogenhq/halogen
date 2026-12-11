use std::any::{Any, TypeId};

use serde_json::Value;

use crate::model_column::{HasRelation, ModelColumn};

/// A relation that an infolist's relationship entries show, with what the View page reads of the
/// relation once it has loaded it. `#[halogen::resource]` builds one for each relation that its
/// `infolist()` writes as a path, as in `TextEntry::relationship(Post::user, User::name)`, and
/// builds the infolist with [`Infolist::with_relations`](super::Infolist::with_relations).
pub struct EntryRelation<M> {
    relation: TypeId,
    kind: Kind<M>,
}

impl<M> std::fmt::Debug for EntryRelation<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("EntryRelation").finish_non_exhaustive()
    }
}

/// What gives a record's related record, or its list of them, as JSON.
pub(crate) type RelatedJson<M> = fn(&M) -> Value;

/// What gives a record's related records.
pub(crate) type RelatedRecords<M, N> = for<'a> fn(&'a M) -> &'a [N];

enum Kind<M> {
    /// A column of the related records, which the entry's value is named `key` after.
    Column {
        column: &'static str,
        key: &'static str,
        related: RelatedJson<M>,
    },
    /// The related records, which a repeatable entry named `key` repeats its children for: a
    /// [`RelatedRecords`].
    Records {
        key: &'static str,
        records: Box<dyn Any + Send + Sync>,
    },
}

impl<M: 'static> EntryRelation<M> {
    /// The value of `column` of the records that `relation` relates, named `key`, as in `user__name`.
    /// `related` gives a record's related record, or its list of them, as JSON: `null` until the
    /// relation loads.
    pub fn column<R, Q, C>(_relation: R, column: C, key: &'static str, related: RelatedJson<M>) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
    {
        Self {
            relation: TypeId::of::<R>(),
            kind: Kind::Column {
                column: column.name(),
                key,
                related,
            },
        }
    }

    /// The records that `relation` relates, named `key`, as in `comments`. `records` gives a
    /// record's related records once the relation has loaded.
    pub fn records<R, Q, N: 'static>(_relation: R, key: &'static str, records: RelatedRecords<M, N>) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R, Related = N>,
    {
        Self {
            relation: TypeId::of::<R>(),
            kind: Kind::Records {
                key,
                records: Box::new(records),
            },
        }
    }
}

/// The name and the JSON of the related records of the relation `relation`'s `column` in
/// `relations`.
pub(crate) fn related_column<M>(
    relations: &[EntryRelation<M>],
    relation: TypeId,
    column: &str,
) -> Option<(&'static str, RelatedJson<M>)> {
    relations.iter().find_map(|known| match known.kind {
        Kind::Column {
            column: name,
            key,
            related,
        } if known.relation == relation && name == column => Some((key, related)),
        _ => None,
    })
}

/// The name and the records of the relation `relation` in `relations`.
pub(crate) fn related_records<M: 'static, N: 'static>(
    relations: &[EntryRelation<M>],
    relation: TypeId,
) -> Option<(&'static str, RelatedRecords<M, N>)> {
    relations.iter().find_map(|known| match &known.kind {
        Kind::Records { key, records } if known.relation == relation => {
            let records = records.downcast_ref::<RelatedRecords<M, N>>()?;
            Some((*key, *records))
        }
        _ => None,
    })
}

/// The value of `column` in `related`, a related record's JSON, or in each of a list of them.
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
