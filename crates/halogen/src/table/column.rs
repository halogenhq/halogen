use serde_json::{Map, Value};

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
    props: Map<String, Value>,
}

impl Column {
    pub(crate) fn new(name: &'static str) -> Self {
        Self {
            name,
            label: None,
            sortable: false,
            searchable: false,
            toggleable: false,
            props: Map::new(),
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

    pub fn is_toggleable(&self) -> bool {
        self.toggleable
    }

    /// Sets a prop only this column type knows about.
    #[allow(dead_code, reason = "for column types with props of their own")]
    pub(crate) fn prop(&mut self, key: &str, value: impl Into<Value>) {
        self.props.insert(key.to_owned(), value.into());
    }

    pub(crate) fn to_schema(&self, component: &str) -> schema::Column {
        schema::Column {
            component: component.into(),
            name: self.name.into(),
            label: self.label(),
            sortable: self.sortable,
            searchable: self.searchable,
            toggleable: self.toggleable,
            props: self.props.clone(),
        }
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
/// The type must be `$ty<M>` with a `column: Column` member, or `$ty<M, V>` when it records the column's
/// value type `V`, as `column!(TextColumn<V>, ..)` declares. Only such a type can offer `searchable`,
/// which needs `V: Searchable`.
macro_rules! column {
    ($ty:ident $(<$value:ident>)?, $component:literal) => {
        impl<M $(, $value)?> $ty<M $(, $value)?> {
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

        impl<M: 'static $(, $value: 'static)?> $crate::table::TableColumn<M> for $ty<M $(, $value)?> {
            fn to_schema(&self) -> $crate::schema::Column {
                self.column.to_schema($component)
            }

            fn column(&self) -> &$crate::table::Column {
                &self.column
            }
        }
    };
}

pub(crate) use column;
