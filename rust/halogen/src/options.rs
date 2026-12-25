use laravel::db::Json;
use schemars::Schema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::form::FormValue;
use crate::i18n::Label;
use crate::schema::{Color, Icon};

/// A value with a label, such as an enum's variant that shows as words. `#[derive(HasLabel)]` labels
/// each variant of a unit-only enum by its name, as "In review" for `InReview`, or by its
/// `#[label("..")]`, and turns each value into its [`Label`], which a setter of
/// shown words takes, as a navigation group does.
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
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no label",
    label = "derive `halogen::HasLabel` for it",
    note = "add `#[derive(halogen::HasLabel)]` to `{Self}`, and `#[label(\"..\")]` to a variant to word it yourself"
)]
pub trait HasLabel {
    /// What shows for the value, whose [`text`](Label::text) reads in the
    /// request's locale.
    fn label(&self) -> Label;
}

/// A reference labels as its value does.
impl<T: HasLabel + ?Sized> HasLabel for &T {
    fn label(&self) -> Label {
        (**self).label()
    }
}

/// A type whose every value is an option, such as each variant of an enum, which
/// `#[derive(HasOptions)]` lists in their order. A select, a radio or a checkbox list on a column of
/// the type offers them with `enum_options()`, a badge or an icon shows their labels with
/// `enum_labels()`, and a form writes the column from the option's serde name.
pub trait HasOptions: HasLabel + Clone + Sized + 'static {
    /// Every value of the type, in the order the inputs show them.
    const VALUES: &'static [Self];

    /// Each value with its label, as `options(..)` and `TextColumn::labels` take them.
    fn options() -> Vec<(Self, Label)> {
        Self::VALUES
            .iter()
            .map(|value| (value.clone(), value.label()))
            .collect()
    }
}

/// A value with a color, such as an enum's variant that shows as a colored badge. `#[derive(HasColor)]`
/// colors each variant of a unit-only enum by its `#[color(..)]`, a [`Color`] variant:
///
/// ```ignore
/// #[derive(Clone, Copy, Serialize, Deserialize, Enum, HasLabel, HasColor, HasIcon, HasOptions)]
/// #[serde(rename_all = "snake_case")]
/// pub enum Stage {
///     #[color(Gray)]
///     #[icon(Lightbulb)]
///     Pitch,
///     #[color(Success)]
///     #[icon(CircleCheck)]
///     Ready,
/// }
///
/// TextColumn::new(Post::stage).badge().enum_labels().enum_colors()
/// ToggleButtons::new(Post::stage).enum_options().enum_colors().enum_icons()
/// ```
///
/// Rust has no specialization that would let a builder find out on its own whether a column's type
/// has colors, so a badge, an icon or a toggle button takes them with
/// [`enum_colors`](crate::table::TextColumn::enum_colors).
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no colors",
    label = "derive `halogen::HasColor` for it",
    note = "add `#[derive(halogen::HasColor)]` to `{Self}` and `#[color(..)]` to each variant, such as \
            `#[color(Success)]`"
)]
pub trait HasColor {
    /// The value's color.
    fn color(&self) -> Color;

    /// Each value with its color, in the order of [`HasOptions::VALUES`], as `colors(..)` takes them.
    fn colors() -> Vec<(Self, Color)>
    where
        Self: HasOptions,
    {
        Self::VALUES
            .iter()
            .map(|value| (value.clone(), value.color()))
            .collect()
    }
}

/// A value with an icon, such as an enum's variant that shows as an icon. `#[derive(HasIcon)]` gives
/// each variant of a unit-only enum its `#[icon(..)]`, an [`Icon`] variant, which
/// a column, an entry and toggle buttons take with `enum_icons()` (see [`HasColor`]).
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no icons",
    label = "derive `halogen::HasIcon` for it",
    note = "add `#[derive(halogen::HasIcon)]` to `{Self}` and `#[icon(..)]` to each variant, such as \
            `#[icon(CircleCheck)]`"
)]
pub trait HasIcon {
    /// The value's icon.
    fn icon(&self) -> Icon;

    /// Each value with its icon, in the order of [`HasOptions::VALUES`], as `icons(..)` takes them.
    fn icons() -> Vec<(Self, Icon)>
    where
        Self: HasOptions,
    {
        Self::VALUES.iter().map(|value| (value.clone(), value.icon())).collect()
    }
}

/// A value with a sentence that tells what it means, such as the text under a radio's option.
/// `#[derive(HasDescription)]` describes each variant of a unit-only enum by its
/// `#[description("..")]`, and leaves a variant without one undescribed.
pub trait HasDescription {
    /// The value's description, if it has one, whose
    /// [`text`](Label::text) reads in the request's locale.
    fn description(&self) -> Option<Label>;

    /// Each value that has a description with it, in the order of [`HasOptions::VALUES`], as
    /// [`Radio::descriptions`](crate::form::Radio::descriptions) takes them.
    fn descriptions() -> Vec<(Self, Label)>
    where
        Self: HasOptions,
    {
        Self::VALUES
            .iter()
            .filter_map(|value| Some((value.clone(), value.description()?)))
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

    /// Each value by its serde name, titled by its label.
    fn json_schema() -> Schema {
        crate::form::json_schema::one_of(
            E::options()
                .into_iter()
                .map(|(value, label)| (Self::encode(value), label.text())),
        )
    }
}

/// A column whose values, or whose list's items, are those of a type with options: `Status`,
/// `Option<Status>`, `Vec<Status>`, `Json<Vec<Status>>` or `Option<Json<Vec<Status>>>` for a
/// `Status` that implements [`HasOptions`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a column of a type with options",
    label = "`enum_options()`, `enum_labels()`, `enum_colors()` and `enum_icons()` need a column of a type that \
             implements `halogen::HasOptions`",
    note = "derive `HasLabel` and `HasOptions` on a unit-only enum, as `#[derive(halogen::HasLabel, \
            halogen::HasOptions)]`"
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

pub(crate) fn enum_options<V: EnumColumn>() -> Vec<(V::Enum, Label)> {
    V::Enum::options()
}

#[cfg(test)]
pub(crate) mod fixtures {
    use serde::{Deserialize, Serialize};

