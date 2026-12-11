use std::marker::PhantomData;

use super::{DisabledFn, editable, editable_cell_state};
use crate::model_column::{Boolean, ModelColumn};
use crate::schema;
use crate::table::{Column, TableColumn, column};

/// A checkbox in each row that writes the record's boolean column as it is checked, through the
/// resource's form field of the same name, as a [`ToggleColumn`](crate::table::ToggleColumn) does. A
/// record that `disabled_with` holds for shows its value in a disabled checkbox.
///
/// ```ignore
/// CheckboxColumn::new(Post::pinned)
/// ```
pub struct CheckboxColumn<M, V> {
    column: Column,
    builtin: schema::CheckboxColumn,
    disabled: Option<DisabledFn<M>>,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> std::fmt::Debug for CheckboxColumn<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("CheckboxColumn").finish_non_exhaustive()
    }
}

impl<M, V: Boolean> CheckboxColumn<M, V> {
    /// A checkbox that writes `column`, headed by the column's name unless `label` sets another.
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        let mut header = Column::new(column.name());
        header.set_editable();
        Self {
            column: header,
            builtin: schema::CheckboxColumn::default(),
            disabled: None,
            model: PhantomData,
        }
    }
}

impl<M, V> CheckboxColumn<M, V> {
    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.column.set_sortable();
        self
    }
}

column!(CheckboxColumn<V>);
editable!(CheckboxColumn);

impl<M: 'static, V: 'static> TableColumn<M> for CheckboxColumn<M, V> {
    fn to_schema(&self) -> schema::Column {
        schema::CheckboxColumn {
            column: self.column.base(),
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

    #[test]
    fn a_checkbox_writes_its_boolean_column() {
        let published = CheckboxColumn::new(Post::PUBLISHED).sortable();
        assert!(published.column().is_editable());
        let schema = serde_json::to_value(published.to_schema()).unwrap();
        assert_eq!(schema["component"], json!("CheckboxColumn"));
        assert_eq!(schema["sortable"], json!(true));
        assert!(schema.get("withoutOptimistic").is_none());
    }
}
