use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::i18n::Label;
use crate::model_column::label_for;
use crate::schema;

/// What every table filter shares: the `filter[name]` key it reads, the column it constrains, and
/// its label.
#[derive(Debug, Clone)]
pub struct Filter {
    name: &'static str,
    column: Option<&'static str>,
    label: Option<Label>,
    props: Map<String, Value>,
}

impl Filter {
    pub(crate) fn new(column: &'static str) -> Self {
        Self {
            column: Some(column),
            ..Self::query(column)
        }
    }

    /// A filter on no column, which the resource's `#[filter(name)]` method applies.
    pub(crate) fn query(name: &'static str) -> Self {
        Self {
            name,
            column: None,
            label: None,
            props: Map::new(),
        }
    }

    /// The key the filter reads from the query string, as in `filter[name]=value`.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The model column the filter constrains, or `None` for a [`QueryFilter`](super::QueryFilter),
    /// whose method constrains the query as it likes.
    pub fn column(&self) -> Option<&'static str> {
        self.column
    }

    /// The filter's label, which defaults to its name in sentence case.
    pub fn label(&self) -> String {
        self.label.as_ref().map_or_else(|| label_for(self.name), Label::text)
    }

    /// Sets a prop only this filter type knows about.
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

    pub(crate) fn set_label(&mut self, label: Label) {
        self.label = Some(label);
    }
}

/// The most values that one filter takes from a repeated `filter[name][]`. The query string's
/// further values are ignored, so that it can't expand into an unbounded list.
pub const MAX_FILTER_VALUES: usize = 1000;

/// A filter's value in the query string: `filter[name]=value` holds one, and a repeated
/// `filter[name][]=value` a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FilterValue {
    /// One value, from `filter[name]=value`.
    One(String),
    /// A list of values, from a repeated `filter[name][]=value`.
    Many(Vec<String>),
}

impl FilterValue {
    /// The value, unless it is a list.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::One(value) => Some(value),
            Self::Many(_) => None,
        }
    }

    /// The values: the one value, or the list.
    pub fn values(&self) -> &[String] {
        match self {
            Self::One(value) => std::slice::from_ref(value),
            Self::Many(values) => values,
        }
    }

    /// Whether the value turns a checkbox or a toggle on: `1` or `true`.
    pub fn is_on(&self) -> bool {
        matches!(self.as_str(), Some("1" | "true"))
    }
}

impl From<&str> for FilterValue {
    fn from(value: &str) -> Self {
        Self::One(value.to_owned())
    }
}

impl<const N: usize> From<[&str; N]> for FilterValue {
    fn from(values: [&str; N]) -> Self {
        Self::Many(values.map(str::to_owned).to_vec())
    }
}

/// What a filter's value asks of the list query. The host turns it into a database condition,
/// because `halogen` builds without a database driver.
#[derive(Debug, Clone, PartialEq)]
pub enum Constraint {
    /// The column is null.
    IsNull(&'static str),
    /// The column isn't null.
    IsNotNull(&'static str),
    /// The column equals the value.
    Equals(&'static str, Value),
    /// The column holds one of the values.
    In(&'static str, Vec<Value>),
    /// The column is greater than the value.
    Gt(&'static str, Value),
    /// The column is greater than or equal to the value.
    Gte(&'static str, Value),
    /// The column is less than the value.
    Lt(&'static str, Value),
    /// The column is less than or equal to the value.
    Lte(&'static str, Value),
    /// The column lies between the two values, inclusive.
    Between(&'static str, Value, Value),
    /// The relation of this name relates a record whose key is one of the values.
    Related(&'static str, Vec<Value>),
    /// The relation of this name relates no record.
    Unrelated(&'static str),
    /// The resource's `#[filter(name)]` method constrains the query, given the filter's value.
    Query(&'static str, FilterValue),
    /// The resource's `#[tab(name)]` method constrains the query of the open tab.
    TabQuery(&'static str),
    /// The resource's `#[ternary(name)]` method constrains the query, given the ternary filter's
    /// choice: yes, no, or either when the filter is blank.
    TernaryQuery(&'static str, Option<bool>),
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

            /// Sets the label, as words or a key of the application's
            /// [`Catalog`]($crate::i18n::Catalog). It defaults to the filter's name, as in "Email verified at".
            pub fn label(mut self, label: impl Into<$crate::i18n::Label>) -> Self {
                self.filter.set_label(label.into());
                self
            }
        }
    };
}

pub(crate) use filter;

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_value_is_one_or_a_list() {
        let one = FilterValue::from("1");
        assert_eq!(one.as_str(), Some("1"));
        assert_eq!(one.values(), ["1"]);
        assert!(one.is_on() && FilterValue::from("true").is_on());
        assert_eq!(serde_json::to_value(&one).unwrap(), json!("1"));

        let many = FilterValue::from(["draft", "published"]);
        assert_eq!(many.as_str(), None);
        assert_eq!(many.values(), ["draft", "published"]);
        assert!(!many.is_on() && !FilterValue::from("0").is_on() && !FilterValue::from(["1"]).is_on());
        assert_eq!(serde_json::to_value(&many).unwrap(), json!(["draft", "published"]));
    }
}
