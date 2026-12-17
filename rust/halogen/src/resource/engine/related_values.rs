//! The values of a form that rows outside the record's own hold, which a save takes from its input and writes beside
//! the record's row: the links of a `#[belongs_to_many]` field, and the items of a has-many repeater or a layout's
//! record of a `#[has_one]` relation, which follow the record.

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

/// What a save took for each related value that its input writes.
pub(crate) struct TakenValues(Vec<(&'static dyn RelatedValue, Taken)>);

impl TakenValues {
    pub(crate) fn take(edit: &EditForm<'_>, form: &mut FormInput, keys: &ItemKeys) -> Self {
        Self(
            edit.related_values()
                .filter_map(|value| Some((value, value.take(edit, form, keys)?)))
                .collect(),
        )
    }

    /// Writes each value as `write` says, and returns the changes of those that changed.
    pub(crate) async fn write(self, write: RelatedWrite<'_>) -> laravel::Result<Vec<FieldChange>> {
        let mut changes = Vec::new();
        for (value, taken) in self.0 {
            changes.extend(value.write(write, taken).await?);
        }
        Ok(changes)
    }
}
