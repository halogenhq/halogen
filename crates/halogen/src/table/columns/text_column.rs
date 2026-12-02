use std::marker::PhantomData;

use crate::model_column::{ModelColumn, Searchable};
use crate::table::{Column, column};

/// Shows a column's value as text. `V` is the column's value type, which decides whether the
/// column is searchable.
pub struct TextColumn<M, V> {
    column: Column,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> TextColumn<M, V> {
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self {
            column: Column::new(column.name()),
            model: PhantomData,
        }
    }

    /// Includes this column in the table's search.
    pub fn searchable(mut self) -> Self
    where
        V: Searchable,
    {
        self.column.set_searchable();
        self
    }

    /// Cuts the text after `characters` characters and shows the rest on hover.
    pub fn limit(mut self, characters: usize) -> Self {
        self.column.prop("limit", characters);
        self
    }

    /// Adds a button that copies the value to the clipboard.
    pub fn copyable(mut self) -> Self {
        self.column.prop("copyable", true);
        self
    }
}

column!(TextColumn<V>, "TextColumn");

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::TableColumn;

    #[test]
    fn limit_and_copyable_are_props() {
        let schema = TextColumn::new(Post::TITLE).limit(40).copyable().to_schema();
        assert_eq!(schema.props["limit"], json!(40));
        assert_eq!(schema.props["copyable"], json!(true));
    }

    #[test]
    fn a_plain_column_has_no_props() {
        assert!(TextColumn::new(Post::ID).to_schema().props.is_empty());
    }
}
