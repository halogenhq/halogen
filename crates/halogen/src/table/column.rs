use serde::Serialize;
use serde_json::Value;

use crate::model_column::label_for;
use crate::schema;

/// What every table column shares: the model column it shows, its label, and whether users can
/// sort, search and hide it. The list query reads it to whitelist sorting and searching.
#[derive(Debug, Clone)]
pub struct Column {
    name: &'static str,
    label: Option<String>,
    sortable: bool,
    searchable: bool,
    toggleable: bool,
}

impl Column {
    pub(crate) fn new(name: &'static str) -> Self {
        Self {
            name,
            label: None,
            sortable: false,
            searchable: false,
            toggleable: false,
        }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn label(&self) -> String {
        self.label.clone().unwrap_or_else(|| label_for(self.name))
    }

    pub fn is_sortable(&self) -> bool {
        self.sortable
    }

    pub fn is_searchable(&self) -> bool {
        self.searchable
    }

    pub(crate) fn base(&self) -> schema::ColumnBase {
        schema::ColumnBase {
            name: self.name.into(),
            label: self.label(),
            sortable: self.sortable,
            searchable: self.searchable,
            toggleable: self.toggleable,
        }
    }

    /// A value of this column as the record carries it, which a color or an icon is keyed by.
    #[track_caller]
    pub(crate) fn value(&self, value: impl Serialize) -> Value {
        serde_json::to_value(value)
            .unwrap_or_else(|error| panic!("a value of the `{}` column must serialize to JSON: {error}", self.name))
    }

    pub(crate) fn set_label(&mut self, label: String) {
        self.label = Some(label);
    }

    pub(crate) fn set_sortable(&mut self) {
        self.sortable = true;
    }

    pub(crate) fn set_searchable(&mut self) {
        self.searchable = true;
    }

    pub(crate) fn set_toggleable(&mut self) {
        self.toggleable = true;
    }
}

/// Gives a column type the modifiers every column has, and makes it a [`TableColumn`](super::TableColumn).
/// The type must be `$ty<M, V>`, where `V` is the column's value type, with a `column: Column` member
/// and a `to_builtin` method that returns its typed schema, such as `schema::TextColumn`.
macro_rules! column {
    ($ty:ident) => {
        impl<M, V> $ty<M, V> {
            /// Sets the header. It defaults to the column's name, as in "Created at".
            pub fn label(mut self, label: impl Into<String>) -> Self {
                self.column.set_label(label.into());
                self
            }

            /// Lets users sort the table by this column.
            pub fn sortable(mut self) -> Self {
                self.column.set_sortable();
                self
            }

            /// Lets users hide this column.
            pub fn toggleable(mut self) -> Self {
                self.column.set_toggleable();
                self
            }
        }

        impl<M: 'static, V: 'static> $crate::table::TableColumn<M> for $ty<M, V> {
            fn to_schema(&self) -> $crate::schema::Column {
                self.to_builtin().into()
            }

            fn column(&self) -> &$crate::table::Column {
                &self.column
            }
        }
    };
}

pub(crate) use column;
