use std::marker::PhantomData;

use super::{editable, editable_cell_state};
use crate::model_column::{Boolean, ModelColumn};
use crate::resource::{ErasedRecord, RecordFn};
use crate::schema::{self, Color, Icon};
use crate::table::{Column, ColumnSpec, TableColumn, column};

/// An on/off switch in each row that writes the record's boolean column as it is flipped, through
/// the resource's form field of the same name: `PATCH {panel}/{resource}/{key}/columns/{name}`
/// checks the policy's `update`, the field's rules and the row's version, and the cell rolls back
/// when the write fails. A record that `disabled_with` holds for shows its value in a disabled switch.
///
/// ```ignore
/// ToggleColumn::new(Post::featured).on_color(Color::Success)
/// ```
pub struct ToggleColumn<M, V> {
    spec: ToggleColumnSpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct ToggleColumnSpec {
    column: Column,
    builtin: schema::ToggleColumn,
    disabled: Option<RecordFn<bool>>,
}

impl<M, V> std::fmt::Debug for ToggleColumn<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ToggleColumn").finish_non_exhaustive()
    }
}

impl<M, V: Boolean> ToggleColumn<M, V> {
    /// A switch that writes `column`, headed by the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        let mut header = Column::new(column.name());
        header.set_editable();
        Self {
            spec: ToggleColumnSpec {
                column: header,
                builtin: schema::ToggleColumn::default(),
                disabled: None,
            },
            model: PhantomData,
        }
    }
}

impl<M, V> ToggleColumn<M, V> {
    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.spec.column.set_sortable();
        self
    }

    /// Shows `icon` in the switch's thumb while it is on.
    pub fn on_icon(mut self, icon: Icon) -> Self {
        self.spec.builtin.on_icon = Some(icon);
        self
    }

    /// Shows `icon` in the switch's thumb while it is off.
    pub fn off_icon(mut self, icon: Icon) -> Self {
        self.spec.builtin.off_icon = Some(icon);
        self
    }

    /// Colors the switch while it is on, rather than with `primary`.
    pub fn on_color(mut self, color: Color) -> Self {
        self.spec.builtin.on_color = Some(color);
        self
    }

    /// Colors the switch while it is off, rather than with `gray`.
    pub fn off_color(mut self, color: Color) -> Self {
        self.spec.builtin.off_color = Some(color);
        self
    }
}

column!(ToggleColumn<V>);
editable!(ToggleColumn);

impl ColumnSpec for ToggleColumnSpec {
    fn to_schema(&self) -> schema::Column {
        schema::ToggleColumn {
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

    fn cell_state(&self, record: &ErasedRecord<'_>) -> Option<schema::CellState> {
        editable_cell_state(self.disabled.as_ref(), record)
    }
}

impl<M: 'static, V: 'static> TableColumn<M> for ToggleColumn<M, V> {
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec> {
        Box::new(self.spec)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_switch_writes_its_boolean_column() {
        let published = ToggleColumn::new(Post::PUBLISHED)
            .on_icon(Icon::Eye)
            .on_color(Color::Success)
            .without_optimistic();
        assert!(published.spec.column().is_editable());
        let schema = serde_json::to_value(published.spec.to_schema()).unwrap();
        assert_eq!(schema["component"], json!("ToggleColumn"));
        assert_eq!(schema["onColor"], json!("success"));
        assert_eq!(schema["withoutOptimistic"], json!(true));
    }
}
