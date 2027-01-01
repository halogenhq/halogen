pub(super) mod checkbox_column;
pub(super) mod color_column;
pub(super) mod icon_column;
pub(crate) mod image_column;
pub(super) mod progress_column;
pub(crate) mod select_column;
pub(super) mod sparkline_column;
pub(crate) mod text_column;
pub(super) mod text_input_column;
pub(super) mod toggle_column;

use std::any::Any;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;

use crate::form::{Field, Read, RelatedValue};
use crate::resource::{BoxFuture, ErasedRecord, RecordFn};
use crate::schema::{self, CellState, Color, Icon, Operation};
use crate::url::is_safe_url;

// Reads a page's values of a column at once, in the order of its records.
pub(crate) type Loader = Box<dyn Fn(&[ErasedRecord<'_>]) -> BoxFuture<'static, Vec<Value>> + Send + Sync>;

// `load` takes the keys that `key` gives the records and answers a map from each to its value.
pub(crate) fn keyed_loader<M, K, V, F, L, Fut>(key: F, load: L) -> Loader
where
    M: 'static,
    V: Serialize + Send + 'static,
    K: Eq + Hash + Clone + Send + Sync + 'static,
    F: Fn(&M) -> K + Send + Sync + 'static,
    L: Fn(Vec<K>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = laravel::Result<HashMap<K, V>>> + Send + 'static,
{
    Box::new(move |records: &[ErasedRecord<'_>]| {
        let keys: Vec<K> = records.iter().map(|record| key(record.typed())).collect();
        let loading = load(keys.clone());
        Box::pin(async move {
            let values = loading.await?;
            Ok(keys
                .iter()
                .map(|key| {
                    values
                        .get(key)
                        .map_or(Value::Null, |value| serde_json::to_value(value).unwrap_or(Value::Null))
                })
                .collect())
        })
    })
}

// The future outlives the page's borrowed records, so it loads from clones of them. A cell gets what `shown` makes of a
// record's value.
pub(crate) fn related_loader<M, R, S>(value: R, shown: fn(R::Value) -> S) -> Loader
where
    M: Any + Clone + Send + Sync,
    R: RelatedValue<M>,
    S: Serialize + 'static,
{
    let value = Arc::new(value);
    Box::new(move |records: &[ErasedRecord<'_>]| {
        let records: Vec<M> = records.iter().map(|record| record.typed::<M>().clone()).collect();
        let value = Arc::clone(&value);
        Box::pin(async move {
            let records: Vec<&M> = records.iter().collect();
            let values = value.load(&records, &Read::current().await).await?;
            Ok(values
                .into_iter()
                .map(|value| serde_json::to_value(shown(value)).unwrap_or(Value::Null))
                .collect())
        })
    })
}

const EDITABLE: [&str; 4] = ["ToggleColumn", "CheckboxColumn", "SelectColumn", "TextInputColumn"];

// A cell writes the record through the form's field of its column's name.
pub(crate) fn editable_problems(name: &str, table: &schema::Table, fields: &[&Field]) -> Vec<String> {
    let board = table.board.iter().filter_map(|board| {
        let field = fields
            .iter()
            .find(|field| field.name() == board.column && field.is_writable_on(Operation::Edit));
        match field {
            Some(field) if !board.columns.is_empty() || field.relationship().is_some() => None,
            Some(_) => Some(format!(
                "{name}'s board moves records by the related record of `{}`, so the form's field of its name must be a \
                 `Select::relationship` over the same column",
                board.column,
            )),
            None => Some(format!(
                "{name}'s board writes `{}` through the form's field of its name, which the form must have and its \
                 edit page write: add the field, or drop the board",
                board.column,
            )),
        }
    });
    let calendar = table
        .calendar
        .iter()
        .filter(|calendar| !calendar.without_moves)
        .flat_map(|calendar| [Some(&calendar.start), calendar.end.as_ref()].map(|column| ("calendar", column)));
    let planner = table
        .planner
        .iter()
        .filter(|planner| !planner.without_moves)
        .flat_map(|planner| {
            [Some(&planner.start), planner.end.as_ref(), Some(&planner.row)].map(|column| ("planner", column))
        });
    let written = |name: &str| {
        fields
            .iter()
            .find(|field| field.name() == name && field.is_writable_on(Operation::Edit))
    };
    let moves = calendar
        .chain(planner)
        .filter_map(|(layout, column)| Some((layout, column?)))
        .filter(|(_, column)| written(column).is_none())
        .map(|(layout, column)| {
            format!(
                "{name}'s {layout} writes `{column}` through the form's field of its name, which the form must have \
                 and its edit page write: add the field, or keep the records in place with `without_moves()`"
            )
        });
    let rows = table
        .planner
        .iter()
        .filter(|planner| !planner.without_moves)
        .filter(|planner| written(&planner.row).is_some_and(|field| field.relationship().is_none()))
        .map(|planner| {
            format!(
                "{name}'s planner moves records to the row of another related record of `{}`, so the form's field of \
                 its name must be a `Select::relationship` over the same column",
                planner.row,
            )
        });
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
                     its edit page write: add the field, or show a column that isn't edited",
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
        .chain(board)
        .chain(moves)
        .chain(rows)
        .collect()
}

pub(crate) fn editable_cell_state(disabled: Option<&RecordFn<bool>>, record: &ErasedRecord<'_>) -> Option<CellState> {
    disabled.filter(|disabled| disabled.call(record)).map(|_| CellState {
        disabled: true,
        ..CellState::default()
    })
}

// The type must be `$ty<M, V>`, whose `spec` has a `disabled: Option<RecordFn<bool>>` member and a `builtin` member whose
// schema has `without_optimistic`.
macro_rules! editable {
    ($ty:ident) => {
        impl<M, V> $ty<M, V> {
            /// Disables the control in the cell of each record that `disabled` holds for, which shows
            /// the record's value, and refuses a write of that cell with a `403`, as in
            /// `disabled_with(|comment: &Comment| comment.deleted_at.is_some())`. The closure runs on
            /// the server, over each row the list reads and over the record that a write reaches.
            pub fn disabled_with(mut self, disabled: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self
            where
                M: 'static,
            {
                self.spec.disabled = Some($crate::resource::RecordFn::new(disabled));
                self
            }

            /// Shows the new value only once the server saved it, rather than at once.
            pub fn without_optimistic(mut self) -> Self {
                self.spec.builtin.without_optimistic = true;
                self
            }
        }
    };
}

pub(super) use editable;

#[derive(Default)]
pub(crate) struct CellStates {
    pub(crate) tooltip: Option<RecordFn<Option<String>>>,
    pub(crate) color: Option<RecordFn<Option<Color>>>,
    pub(crate) currency: Option<RecordFn<Option<String>>>,
    pub(crate) icon: Option<RecordFn<Option<Icon>>>,
    pub(crate) description: Option<RecordFn<Option<String>>>,
    pub(crate) url: Option<RecordFn<Option<String>>>,
}

impl CellStates {
    pub(crate) fn of(&self, record: &ErasedRecord<'_>) -> Option<CellState> {
        let state = CellState {
            tooltip: self.tooltip.as_ref().and_then(|cell| cell.call(record)),
            color: self.color.as_ref().and_then(|cell| cell.call(record)),
            currency: self.currency_of(record),
            icon: self.icon.as_ref().and_then(|cell| cell.call(record)),
            description: self.description.as_ref().and_then(|cell| cell.call(record)),
            url: self
                .url
                .as_ref()
                .and_then(|cell| cell.call(record))
                .filter(|url| is_safe_url(url)),
            ..CellState::default()
        };
        (!state.is_empty()).then_some(state)
    }

    pub(crate) fn currency_of(&self, record: &ErasedRecord<'_>) -> Option<String> {
        self.currency.as_ref().and_then(|cell| cell.call(record))
    }

    pub(crate) fn has_icons(&self) -> bool {
        self.icon.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entries::tests::record;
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
        assert!(table.spec.is_cell_disabled("published", &record(&Post)));
        assert!(!table.spec.is_cell_disabled("title", &record(&Post)));
        assert!(!table.spec.is_cell_disabled("views", &record(&Post)));
        assert!(!table.spec.is_cell_disabled("body", &record(&Post)));
        let disabled = RecordFn::new(|_: &Post| true);
        assert_eq!(
            serde_json::to_value(editable_cell_state(Some(&disabled), &record(&Post))).unwrap(),
            serde_json::json!({ "disabled": true })
        );
        assert_eq!(editable_cell_state(None, &record(&Post)), None);
    }
}
