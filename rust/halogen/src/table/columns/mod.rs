//! Table columns, one module per column type.

pub(super) mod checkbox_column;
pub(super) mod color_column;
pub(super) mod icon_column;
pub(crate) mod image_column;
pub(crate) mod select_column;
pub(crate) mod text_column;
pub(super) mod text_input_column;
pub(super) mod toggle_column;

use crate::form::Field;
use crate::schema::{self, CellState, Color, Icon, Operation};

/// The columns whose cells write the record.
const EDITABLE: [&str; 4] = ["ToggleColumn", "CheckboxColumn", "SelectColumn", "TextInputColumn"];

/// What the editable columns of the resource `name`'s table need that its form hasn't: a column's
/// cell writes the record through the form's field of its name, which the edit page must write, and
/// a relationship select column's through a relationship select, which checks the chosen record.
pub(crate) fn editable_problems(name: &str, table: &schema::Table, fields: &[&Field]) -> Vec<String> {
    table
        .columns
        .iter()
        .filter(|column| EDITABLE.contains(&column.component.as_str()))
        .filter_map(|column| {
            let written = fields
                .iter()
                .find(|field| field.name() == column.name && field.is_writable_on(Operation::Edit));
            match written {
                None => Some(format!(
                    "{name}'s {} `{}` writes through the form's field of its name, which the form must have and \
                     its edit page write",
                    column.component, column.name,
                )),
                Some(field) if column.props.contains_key("relationship") && field.relationship().is_none() => {
                    Some(format!(
                        "{name}'s SelectColumn `{}` chooses a related record, so the form's field of its name \
                         must be a `Select::relationship` over the same column",
                        column.name,
                    ))
                }
                Some(_) => None,
            }
        })
        .collect()
}

/// The closure of an editable column's `disabled_with`, which says for which records its cell is
/// read-only.
pub(crate) type DisabledFn<M> = Box<dyn Fn(&M) -> bool + Send + Sync>;

/// The state of an editable column's cell of `record`: disabled when `disabled` holds for it.
pub(crate) fn editable_cell_state<M>(disabled: Option<&DisabledFn<M>>, record: &M) -> Option<CellState> {
    disabled.filter(|disabled| disabled(record)).map(|_| CellState {
        disabled: true,
        ..CellState::default()
    })
}

/// Gives an editable column type the setters every editable column has. The type must be
/// `$ty<M, V>`, with a `disabled: Option<DisabledFn<M>>` member and a `builtin` member whose
/// schema has `without_optimistic`.
macro_rules! editable {
    ($ty:ident) => {
        impl<M, V> $ty<M, V> {
            /// Disables the control in the cell of each record that `disabled` holds for, which shows
            /// the record's value, and refuses a write of that cell with a `403`, as in
            /// `disabled_with(|comment: &Comment| comment.deleted_at.is_some())`. The closure runs on
            /// the server, over each row the list reads and over the record that a write reaches.
            pub fn disabled_with(mut self, disabled: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
                self.disabled = Some(Box::new(disabled));
                self
            }

            /// Shows the new value only once the server saved it, rather than at once.
            pub fn without_optimistic(mut self) -> Self {
                self.builtin.without_optimistic = true;
                self
            }
        }
    };
}

pub(super) use editable;

/// The key of the request's context that names the editable column whose cell the request writes.
const WRITTEN_CELL: &str = "halogen.written_cell";

/// Has the current request's update refuse its write when the cell of the column `name` is
/// read-only for the record that it reaches, through the column's `disabled_with`.
pub(crate) fn write_cell(name: &str) {
    laravel::context::add_hidden(WRITTEN_CELL, name);
}

/// The column whose cell the current request writes, if [`write_cell`] names one.
fn written_cell() -> Option<String> {
    laravel::context::Context::current()?;
    laravel::context::get_hidden(WRITTEN_CELL)
}

