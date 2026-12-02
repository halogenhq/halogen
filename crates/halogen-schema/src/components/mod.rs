//! The components Halogen ships, one module per component. A module holds the component's typed
//! props and their tests, and calls `builtin!` to convert them into a [`BuiltinComponent`] and a
//! [`Component`].

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(test)]
use ts_rs::TS;

use crate::Component;
#[cfg(doc)]
use crate::Form;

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

mod checkbox;
mod date_picker;
mod date_time_picker;
mod field;
mod grid;
mod hidden;
mod number_input;
mod panel_user;
mod password;
mod placeholder;
mod radio;
mod section;
mod select;
mod text_input;
mod textarea;
mod toggle;

pub use checkbox::Checkbox;
pub use date_picker::DatePicker;
pub use date_time_picker::DateTimePicker;
pub use field::{ColumnSpan, FieldBase};
pub use grid::Grid;
pub use hidden::Hidden;
pub use number_input::NumberInput;
pub use panel_user::PanelUser;
pub use password::Password;
pub use placeholder::Placeholder;
pub use radio::Radio;
pub use section::Section;
pub use select::{Relationship, Select, SelectOption};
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

pub(crate) fn is_false(value: &bool) -> bool {
    !value
}
