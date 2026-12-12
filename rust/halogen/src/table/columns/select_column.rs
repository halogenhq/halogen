use std::marker::PhantomData;

use serde::Serialize;
use serde_json::Value;

use super::{DisabledFn, editable, editable_cell_state};
use crate::form::FormValue;
use crate::model_column::{ModelColumn, Searchable};
use crate::options::{EnumColumn, enum_options};
use crate::schema::{self, SelectOption};
use crate::table::{Column, TableColumn, column};

/// A select in each row that writes the record's column as an option is chosen, through the
/// resource's form field of the same name: `PATCH {panel}/{resource}/{key}/columns/{name}` allows
/// only the column's options but the disabled ones, then checks the policy's `update`, the field's
/// rules and the row's version, and the cell rolls back when the write fails. A record that
/// `disabled_with` holds for shows its value in a disabled select.
///
/// ```ignore
/// SelectColumn::new(Comment::status).enum_options().disabled_options_with(|value| value == "spam")
/// ```
pub struct SelectColumn<M, V> {
    column: Column,
    builtin: schema::SelectColumn,
    disabled_options: Option<Box<DisabledOptionFn>>,
    disabled: Option<DisabledFn<M>>,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> std::fmt::Debug for SelectColumn<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SelectColumn").finish_non_exhaustive()
    }
}

type DisabledOptionFn = dyn Fn(&str) -> bool + Send + Sync;

impl<M, V: FormValue> SelectColumn<M, V> {
    /// A select that writes `column`, headed by the column's name unless `label` sets another. A
    /// nullable column lets the user clear the choice.
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        let mut header = Column::new(column.name());
        header.set_editable();
        Self {
            column: header,
            builtin: schema::SelectColumn {
                nullable: V::NULLABLE,
                ..schema::SelectColumn::default()
            },
            disabled_options: None,
            disabled: None,
            model: PhantomData,
        }
    }

    /// Sets the options as `(value, label)` pairs, shown in this order. A value serializes to a
    /// string or a number of the column's type, as in `[(Status::Draft, "Draft")]` or
    /// `[(1, "Low"), (2, "High")]`.
    ///
    /// # Panics
    ///
    /// When a value isn't one the column takes, or repeats another, so that the panel fails to boot.
    #[track_caller]
    pub fn options<O: Serialize, L: Into<String>>(mut self, options: impl IntoIterator<Item = (O, L)>) -> Self {
        let name = self.column.name();
        let mut choices: Vec<SelectOption> = Vec::new();
        for (value, label) in options {
            let value = match serde_json::to_value(value) {
                Ok(Value::String(text)) => text,
                Ok(Value::Number(number)) => number.to_string(),
                _ => panic!("an option of the `{name}` select column must serialize to a string or a number"),
            };
            assert!(
                V::decode(Value::String(value.clone())).is_some(),
                "the option `{value}` of the `{name}` select column isn't a value of its column"
            );
            assert!(
                choices.iter().all(|known| known.value != value),
                "the `{name}` select column has two options with the value `{value}`"
            );
            choices.push(SelectOption::new(value, label));
        }
        self.builtin.options = choices;
        self
    }

    /// Sets the options of a column whose type implements [`HasOptions`](crate::HasOptions), such as
    /// an enum: each of its values, labelled by its [`HasLabel`](crate::HasLabel), in their order.
    #[track_caller]
    pub fn enum_options(self) -> Self
    where
        V: EnumColumn,
    {
        self.options(enum_options::<V>())
    }
}

impl<M, V> SelectColumn<M, V> {
    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.column.set_sortable();
        self
    }

    /// Lets users find records by this column's text in the table's search.
    pub fn searchable(mut self) -> Self
    where
        V: Searchable,
    {
        self.column.set_searchable();
        self
    }

    /// Shows the options whose value `disabled` holds for, as text, but keeps them from being
    /// chosen, and a write from choosing them.
    pub fn disabled_options_with(mut self, disabled: impl Fn(&str) -> bool + Send + Sync + 'static) -> Self {
        self.disabled_options = Some(Box::new(disabled));
        self
    }

    /// Lets the user filter the options by typing, for a long list.
    pub fn searchable_options(mut self) -> Self {
        self.builtin.searchable_options = true;
        self
    }

    /// Shows `placeholder` while nothing is chosen, rather than the catalog's.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.builtin.placeholder = Some(placeholder.into());
        self
    }

    /// Keeps the user from going back to no choice once one is made, even on a nullable column.
    pub fn without_selectable_placeholder(mut self) -> Self {
        self.builtin.without_selectable_placeholder = true;
        self
    }
}

column!(SelectColumn<V>);
editable!(SelectColumn);

impl<M: 'static, V: 'static> TableColumn<M> for SelectColumn<M, V> {
    fn to_schema(&self) -> schema::Column {
        let disabled_options = match &self.disabled_options {
            Some(disabled) => self
                .builtin
                .options
                .iter()
                .filter(|option| disabled(&option.value))
                .map(|option| option.value.clone())
                .collect(),
            None => Vec::new(),
        };
        schema::SelectColumn {
            column: self.column.base(),
            disabled_options,
            ..self.builtin.clone()
        }
        .into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }

    fn cell_state(&self, record: &M) -> Option<schema::CellState> {
        editable_cell_state(self.disabled.as_ref(), record)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::options::fixtures::Status;

    struct Stage;

    impl ModelColumn<Post> for Stage {
        type Value = Status;

        fn name(&self) -> &'static str {
            "stage"
        }
    }

    fn schema<V: 'static>(column: SelectColumn<Post, V>) -> Value {
        serde_json::to_value(column.to_schema()).unwrap()
    }

    #[test]
    fn an_enums_options_are_its_values_and_a_disabled_one_shows() {
        let stage = SelectColumn::new(Stage)
            .enum_options()
            .disabled_options_with(|value| value == "published")
            .searchable_options();
        assert!(stage.column().is_editable());
        let stage = schema(stage);
        assert_eq!(stage["component"], json!("SelectColumn"));
        assert_eq!(
            stage["options"][1],
            json!({ "value": "in_review", "label": "In review" })
        );
        assert_eq!(stage["disabledOptions"], json!(["published"]));
        assert_eq!(stage["searchableOptions"], json!(true));
        assert!(stage.get("nullable").is_none());
    }

    #[test]
    fn numbers_are_options_as_text() {
        let views = schema(SelectColumn::new(Post::VIEWS).options([(1, "One"), (2, "Two")]));
        assert_eq!(views["options"][0]["value"], json!("1"));
    }

    #[test]
    #[should_panic(expected = "two options with the value `1`")]
    fn an_option_appears_once() {
        let _ = SelectColumn::new(Post::VIEWS).options([(1, "One"), (1, "Uno")]);
    }
}