/// Refuses with a `403` the write of a cell that `table` shows read-only for `record`, when the
/// current request writes one.
pub fn check_written_cell<M: 'static>(table: &super::Table<M>, record: &M) -> laravel::Result<()> {
    match written_cell() {
        Some(name) if table.is_cell_disabled(&name, record) => Err(laravel::abort(403)),
        _ => Ok(()),
    }
}

type CellFn<M, T> = Box<dyn Fn(&M) -> Option<T> + Send + Sync>;

/// The closures that give each record's cell a tooltip, a color, an icon, a description or a URL of
/// its own, such as `TextColumn::tooltip_with`. The list evaluates them on the server, into each row.
pub(crate) struct CellStates<M> {
    pub(crate) tooltip: Option<CellFn<M, String>>,
    pub(crate) color: Option<CellFn<M, Color>>,
    pub(crate) icon: Option<CellFn<M, Icon>>,
    pub(crate) description: Option<CellFn<M, String>>,
    pub(crate) url: Option<CellFn<M, String>>,
}

impl<M> Default for CellStates<M> {
    fn default() -> Self {
        Self {
            tooltip: None,
            color: None,
            icon: None,
            description: None,
            url: None,
        }
    }
}

impl<M> CellStates<M> {
    /// What the closures give the cell of `record`, or `None` when they give it nothing.
    pub(crate) fn of(&self, record: &M) -> Option<CellState> {
        let state = CellState {
            tooltip: self.tooltip.as_ref().and_then(|cell| cell(record)),
            color: self.color.as_ref().and_then(|cell| cell(record)),
            icon: self.icon.as_ref().and_then(|cell| cell(record)),
            description: self.description.as_ref().and_then(|cell| cell(record)),
            url: self.url.as_ref().and_then(|cell| cell(record)),
            ..CellState::default()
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

    #[test]
    fn a_relationship_select_column_writes_through_a_relationship_select() {
        use crate::form::Select;
        use crate::model_column::fixtures::User;
        use crate::table::SelectColumn;

        let table = Table::<Post>::new()
            .columns((SelectColumn::relationship(Post::ID, User::NAME),))
            .to_schema();
        let plain = Form::<Post>::new().components((Select::new(Post::ID).options([(1, "One")]),));
        let fields: Vec<_> = plain.fields().collect();
        let problems = editable_problems("PostResource", &table, &fields);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("must be a `Select::relationship`"), "{problems:?}");

        let related = Form::<Post>::new().components((Select::relationship(Post::ID, User::NAME),));
        let fields: Vec<_> = related.fields().collect();
        assert!(editable_problems("PostResource", &table, &fields).is_empty());
    }

    #[test]
    fn a_cell_that_disabled_with_holds_for_is_read_only_for_its_record() {
        let table = Table::<Post>::new().columns((
            ToggleColumn::new(Post::PUBLISHED).disabled_with(|_: &Post| true),
            TextInputColumn::new(Post::TITLE).disabled_with(|_: &Post| false),
            TextInputColumn::new(Post::VIEWS),
        ));
        assert!(table.is_cell_disabled("published", &Post));
        assert!(!table.is_cell_disabled("title", &Post));
        assert!(!table.is_cell_disabled("views", &Post));
        assert!(!table.is_cell_disabled("body", &Post));
        let disabled: DisabledFn<Post> = Box::new(|_| true);
        assert_eq!(
            serde_json::to_value(editable_cell_state(Some(&disabled), &Post)).unwrap(),
            serde_json::json!({ "disabled": true })
        );
        assert_eq!(editable_cell_state(None, &Post), None);
    }

    #[test]
    fn a_write_that_names_no_cell_refuses_nothing() {
        let table = Table::<Post>::new().columns((ToggleColumn::new(Post::PUBLISHED).disabled_with(|_: &Post| true),));
        assert!(check_written_cell(&table, &Post).is_ok());
    }
}
