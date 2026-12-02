//! The components Halogen ships, one module per component. A module holds the component's typed
//! props and their tests, and calls `builtin!` to convert them into a [`BuiltinComponent`] and a
//! [`Component`], or `builtin_column!` to convert a column into a [`BuiltinColumn`] and a [`Column`].

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

#[cfg(doc)]
use crate::Form;
use crate::{Column, Component};

macro_rules! builtin {
    ($ty:ident) => {
        impl From<$ty> for $crate::BuiltinComponent {
            fn from(component: $ty) -> Self {
                Self::$ty(component)
            }
        }

        impl From<$ty> for $crate::Component {
            fn from(component: $ty) -> Self {
                $crate::BuiltinComponent::$ty(component).into()
            }
        }
    };
}

macro_rules! builtin_column {
    ($ty:ident) => {
        impl From<$ty> for $crate::BuiltinColumn {
            fn from(column: $ty) -> Self {
                Self::$ty(column)
            }
        }

        impl From<$ty> for $crate::Column {
            fn from(column: $ty) -> Self {
                $crate::BuiltinColumn::$ty(column).into()
            }
        }
    };
}

mod checkbox;
mod column;
mod date_picker;
mod date_time_picker;
mod field;
mod grid;
mod hidden;
mod icon_column;
mod number_input;
mod panel_user;
mod password;
mod placeholder;
mod radio;
mod section;
mod select;
mod text_column;
mod text_input;
mod textarea;
mod toggle;

pub use checkbox::Checkbox;
pub use column::{ColumnBase, ValueColor};
pub use date_picker::DatePicker;
pub use date_time_picker::DateTimePicker;
pub use field::{ColumnSpan, FieldBase};
pub use grid::Grid;
pub use hidden::Hidden;
pub use icon_column::{IconColumn, ValueIcon};
pub use number_input::NumberInput;
pub use panel_user::PanelUser;
pub use password::Password;
pub use placeholder::Placeholder;
pub use radio::Radio;
pub use section::Section;
pub use select::{Relationship, Select, SelectOption};
pub use text_column::{DateFormat, TextColumn};
pub use text_input::{InputMode, TextInput, TextInputType};
pub use textarea::Textarea;
pub use toggle::Toggle;

#[cfg(test)]
pub(crate) use field::field;

/// A component that Halogen ships, with typed props. It converts into the open [`Component`] that a
/// [`Form`] carries, and the renderer tells built-ins apart by their `component`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(tag = "component")]
pub enum BuiltinComponent {
    TextInput(TextInput),
    Textarea(Textarea),
    Select(Select),
    Toggle(Toggle),
    DateTimePicker(DateTimePicker),
    NumberInput(NumberInput),
    Checkbox(Checkbox),
    Radio(Radio),
    DatePicker(DatePicker),
    Password(Password),
    Hidden(Hidden),
    Placeholder(Placeholder),
    Section(Section),
    Grid(Grid),
}

impl From<BuiltinComponent> for Component {
    fn from(builtin: BuiltinComponent) -> Self {
        let Ok(Value::Object(mut props)) = serde_json::to_value(builtin) else {
            unreachable!("a built-in serializes to an object with string keys");
        };
        let Some(Value::String(component)) = props.remove("component") else {
            unreachable!("a built-in is tagged with its component");
        };
        Component { component, props }
    }
}

/// A column that Halogen ships, with typed props. It converts into the open [`Column`] that a table
/// carries, and the renderer tells built-ins apart by their `component`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(tag = "component")]
pub enum BuiltinColumn {
    TextColumn(TextColumn),
    IconColumn(IconColumn),
}

impl From<BuiltinColumn> for Column {
    fn from(builtin: BuiltinColumn) -> Self {
        let Ok(column) = serde_json::to_value(builtin).and_then(serde_json::from_value) else {
            unreachable!("a built-in column serializes to an object with its component and base props");
        };
        column
    }
}

pub(crate) fn is_false(value: &bool) -> bool {
    !value
}
