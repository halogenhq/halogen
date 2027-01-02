//! A relation manager's join row, which its Edit action edits beside the related record.

use std::fmt;

use serde_json::{Map, Value};

use super::related_values::{RelatedValue, RelatedWrite, Taken};
use super::writes::EditForm;
use crate::events::FieldChange;
use crate::form::ItemKeys;
use crate::form::RecordValues;
use crate::form::input::FormInput;
use crate::resource::{BoxFuture, ErasedRecord};

/// The name under which a relation manager's form holds the values of its join row, which no field of the form may
/// take.
pub const JOIN_ROW: &str = "join_row";

/// Reads the join row of a record under `owner`, as the values of the join-row form's fields.
pub type LoadJoinRow<O> = for<'a> fn(&'a O, &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<Value>>;

/// Writes the join row of a record under `owner` with the values that the form validated.
pub type SaveJoinRow<O> = for<'a> fn(&'a O, &'a ErasedRecord<'a>, Map<String, Value>) -> BoxFuture<'a, ()>;

trait JoinRowAccess: Send + Sync {
    fn load<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<Value>>;

    fn save<'a>(&'a self, record: &'a ErasedRecord<'a>, values: Map<String, Value>) -> BoxFuture<'a, ()>;
}

struct OwnedBy<O> {
    owner: O,
    load: LoadJoinRow<O>,
    save: SaveJoinRow<O>,
}

impl<O: Send + Sync> JoinRowAccess for OwnedBy<O> {
    fn load<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Option<Value>> {
        (self.load)(&self.owner, record)
    }

    fn save<'a>(&'a self, record: &'a ErasedRecord<'a>, values: Map<String, Value>) -> BoxFuture<'a, ()> {
        (self.save)(&self.owner, record, values)
    }
}

/// The join row that links a relation manager's record to its owner, which `#[halogen::relation_manager]` reads and
/// writes over the owner record: the values of the fields of its `join_row_form`.
pub struct JoinRowValue(Box<dyn JoinRowAccess>);

impl JoinRowValue {
    /// The join rows of the records of `owner`, which `load` reads and `save` writes.
    pub fn new<O: Send + Sync + 'static>(owner: O, load: LoadJoinRow<O>, save: SaveJoinRow<O>) -> Self {
        Self(Box::new(OwnedBy { owner, load, save }))
    }

    async fn read(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        Ok(self.0.load(record).await?.unwrap_or(Value::Null))
    }
}

impl fmt::Debug for JoinRowValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("JoinRowValue").finish_non_exhaustive()
    }
}

// The form holds the join row's fields in a layout under `JOIN_ROW`, so their rules and their access decide what
// reaches it, as they do the related record's own fields.
impl RelatedValue for JoinRowValue {
    fn name(&self) -> &'static str {
        JOIN_ROW
    }

    fn load<'a>(
        &'a self,
        edit: &'a EditForm<'a>,
        record: &'a ErasedRecord<'a>,
        _: bool,
    ) -> BoxFuture<'a, Option<Value>> {
        Box::pin(async move {
            if edit.form.has_many(JOIN_ROW).is_none() {
                return Ok(None);
            }
            self.read(record).await.map(Some)
        })
    }

    fn pairs_items(&self) -> bool {
        true
    }

    fn take(&self, edit: &EditForm<'_>, form: &mut FormInput, _: &ItemKeys) -> Option<Taken> {
        edit.form.has_many(JOIN_ROW)?;
        form.take::<RecordValues>(JOIN_ROW)
            .map(|values| Box::new(values) as Taken)
    }

    fn write<'a>(&'a self, write: RelatedWrite<'a>, taken: Taken) -> BoxFuture<'a, Option<FieldChange>> {
        Box::pin(async move {
            let values = *taken
                .downcast::<Map<String, Value>>()
                .map_err(|_| laravel::Error::msg("a join row takes its fields' values"))?;
            let old = self.read(write.record).await?;
            self.0.save(write.record, values).await?;
            let new = self.read(write.record).await?;
            Ok((old != new).then(|| FieldChange {
                field: JOIN_ROW.to_owned(),
                label: None,
                old,
                new,
                ..FieldChange::default()
            }))
        })
    }
}
