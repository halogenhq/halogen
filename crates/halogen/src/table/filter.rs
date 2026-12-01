use serde_json::{Map, Value};

use crate::model_column::label_for;
use crate::schema;

/// What every table filter shares: the `filter[name]` key it reads, the column it constrains, and
/// its label.
#[derive(Debug, Clone)]
pub struct Filter {
    name: &'static str,
    column: &'static str,
    label: Option<String>,
    props: Map<String, Value>,
}

impl Filter {
    pub(crate) fn new(column: &'static str) -> Self {
        Self {
            name: column,
            column,
            label: None,
            props: Map::new(),
        }
    }

    /// The key the filter reads from the query string, as in `filter[name]=value`.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The model column the filter constrains.
    pub fn column(&self) -> &'static str {
        self.column
    }

    pub fn label(&self) -> String {
        self.label.clone().unwrap_or_else(|| label_for(self.name))
    }

    /// Sets a prop only this filter type knows about.
    #[allow(dead_code, reason = "for filter types with props of their own")]
    pub(crate) fn prop(&mut self, key: &str, value: impl Into<Value>) {
        self.props.insert(key.to_owned(), value.into());
    }

    pub(crate) fn to_schema(&self, component: &str) -> schema::Filter {
        schema::Filter {
            component: component.into(),
            name: self.name.into(),
            label: self.label(),
            props: self.props.clone(),
        }
    }

    pub(crate) fn set_name(&mut self, name: &'static str) {
        self.name = name;
    }

    pub(crate) fn set_label(&mut self, label: String) {
        self.label = Some(label);
    }
}

/// What a filter's value asks of the list query. The host turns it into a database condition,
/// because `halogen` builds without a database driver.
#[derive(Debug, Clone, PartialEq)]
pub enum Constraint {
    IsNull(&'static str),
    IsNotNull(&'static str),
    Equals(&'static str, Value),
}

/// Gives a filter type the modifiers every filter has. The type must be `$ty<M>` with a
/// `filter: Filter` member, and implement [`TableFilter`](super::TableFilter) itself.
macro_rules! filter {
    ($ty:ident) => {
        impl<M> $ty<M> {
            /// Sets the key the filter reads from the query string. It defaults to the column's name.
            pub fn name(mut self, name: &'static str) -> Self {
                self.filter.set_name(name);
                self
            }

            /// Sets the label. It defaults to the filter's name, as in "Email verified at".
            pub fn label(mut self, label: impl Into<String>) -> Self {
                self.filter.set_label(label.into());
                self
            }
        }
    };
}

pub(crate) use filter;
