//! Table columns, one module per column type.

pub(super) mod checkbox_column;
pub(super) mod color_column;
pub(super) mod icon_column;
pub(crate) mod image_column;
pub(super) mod select_column;
pub(crate) mod text_column;
pub(super) mod text_input_column;
pub(super) mod toggle_column;

use crate::form::Field;
use crate::schema::{self, CellState, Color, Icon, Operation};

/// The columns whose cells write the record.
const EDITABLE: [&str; 4] = ["ToggleColumn", "CheckboxColumn", "SelectColumn", "TextInputColumn"];

/// What the editable columns of the resource `name`'s table need that its form hasn't: a column's
/// cell writes the record through the form's field of its name, which the edit page must write.
pub(crate) fn editable_problems(name: &str, table: &schema::Table, fields: &[&Field]) -> Vec<String> {
    table
        .columns
        .iter()
        .filter(|column| EDITABLE.contains(&column.component.as_str()))
        .filter(|column| {
            !fields
                .iter()
                .any(|field| field.name() == column.name && field.is_writable_on(Operation::Edit))
        })
        .map(|column| {
            format!(
                "{name}'s {} `{}` writes through the form's field of its name, which the form must have and \
                 its edit page write",
                column.component, column.name,
            )
        })
        .collect()
}

type Using<M, T> = Box<dyn Fn(&M) -> Option<T> + Send + Sync>;

/// The closures that give each record's cell a tooltip, a color, an icon or a description of its
/// own, such as `TextColumn::tooltip_using`. The list evaluates them on the server, into each row.
pub(crate) struct CellStates<M> {
    pub(crate) tooltip: Option<Using<M, String>>,
    pub(crate) color: Option<Using<M, Color>>,
    pub(crate) icon: Option<Using<M, Icon>>,
    pub(crate) description: Option<Using<M, String>>,
}

impl<M> Default for CellStates<M> {
    fn default() -> Self {
        Self {
            tooltip: None,
            color: None,
            icon: None,
            description: None,
        }
    }
}

impl<M> CellStates<M> {
    /// What the closures give the cell of `record`, or `None` when they give it nothing.
    pub(crate) fn of(&self, record: &M) -> Option<CellState> {
        let state = CellState {
            tooltip: self.tooltip.as_ref().and_then(|using| using(record)),
            color: self.color.as_ref().and_then(|using| using(record)),
            icon: self.icon.as_ref().and_then(|using| using(record)),
            description: self.description.as_ref().and_then(|using| using(record)),
        };
        (!state.is_empty()).then_some(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::{Form, TextInput, Toggle};
    use crate::model_column::fixtures::Post;
    use crate::table::{Table, TextInputColumn, ToggleColumn};

    #[test]
    fn an_editable_column_writes_through_a_field_that_the_edit_page_writes() {
        let table = Table::<Post>::new()
            .columns((
                ToggleColumn::new(Post::PUBLISHED),
                TextInputColumn::new(Post::TITLE),
                TextInputColumn::new(Post::VIEWS),
            ))
            .to_schema();
        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            TextInput::new(Post::TITLE).hidden_on(Operation::Edit),
        ));
        let fields: Vec<_> = form.fields().collect();
        let problems = editable_problems("PostResource", &table, &fields);
        assert_eq!(problems.len(), 2);
        assert!(problems[0].starts_with("PostResource's TextInputColumn `title`"));
        assert!(problems[1].contains("`views`"));
    }
}
