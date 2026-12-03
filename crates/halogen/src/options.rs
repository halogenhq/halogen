//! Types whose values are a fixed set of choices, such as an enum's variants, which the choice
//! inputs offer with `enum_options()` and a column labels with `labels(Status::options())`, as
//! Filament's `HasLabel` enums do.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use sqlx::types::Json;

use crate::form::FormValue;

/// A value with a label, such as an enum's variant that shows as words. `#[derive(HasLabel)]` labels
/// each variant of a unit-only enum by its name, as "In review" for `InReview`, or by its
/// `#[label("..")]`.
///
/// ```ignore
/// #[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum, HasLabel, HasOptions)]
/// #[serde(rename_all = "snake_case")]
/// pub enum Status {
///     Draft,
///     #[label("In review")]
///     Review,
///     Published,
/// }
/// ```
pub trait HasLabel {
    /// The text that shows for the value.
    fn label(&self) -> String;
}

/// A type whose every value is an option, such as each variant of an enum, which
/// `#[derive(HasOptions)]` lists in their order. A select, a radio or a checkbox list on a column of
/// the type offers them with `enum_options()`, and a form writes the column from the option's
/// serde name.
pub trait HasOptions: HasLabel + Clone + Sized + 'static {
    /// Every value of the type, in the order the inputs show them.
    const VALUES: &'static [Self];

    /// Each value with its label, as `options(..)` and `TextColumn::labels` take them.
    fn options() -> Vec<(Self, String)> {
        Self::VALUES
            .iter()
            .map(|value| (value.clone(), value.label()))
            .collect()
    }
}

/// A form writes a type with options from its serde name, which its inputs send.
impl<E: HasOptions + Serialize + DeserializeOwned + Send> FormValue for E {
    type Input = E;

    fn decode(value: Value) -> Option<E> {
        serde_json::from_value(value).ok()
    }

    #[track_caller]
    fn encode(input: E) -> Value {
        serde_json::to_value(input).expect("a value with options serializes as its serde name")
    }
}

/// A column whose values, or whose list's items, are those of a type with options: `Status`,
/// `Option<Status>`, `Vec<Status>`, `Json<Vec<Status>>` or `Option<Json<Vec<Status>>>` for a
/// `Status` that implements [`HasOptions`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a column of a type with options",
    label = "`enum_options()` needs a column of a type that implements `halogen::HasOptions`",
    note = "derive `HasLabel` and `HasOptions` on a unit-only enum, as `#[derive(halogen::HasLabel, halogen::HasOptions)]`"
)]
pub trait EnumColumn {
    /// The type whose values are the options.
    type Enum: HasOptions + Serialize;
}

impl<E: HasOptions + Serialize> EnumColumn for E {
    type Enum = E;
}

impl<E: HasOptions + Serialize> EnumColumn for Option<E> {
    type Enum = E;
}

impl<E: HasOptions + Serialize> EnumColumn for Vec<E> {
    type Enum = E;
}

impl<E: HasOptions + Serialize> EnumColumn for Json<Vec<E>> {
    type Enum = E;
}

impl<E: HasOptions + Serialize> EnumColumn for Option<Json<Vec<E>>> {
    type Enum = E;
}

/// The options of a column's type, as `(value, label)` pairs.
pub(crate) fn enum_options<V: EnumColumn>() -> Vec<(V::Enum, String)> {
    V::Enum::options()
}

#[cfg(test)]
pub(crate) mod fixtures {
    use serde::{Deserialize, Serialize};

    use super::{HasLabel, HasOptions};

    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Status {
        Draft,
        InReview,
        Published,
    }

    impl HasLabel for Status {
        fn label(&self) -> String {
            match self {
                Status::Draft => "Draft",
                Status::InReview => "In review",
                Status::Published => "Published",
            }
            .into()
        }
    }

    impl HasOptions for Status {
        const VALUES: &'static [Self] = &[Status::Draft, Status::InReview, Status::Published];
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::fixtures::Status;
    use super::*;

    #[test]
    fn options_are_every_value_with_its_label() {
        assert_eq!(
            Status::options(),
            [
                (Status::Draft, "Draft".to_owned()),
                (Status::InReview, "In review".to_owned()),
                (Status::Published, "Published".to_owned()),
            ]
        );
        assert_eq!(enum_options::<Option<Json<Vec<Status>>>>().len(), 3);
    }

    #[test]
    fn a_value_decodes_from_its_serde_name() {
        assert_eq!(Status::decode(json!("in_review")), Some(Status::InReview));
        assert_eq!(Status::decode(json!("archived")), None);
        assert_eq!(<Option<Status>>::decode(json!(null)), Some(None));
        assert_eq!(
            <Json<Vec<Status>>>::decode(json!(["draft", "published"])).map(|statuses| statuses.0),
            Some(vec![Status::Draft, Status::Published])
        );
    }
}
