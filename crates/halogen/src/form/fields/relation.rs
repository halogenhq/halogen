use serde_json::Value;

use super::select::Select;
use crate::form::FormValue;
use crate::model_column::{ModelColumn, Searchable};
use crate::schema::SelectOption;

/// How many records a relationship select's search returns at most.
pub const OPTIONS_LIMIT: u64 = 50;

impl<M, V: FormValue> Select<M, V> {
    /// A select over the records of a related model: `key` is this model's foreign key column, and
    /// `title` the related model's text column that labels each option and that the search looks
    /// in. Write `title` as `User::name`: `#[halogen::resource]` reads the related model from it,
    /// checks that the chosen record exists, and serves the options, which the user may see when the
    /// related model's resource allows them to `view_any`, from that resource's `query` scope.
    pub fn relationship<R, K, T>(key: K, title: T) -> Self
    where
        K: ModelColumn<M, Value = V>,
        T: ModelColumn<R>,
        T::Value: Searchable,
    {
        Self::for_column(key.name(), Some(title.name()))
    }
}

/// The option for a related record: its key, as text, and its `title`. `record` is the record as
/// JSON and `key` the name of its key column.
pub fn option_of(record: &Value, key: &str, title: &str) -> SelectOption {
    let text = |value: &Value| match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        value => value.to_string(),
    };
    let value = text(&record[key]);
    let label = match text(&record[title]) {
        label if label.is_empty() => value.clone(),
        label => label,
    };
    SelectOption { value, label }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn an_option_is_the_records_key_and_title() {
        let option = option_of(&json!({ "id": 7, "name": "Ann" }), "id", "name");
        assert_eq!((option.value.as_str(), option.label.as_str()), ("7", "Ann"));
        let untitled = option_of(&json!({ "slug": "news", "name": null }), "slug", "name");
        assert_eq!((untitled.value.as_str(), untitled.label.as_str()), ("news", "news"));
    }
}
