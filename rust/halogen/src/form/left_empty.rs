use serde_json::{Map, Value};

use super::fields::repeater::item_fields;
use super::translatable::is_blank;
use super::{Field, FormSpec, ItemKeys};

// A page shows a field whose value its record doesn't serialize, such as one of a `#[serde(skip)]` column, as empty. Like a
// password's, it keeps its value unless the user fills it.
impl FormSpec {
    /// The form's own fields that `sent` leaves as empty as the page showed them, without a value in `stored`, the
    /// record's JSON, and the translatable ones that it leaves empty in some of their locales.
    pub(crate) fn left_empty(&self, sent: &Map<String, Value>, stored: &Map<String, Value>) -> Vec<&'static str> {
        self.fields()
            .filter(|field| {
                field.related_value().is_none()
                    && (is_left_empty(field, sent, stored) || is_left_empty_in_part(field, sent, stored))
            })
            .map(Field::name)
            .collect()
    }

    /// The paths of those of the related records that `stored` holds, whose keys are `keys`.
    pub(crate) fn left_empty_in_items(
        &self,
        sent: &Map<String, Value>,
        stored: &Map<String, Value>,
        keys: &ItemKeys,
    ) -> Vec<String> {
        item_fields(self.fields(), sent)
            .into_iter()
            .filter(|at| {
                keys.stored(self, &at.item, stored)
                    .is_some_and(|held| is_left_empty(at.field, at.values, held))
            })
            .map(|at| at.path)
            .collect()
    }
}

fn is_left_empty(field: &Field, sent: &Map<String, Value>, stored: &Map<String, Value>) -> bool {
    !field.is_password()
        && !field.is_extra_input()
        && !stored.contains_key(field.name())
        && sent
            .get(field.name())
            .is_some_and(|value| field.is_empty_on_page(value))
}

fn is_left_empty_in_part(field: &Field, sent: &Map<String, Value>, stored: &Map<String, Value>) -> bool {
    field.is_translatable()
        && !stored.contains_key(field.name())
        && matches!(sent.get(field.name()), Some(Value::Object(locales)) if locales.values().any(is_blank))
}

/// Takes the value at `path`, such as `speakers.1.door_code`, out of `values`.
pub(crate) fn remove_at(values: &mut Map<String, Value>, path: &str) {
    let Some((first, rest)) = path.split_once('.') else {
        values.remove(path);
        return;
    };
    match values.get_mut(first) {
        Some(Value::Object(values)) => remove_at(values, rest),
        Some(Value::Array(items)) => {
            if let Some((index, rest)) = rest.split_once('.')
                && let Some(Value::Object(values)) = index.parse().ok().and_then(|index: usize| items.get_mut(index))
            {
                remove_at(values, rest);
            }
        }
        _ => {}
    }
}
