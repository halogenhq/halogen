use std::marker::PhantomData;

use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::form::FormValue;
use crate::model_column::ModelColumn;
use crate::schema;
use crate::table::{Constraint, Filter, FilterValue, TableFilter, filter};

/// The most records a relationship filter offers. It lists the first ones by title.
pub const MAX_RELATIONSHIP_OPTIONS: u64 = 1000;

/// Filters on a column equal to the chosen value. It takes the columns that a form's `Select` can
/// write, and decodes the query-string value as the column's type, so that `filter[user_id]=3`
/// compares `user_id` with the number 3.
///
/// ```ignore
/// SelectFilter::new(Post::status).options([("draft", "Draft"), ("published", "Published")])
/// SelectFilter::relationship(Post::user_id, User::name).label("Author")
/// ```
pub struct SelectFilter<M> {
    filter: Filter,
    decode: fn(&str) -> Option<Value>,
    options: Vec<String>,
    model: PhantomData<fn() -> M>,
}

impl<M> SelectFilter<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
        <C::Value as FormValue>::Input: Serialize,
    {
        Self {
            filter: Filter::new(column.name()),
            decode: decode::<C::Value>,
            options: Vec::new(),
            model: PhantomData,
        }
    }

    /// A select over the records of a related model: `key` is this model's foreign key column, and
    /// `title` the related model's column that labels each option, as in
    /// `SelectFilter::relationship(Post::user_id, User::name)`. The filter is named after `key`.
    ///
    /// The list page offers the first [`MAX_RELATIONSHIP_OPTIONS`] related records, ordered by
    /// `title`, to the users whom the related model's resource in the panel lets `view_any`. To
    /// anyone else, and when the panel has no such resource, it offers none.
    pub fn relationship<R, K, T>(key: K, title: T) -> Self
    where
        K: ModelColumn<M>,
        K::Value: FormValue,
        <K::Value as FormValue>::Input: Serialize,
        T: ModelColumn<R>,
    {
        let mut select = Self::new(key);
        select
            .filter
            .prop("relationship", json!({ "titleAttribute": title.name() }));
        select
    }

    /// Sets the choices, as `(value, label)` pairs in the order they are shown. Only these values
    /// filter the table then; any other value is ignored.
    pub fn options<V: Serialize, L: Into<String>>(mut self, options: impl IntoIterator<Item = (V, L)>) -> Self {
        let mut labels = Map::new();
        self.options.clear();
        for (value, label) in options {
            let value = match serde_json::to_value(value) {
                Ok(Value::String(value)) => value,
                Ok(value) => value.to_string(),
                Err(error) => panic!("a select filter's option value must serialize to JSON: {error}"),
            };
            labels.insert(value.clone(), Value::String(label.into()));
            self.options.push(value);
        }
        self.filter.prop("options", labels);
        self
    }

    /// Sets the label of the choice that doesn't filter. The renderer says "All" without one.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.filter.prop("placeholder", placeholder.into());
        self
    }
}

/// A JSON value as an option's value or label: text as it is, and numbers and booleans as they
/// print. Anything else, such as `null`, has no text.
pub fn option_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(_) | Value::Bool(_) => Some(value.to_string()),
        _ => None,
    }
}

/// The query-string value as the JSON of the column's type, or `None` when it isn't one.
fn decode<T>(value: &str) -> Option<Value>
where
    T: FormValue,
    T::Input: Serialize,
{
    let input = T::decode(Value::String(value.to_owned()))?;
    serde_json::to_value(input).ok()
}

filter!(SelectFilter);

