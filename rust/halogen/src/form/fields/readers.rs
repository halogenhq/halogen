use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

use crate::form::{Form, FormInput, Operation};
use crate::model_column::fixtures::Post;
use crate::ready::ready;
use crate::resource::{Write, WriteKind};

/// Who reads a form in the tests of the choice fields: an editor may choose every option.
pub(crate) struct Reader {
    pub(crate) editor: bool,
}

pub(crate) const WRITER: Reader = Reader { editor: false };
pub(crate) const EDITOR: Reader = Reader { editor: true };

/// The first component of `form`, as `reader`'s page shows it.
pub(crate) fn seen(form: &Form<Post>, reader: &Reader) -> Value {
    let access = ready(form.spec.access(reader)).unwrap();
    let schema = serde_json::to_value(form.spec.to_schema_for(&access)).unwrap();
    schema["components"][0].clone()
}

/// Saves `value` in the form's first field, over `record` on an edit, and returns the errors.
pub(crate) fn save(
    form: &Form<Post>,
    reader: &Reader,
    record: Option<&Map<String, Value>>,
    value: Value,
) -> Result<(), Vec<String>> {
    let name = form.fields().next().unwrap().name();
    let saved = ready(FormInput::validate(
        &form.spec,
        if record.is_some() {
            Operation::Edit
        } else {
            Operation::Create
        },
        reader,
        Write::unversioned(WriteKind::Form, Map::from_iter([(name.to_owned(), value)])),
        record,
        Rules::new(),
        &[],
        |_| -> Rule { unreachable!("no field is unique") },
    ));
    saved.map(|_| ()).map_err(|error| {
        let invalid = error.downcast_ref::<InvalidInput>().expect("an error bag");
        invalid.errors().values().flatten().cloned().collect()
    })
}
