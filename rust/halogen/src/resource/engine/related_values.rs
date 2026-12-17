//! The values of a form that rows outside the record's own hold, which a save takes from its input and writes beside
//! the record's row: the links of a `#[belongs_to_many]` field.

use std::any::Any;

use serde_json::{Map, Value};

use super::writer::Writer;
use super::writes::EditForm;
use crate::events::FieldChange;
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

    /// The value that `record` holds, as the edit page shows it.
    fn load<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Value>;

    /// Checks what `input` writes beside the field's own rules, against `stored`, the record's values on an edit.
    fn check<'a>(
        &'a self,
        form: &'a FormSpec,
        writer: &'a dyn Writer,
        input: &'a FormInput,
        stored: Option<&'a Map<String, Value>>,
    ) -> BoxFuture<'a, ()>;

    /// Takes what the save writes out of `form`, before the resource's hooks see the input: `None` when the input
    /// leaves the value as it is.
    fn take(&self, form: &mut FormInput) -> Option<Taken>;

    /// Writes `taken` beside `record`, which the save `created` or updated, inside the save's transaction, and returns
    /// the field's change when the value changed.
    fn write<'a>(
        &'a self,
        record: &'a ErasedRecord<'a>,
        taken: Taken,
        created: bool,
    ) -> BoxFuture<'a, Option<FieldChange>>;
}

/// What a save took for each related value that its input writes.
pub(crate) struct TakenValues(Vec<(&'static dyn RelatedValue, Taken)>);

impl TakenValues {
    pub(crate) fn take(edit: &EditForm<'_>, form: &mut FormInput) -> Self {
        Self(
            edit.related_values()
                .filter_map(|value| Some((value, value.take(form)?)))
                .collect(),
        )
    }

    /// Writes each value beside `record`, and returns the changes of those that changed.
    pub(crate) async fn write(self, record: &ErasedRecord<'_>, created: bool) -> laravel::Result<Vec<FieldChange>> {
        let mut changes = Vec::new();
        for (value, taken) in self.0 {
            changes.extend(value.write(record, taken, created).await?);
        }
        Ok(changes)
    }
}
