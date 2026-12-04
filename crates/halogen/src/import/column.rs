use std::marker::PhantomData;

use serde_json::Value;

use crate::ModelColumn;
use crate::form::FormValue;

/// A column of the model `M` that an import writes from a column of the file, as in
/// `ImportColumn::new(Subscriber::email).required_mapping()`.
///
/// Each cell becomes the value that the form's field sends for the column, as a query string's text
/// does: `"true"` or `"1"` for a boolean, `"5"` for a number, and a blank cell `null`. A list column,
/// such as `Json<Vec<String>>`, takes its items separated by commas. The import then writes the
/// value through the form, whose field validates it with its typed rules, so a column needs a field
/// in the resource's form.
pub struct ImportColumn<M> {
    pub(super) column: Column,
    model: PhantomData<fn() -> M>,
}

/// An import column without its model's type.
#[derive(Debug, Clone)]
pub(super) struct Column {
    pub(super) name: &'static str,
    pub(super) label: Option<String>,
    pub(super) is_mapping_required: bool,
    pub(super) is_list: bool,
    pub(super) cast: fn(Value) -> Value,
    /// The related model's column that a relationship column looks the record up by.
    pub(super) related: Option<&'static str>,
}

impl<M> ImportColumn<M> {
    /// An import column that writes `column`, labelled as its form field unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        Self::of::<C::Value>(column.name(), None)
    }

    /// An import column that writes `key`, a foreign key column, with the key of the related record
    /// whose `title` holds the cell's text, as a category by its name in
    /// `ImportColumn::relationship(Post::category_id, Category::name)`. The record is looked up among
    /// those of the related model's resource's query scope, and the form's relationship select checks
    /// that the user may choose it. A cell that matches no record fails its row.
    pub fn relationship<K, T, R>(key: K, title: T) -> Self
    where
        K: ModelColumn<M>,
        K::Value: FormValue,
        T: ModelColumn<R>,
    {
        Self::of::<K::Value>(key.name(), Some(title.name()))
    }

    fn of<V: FormValue>(name: &'static str, related: Option<&'static str>) -> Self {
        Self {
            column: Column {
                name,
                label: None,
                is_mapping_required: false,
                is_list: V::LIST,
                cast: V::from_query,
                related,
            },
            model: PhantomData,
        }
    }

    /// Sets the label that the import's dialog shows, and that it matches the file's headers with,
    /// which defaults to the form field's.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.column.label = Some(label.into());
        self
    }

    /// Requires the user to choose the file's column for this one before the import starts. A column
    /// that the form requires on create needs it, unless the import only updates.
    pub fn required_mapping(mut self) -> Self {
        self.column.is_mapping_required = true;
        self
    }
}

impl Column {
    /// The value that the form's field receives for `cell`, a cell of the file, or the text to look a
    /// related record up by for a relationship column.
    pub(super) fn value(&self, cell: &str) -> Value {
        let cell = cell.trim();
        if cell.is_empty() {
            return Value::Null;
        }
        if self.related.is_some() {
            return Value::String(cell.to_owned());
        }
        let value = match self.is_list {
            true => Value::Array(
                cell.split(',')
                    .map(str::trim)
                    .filter(|item| !item.is_empty())
                    .map(|item| Value::String(item.to_owned()))
                    .collect(),
            ),
            false => Value::String(cell.to_owned()),
        };
        (self.cast)(value)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::{Post, User};

    #[test]
    fn a_cell_becomes_the_value_that_its_field_sends() {
        let column = |column: ImportColumn<Post>| column.column;
        assert_eq!(column(ImportColumn::new(Post::TITLE)).value(" Hello "), json!("Hello"));
        assert_eq!(column(ImportColumn::new(Post::VIEWS)).value("42"), json!(42));
        assert_eq!(column(ImportColumn::new(Post::PUBLISHED)).value("1"), json!(true));
        assert_eq!(column(ImportColumn::new(Post::PUBLISHED)).value("yes"), json!("yes"));
        assert_eq!(
            column(ImportColumn::new(Post::TAGS)).value("rust, web,"),
            json!(["rust", "web"])
        );
        assert_eq!(column(ImportColumn::new(Post::TITLE)).value("  "), Value::Null);
    }

    #[test]
    fn a_relationship_cell_is_the_text_that_finds_the_record() {
        let column = ImportColumn::<Post>::relationship(Post::VIEWS, User::NAME).column;
        assert_eq!(column.related, Some("name"));
        assert_eq!(column.value("42"), json!("42"));
    }
}