    use super::{HasColor, HasIcon, HasLabel, HasOptions};
    use crate::i18n::Label;
    use crate::schema::{Color, Icon};

    #[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Status {
        Draft,
        InReview,
        Published,
    }

    impl HasLabel for Status {
        fn label(&self) -> Label {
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

    impl HasColor for Status {
        fn color(&self) -> Color {
            match self {
                Status::Draft => Color::Gray,
                Status::InReview => Color::Warning,
                Status::Published => Color::Success,
            }
        }
    }

    impl HasIcon for Status {
        fn icon(&self) -> Icon {
            match self {
                Status::Draft => Icon::Pencil,
                Status::InReview => Icon::Eye,
                Status::Published => Icon::CircleCheck,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::fixtures::Status;
    use super::*;
    use crate::entries::{IconEntry, Infolist, TextEntry};
    use crate::form::{Form, ToggleButtons};
    use crate::model_column::fixtures::Post;
    use crate::table::{IconColumn, Table, TextColumn};

    #[test]
    fn options_are_every_value_with_its_label() {
        let options: Vec<(Status, String)> = Status::options()
            .into_iter()
            .map(|(value, label)| (value, label.text()))
            .collect();
        assert_eq!(
            options,
            [
                (Status::Draft, "Draft".to_owned()),
                (Status::InReview, "In review".to_owned()),
                (Status::Published, "Published".to_owned()),
            ]
        );
        assert_eq!(enum_options::<Option<Json<Vec<Status>>>>().len(), 3);
    }

    impl HasDescription for Status {
        fn description(&self) -> Option<Label> {
            (*self == Status::InReview).then(|| "An editor reads it.".into())
        }
    }

    #[test]
    fn colors_icons_and_descriptions_follow_the_values_order() {
        assert_eq!(
            Status::colors(),
            [
                (Status::Draft, Color::Gray),
                (Status::InReview, Color::Warning),
                (Status::Published, Color::Success),
            ]
        );
        assert_eq!(
            Status::icons().into_iter().map(|(_, icon)| icon).collect::<Vec<_>>(),
            [Icon::Pencil, Icon::Eye, Icon::CircleCheck]
        );
        let descriptions: Vec<_> = Status::descriptions()
            .into_iter()
            .map(|(status, description)| (status, description.text()))
            .collect();
        assert_eq!(descriptions, [(Status::InReview, "An editor reads it.".to_owned())]);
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

    /// A column of `V`, whose value may be one status, a missing one or a list of them.
    struct StatusColumn<V>(std::marker::PhantomData<fn() -> V>);

    impl<V> crate::ModelColumn<Post> for StatusColumn<V> {
        type Value = V;

        fn name(&self) -> &'static str {
            "status"
        }
    }

    fn column<V>() -> StatusColumn<V> {
        StatusColumn(std::marker::PhantomData)
    }

    #[test]
    fn a_column_shows_its_enums_labels_colors_and_icons() {
        let table = |columns: Table<Post>| serde_json::to_value(columns.to_schema()).unwrap();
        assert_eq!(
            table(
                Table::new().columns((
                    TextColumn::new(column::<Option<Status>>())
                        .enum_labels()
                        .enum_colors()
                        .enum_icons(),
                    IconColumn::new(column::<Status>())
                        .enum_labels()
                        .enum_colors()
                        .enum_icons(),
                ))
            ),
            table(
                Table::new().columns((
                    TextColumn::new(column::<Option<Status>>())
                        .labels(Status::options())
                        .colors(Status::colors())
                        .icons(Status::icons()),
                    IconColumn::new(column::<Status>())
                        .labels(Status::options())
                        .colors(Status::colors())
                        .icons(Status::icons()),
                ))
            )
        );
    }

    #[test]
    fn an_entry_shows_its_enums_labels_colors_and_icons() {
        let infolist = |infolist: Infolist<Post>| serde_json::to_value(infolist.to_schema()).unwrap();
        assert_eq!(
            infolist(
                Infolist::new().components((
                    TextEntry::new(column::<Json<Vec<Status>>>())
                        .enum_labels()
                        .enum_colors()
                        .enum_icons(),
                    IconEntry::new(column::<Option<Status>>())
                        .enum_labels()
                        .enum_colors()
                        .enum_icons(),
                ))
            ),
            infolist(
                Infolist::new().components((
                    TextEntry::new(column::<Json<Vec<Status>>>())
                        .labels(Status::options())
                        .colors(Status::colors())
                        .icons(Status::icons()),
                    IconEntry::new(column::<Option<Status>>())
                        .labels(Status::options())
                        .colors(Status::colors())
                        .icons(Status::icons()),
                ))
            )
        );
    }

    #[test]
    fn toggle_buttons_show_their_enums_colors_and_icons() {
        let form = |form: Form<Post>| serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(
            form(
                Form::new().components([ToggleButtons::new(column::<Status>())
                    .enum_options()
                    .enum_colors()
                    .enum_icons()])
            ),
            form(
                Form::new().components([ToggleButtons::new(column::<Status>())
                    .options(Status::options())
                    .colors(Status::colors())
                    .icons(Status::icons())])
            )
        );
    }
}