impl<M: 'static> TableFilter<M> for SelectFilter<M> {
    fn to_schema(&self) -> schema::Filter {
        self.filter.to_schema("SelectFilter")
    }

    fn filter(&self) -> &Filter {
        &self.filter
    }

    /// One value keeps the records equal to it, and a list those equal to one of its values. The
    /// values that aren't options, or don't decode as the column's type, are ignored.
    fn constraint(&self, value: &FilterValue) -> Option<Constraint> {
        let column = self.filter.column()?;
        let decode = |value: &str| {
            let is_option = self.options.is_empty() || self.options.iter().any(|option| option == value);
            is_option.then(|| (self.decode)(value)).flatten()
        };
        match value {
            FilterValue::One(value) => Some(Constraint::Equals(column, decode(value)?)),
            FilterValue::Many(values) => {
                let values: Vec<Value> = values.iter().filter_map(|value| decode(value)).collect();
                (!values.is_empty()).then_some(Constraint::In(column, values))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn static_options_are_props_and_the_only_values() {
        let filter = SelectFilter::<Post>::new(Post::TITLE)
            .label("Title")
            .placeholder("Any title")
            .options([("hello", "Hello"), ("world", "World")]);
        assert_eq!(
            serde_json::to_value(filter.to_schema()).unwrap(),
            json!({
                "component": "SelectFilter",
                "name": "title",
                "label": "Title",
                "placeholder": "Any title",
                "options": { "hello": "Hello", "world": "World" },
            })
        );
        assert_eq!(
            filter.constraint(&"world".into()),
            Some(Constraint::Equals("title", json!("world")))
        );
        assert_eq!(filter.constraint(&"other".into()), None);
    }

    #[test]
    fn values_decode_as_the_column_type() {
        let filter = SelectFilter::<Post>::new(Post::ID).options([(1, "One"), (2, "Two")]);
        assert_eq!(
            serde_json::to_value(filter.to_schema()).unwrap()["options"],
            json!({ "1": "One", "2": "Two" })
        );
        assert_eq!(filter.constraint(&"2".into()), Some(Constraint::Equals("id", json!(2))));
        assert_eq!(filter.constraint(&"3".into()), None);

        let any = SelectFilter::<Post>::new(Post::ID);
        assert_eq!(any.constraint(&"7".into()), Some(Constraint::Equals("id", json!(7))));
        assert_eq!(any.constraint(&"seven".into()), None);
    }

    #[test]
    fn a_list_keeps_the_records_equal_to_one_of_its_valid_values() {
        let filter = SelectFilter::<Post>::new(Post::ID).options([(1, "One"), (2, "Two"), (3, "Three")]);
        assert_eq!(
            filter.constraint(&["1", "x", "3", "4"].into()),
            Some(Constraint::In("id", vec![json!(1), json!(3)]))
        );
        assert_eq!(filter.constraint(&["4", "x"].into()), None);
        assert_eq!(filter.constraint(&FilterValue::Many(Vec::new())), None);
    }

    #[test]
    fn a_nullable_column_filters_on_its_value() {
        let filter = SelectFilter::<Post>::new(Post::BODY);
        assert_eq!(
            filter.constraint(&"x".into()),
            Some(Constraint::Equals("body", json!("x")))
        );
    }

    #[test]
    fn option_text_is_text_numbers_and_booleans() {
        assert_eq!(option_text(&json!("Ann")).as_deref(), Some("Ann"));
        assert_eq!(option_text(&json!(42)).as_deref(), Some("42"));
        assert_eq!(option_text(&json!(true)).as_deref(), Some("true"));
        assert_eq!(option_text(&Value::Null), None);
    }

    #[test]
    fn a_relationship_names_the_title_attribute() {
        let filter = SelectFilter::<Post>::relationship(Post::ID, Post::TITLE).label("Author");
        let schema = serde_json::to_value(filter.to_schema()).unwrap();
        assert_eq!(schema["name"], json!("id"));
        assert_eq!(schema["relationship"], json!({ "titleAttribute": "title" }));
        assert!(schema.get("options").is_none());
        assert_eq!(filter.constraint(&"4".into()), Some(Constraint::Equals("id", json!(4))));
        assert_eq!(filter.constraint(&"x".into()), None);
    }
}
