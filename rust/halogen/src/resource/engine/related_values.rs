//! The values of a form that rows outside the record's own hold, which a save takes from its input and writes beside
//! the record's row: the links of a `#[belongs_to_many]` field, the items of a has-many repeater, and the record of a
//! layout over a `#[has_one]` relation, which follow the record, or over a `#[belongs_to]` relation, which precedes it.

use std::any::Any;

use serde_json::{Map, Value};

use super::writer::Writer;
use super::writes::EditForm;
use crate::events::FieldChange;
use crate::form::ItemKeys;
use crate::form::input::FormInput;
use crate::form::spec::FormSpec;
use crate::resource::{BoxFuture, ErasedRecord};

/// What a save takes from its input for one related value, which only that value reads.
pub(crate) type Taken = Box<dyn Any + Send>;

/// One field's value that rows outside the record's own hold. The field is the form's, so its rules, its visibility
/// and its access decide what reaches the value, as they do a column's.
pub(crate) trait RelatedValue: Send + Sync {
    /// The field's name, which keys the value in the form's state, the input and the record's attributes.
    fn name(&self) -> &'static str;

    /// The value that `record` holds, as it is stored, locked until the save's transaction ends when `lock`: `None`
    /// when `edit`'s form has no field of it.
    fn load<'a>(
        &'a self,
        edit: &'a EditForm<'a>,
        record: &'a ErasedRecord<'a>,
        lock: bool,
    ) -> BoxFuture<'a, Option<Value>>;

    /// Whether a save that changes the value alone moves the record's version column. A value that doesn't is hashed
    /// into the version of the record's page.
    fn moves_version(&self) -> bool {
        false
    }

    /// Checks what `input` writes beside the field's own rules, against `stored`, the record's values on an edit.
    fn check<'a>(
        &'a self,
        form: &'a FormSpec,
        writer: &'a dyn Writer,
        input: &'a FormInput,
        stored: Option<&'a Map<String, Value>>,
    ) -> BoxFuture<'a, ()> {
        let _ = (form, writer, input, stored);
        Box::pin(async { Ok(()) })
    }

    /// Takes what the save writes out of `form`, before the resource's hooks see the input: `None` when the input
    /// leaves the value as it is. `keys` are the keys of the related records that the input's items carry.
    fn take(&self, edit: &EditForm<'_>, form: &mut FormInput, keys: &ItemKeys) -> Option<Taken>;

    /// Writes `taken` as `write` says, inside the save's transaction, and returns the field's change when the value
    /// changed.
    fn write<'a>(&'a self, write: RelatedWrite<'a>, taken: Taken) -> BoxFuture<'a, Option<FieldChange>>;

    /// What the value can't work with, which the boot reports. None by default.
    fn problems(&self) -> Vec<String> {
        Vec::new()
    }

    /// Whether the save writes the value before the record's own row, as `write_before` does.
    fn precedes(&self) -> bool {
        false
    }

    /// Writes `taken` before the record's own row, which an update has, and hands `form` what the record takes from
    /// it, such as the key of a related record that it created for its foreign key.
    fn write_before<'a>(
        &'a self,
        write: PrecedingWrite<'a>,
        form: &'a mut FormInput,
        taken: Taken,
    ) -> BoxFuture<'a, Option<FieldChange>> {
        let _ = (write, form, taken);
        Box::pin(async {
            Err(laravel::Error::msg(
                "a related value that follows the record is written after it",
            ))
        })
    }
}

/// A save's write of a related value beside `record`, which the save `created` or updated.
#[derive(Clone, Copy)]
pub(crate) struct RelatedWrite<'a> {
    pub(crate) edit: &'a EditForm<'a>,
    pub(crate) writer: &'a dyn Writer,
    pub(crate) record: &'a ErasedRecord<'a>,
    pub(crate) created: bool,
    /// The keys of the related records that an update's version check read and locked.
    pub(crate) checked: Option<&'a ItemKeys>,
}

/// A save's write of a related value before `record`, the one that an update has.
#[derive(Clone, Copy)]
pub(crate) struct PrecedingWrite<'a> {
    pub(crate) edit: &'a EditForm<'a>,
    pub(crate) writer: &'a dyn Writer,
    pub(crate) record: Option<&'a ErasedRecord<'a>>,
    /// The keys of the related records that an update's version check read and locked.
    pub(crate) checked: Option<&'a ItemKeys>,
}

/// What a save took for each related value that its input writes.
pub(crate) struct TakenValues<'a>(Vec<(&'a dyn RelatedValue, Taken)>);

impl<'a> TakenValues<'a> {
    pub(crate) fn take(edit: &EditForm<'a>, form: &mut FormInput, keys: &ItemKeys) -> Self {
        Self(
            edit.related_values()
                .filter_map(|value| Some((value, value.take(edit, form, keys)?)))
                .collect(),
        )
    }

    /// Writes each value that precedes the record as `write` says, handing `form` what the record takes from it, and
    /// returns the changes of those that changed. The others wait for [`write`](Self::write).
    pub(crate) async fn write_preceding(
        &mut self,
        write: PrecedingWrite<'_>,
        form: &mut FormInput,
    ) -> laravel::Result<Vec<FieldChange>> {
        let (preceding, following) = std::mem::take(&mut self.0)
            .into_iter()
            .partition::<Vec<_>, _>(|(value, _)| value.precedes());
        self.0 = following;
        let mut changes = Vec::new();
        for (value, taken) in preceding {
            changes.extend(value.write_before(write, form, taken).await?);
        }
        Ok(changes)
    }

    /// Writes each value that follows the record as `write` says, and returns the changes of those that changed.
    pub(crate) async fn write(self, write: RelatedWrite<'_>) -> laravel::Result<Vec<FieldChange>> {
        let mut changes = Vec::new();
        for (value, taken) in self.0 {
            changes.extend(value.write(write, taken).await?);
        }
        Ok(changes)
    }
}
