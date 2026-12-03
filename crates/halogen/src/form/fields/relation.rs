use std::any::type_name;

use laravel::validation::InvalidInput;
use serde_json::Value;

use super::checkbox_list::CheckboxList;
use super::select::{Select, as_text};
use crate::form::{Form, FormValue};
use crate::model_column::{HasRelation, ModelColumn, Searchable};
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

impl<M> Select<M, RelatedKeys> {
    /// A select of several records of a related model, which `relation`, a `#[belongs_to_many]`
    /// relation such as `Post::tags`, links to the record through its join table. `title` is the
    /// related model's text column that labels each option and that the search looks in, as in
    /// [`relationship`](Self::relationship). The field is named after the relation.
    ///
    /// `#[halogen::resource]` reads the related model from `title`, and links the record to exactly
    /// the chosen records after it writes it, with the relation's `sync`, inside the write's
    /// transaction: a sync that fails rolls the write back. The edit page starts with the records
    /// the record links. Each record that the save adds must exist and, when the panel has the
    /// related model's resource, be in its `query` scope, for a user whom it allows to `view_any`.
    pub fn belongs_to_many<R, Q, T>(_relation: R, title: T) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        T: ModelColumn<<M as HasRelation<R>>::Related>,
        T::Value: Searchable,
    {
        Self::for_column(relation_name::<R>(), Some(title.name()))
    }
}

impl<M> CheckboxList<M, RelatedKeys> {
    /// A checkbox for each record of a related model, which `relation`, a `#[belongs_to_many]`
    /// relation such as `Post::tags`, links to the record through its join table, labelled by
    /// `title`, the related model's text column. It shows the first [`OPTIONS_LIMIT`] records by
    /// title, and saves as [`Select::belongs_to_many`] does.
    pub fn belongs_to_many<R, Q, T>(_relation: R, title: T) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        T: ModelColumn<<M as HasRelation<R>>::Related>,
        T::Value: Searchable,
    {
        Self::for_relation(relation_name::<R>(), title.name())
    }
}

/// The value of a field of a `#[belongs_to_many]` relation: the keys of the records it links, which
/// the browser sends as a list of text or numbers, as text. `#[halogen::resource]` reads each one as
/// the related model's key.
#[derive(Debug, Clone, Copy)]
pub struct RelatedKeys;

impl FormValue for RelatedKeys {
    type Input = Vec<String>;

    const LIST: bool = true;

    fn decode(value: Value) -> Option<Vec<String>> {
        match value {
            Value::Array(keys) => keys.into_iter().map(as_text).collect(),
            _ => None,
        }
    }
}

/// The name of the relation method `R`, such as `tags` for `Post::tags`: the last segment of its
/// type's name. No public laravel-rust item gives it, and `#[halogen::resource]`, which reads the
/// relation's path in `form()` and `table()`, fails the panel's boot when a field's name differs
/// from it.
pub(crate) fn relation_name<R>() -> &'static str {
    let name = type_name::<R>();
    name.rsplit("::").next().unwrap_or(name)
}

/// The keys that a `#[belongs_to_many]` field's `value` adds to `linked`, the value of the keys that
/// the record links: those of `value` that `linked` doesn't hold, once each, as text. None when
/// `value` isn't a list of keys.
pub(crate) fn attached(value: &Value, linked: Option<&Value>) -> Option<Vec<String>> {
    let Value::Array(keys) = value else {
        return None;
    };
    let linked: Vec<String> = match linked {
        Some(Value::Array(linked)) => linked.iter().cloned().filter_map(as_text).collect(),
        _ => Vec::new(),
    };
    let mut attached: Vec<String> = Vec::new();
    for key in keys {
        let key = as_text(key.clone())?;
        if !linked.contains(&key) && !attached.contains(&key) {
            attached.push(key);
        }
    }
    Some(attached)
}

/// The error of a relationship field that chooses a record it may not: the usual `422`, with the
/// `exists` rule's message, labelled as the form labels the field.
pub fn invalid_choice<M: 'static>(form: &Form<M>, field: &'static str) -> laravel::Error {
    let mut errors = InvalidInput::new();
    add_invalid_choice(&mut errors, form, field);
    errors.into()
}

/// Adds the message of [`invalid_choice`] to `errors`.
pub(crate) fn add_invalid_choice<M: 'static>(errors: &mut InvalidInput, form: &Form<M>, field: &'static str) {
    let label = form
        .fields()
        .find(|candidate| candidate.name() == field)
        .map(|field| field.field_rules().attribute(&field.label()))
        .unwrap_or_default();
    errors.add(field, format!("The selected {label} is invalid."));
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
    use crate::form::FormComponent;
    use crate::model_column::fixtures::{Post, Tag};

    #[test]
    fn an_option_is_the_records_key_and_title() {
        let option = option_of(&json!({ "id": 7, "name": "Ann" }), "id", "name");
        assert_eq!((option.value.as_str(), option.label.as_str()), ("7", "Ann"));
        let untitled = option_of(&json!({ "slug": "news", "name": null }), "slug", "name");
        assert_eq!((untitled.value.as_str(), untitled.label.as_str()), ("news", "news"));
    }

    #[test]
    fn a_belongs_to_many_field_is_named_after_its_relation_and_chooses_several() {
        let select = serde_json::to_value(FormComponent::<Post>::to_schema(&Select::belongs_to_many(
            Post::tags,
            Tag::NAME,
        )))
        .unwrap();
        assert_eq!(select["name"], "tags");
        assert_eq!(select["multiple"], true);
        assert_eq!(select["default"], json!([]));
        assert_eq!(select["relationship"], json!({ "titleAttribute": "name" }));
        assert!(select.get("options").is_none());

        let list = serde_json::to_value(FormComponent::<Post>::to_schema(
            &CheckboxList::belongs_to_many(Post::tags, Tag::NAME).columns(2),
        ))
        .unwrap();
        assert_eq!(list["component"], "CheckboxList");
        assert_eq!(list["name"], "tags");
        assert_eq!(list["relationship"], json!({ "titleAttribute": "name" }));
    }

    #[test]
    fn related_keys_are_a_list_of_text_or_numbers() {
        assert_eq!(
            RelatedKeys::decode(json!(["1", 2])),
            Some(vec!["1".to_owned(), "2".to_owned()])
        );
        assert_eq!(RelatedKeys::decode(json!([])), Some(Vec::new()));
        for invalid in [json!("1"), json!([null]), json!([true]), json!([["1"]])] {
            assert_eq!(RelatedKeys::decode(invalid.clone()), None, "{invalid}");
        }
    }

    #[test]
    fn the_attached_keys_are_those_not_linked_yet() {
        let linked = json!([1, "2"]);
        assert_eq!(
            attached(&json!(["1", 3, "3", 4]), Some(&linked)),
            Some(vec!["3".into(), "4".into()])
        );
        assert_eq!(attached(&json!(["2"]), Some(&linked)), Some(Vec::new()));
        assert_eq!(attached(&json!(["5"]), None), Some(vec!["5".into()]));
        assert_eq!(attached(&json!("5"), None), None);
        assert_eq!(attached(&json!([null]), None), None);
    }
}
