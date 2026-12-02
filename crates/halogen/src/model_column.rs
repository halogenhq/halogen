//! The bridge between builders and typed model columns.
//!
//! `halogen` builds without a database driver, so it can't name `laravel::model::Column`. The host
//! implements [`ModelColumn`] for its models' columns with one [`columns!`](crate::columns) line per
//! model, and fields such as `TextInput::new(Post::title)` bound the column's value type.

use std::any::TypeId;

use laravel::hash::PasswordHash;
use laravel::time::{Timestamp, civil};
use sqlx::types::Json;

/// A typed column of the model `M`, such as `Post::title`.
pub trait ModelColumn<M> {
    /// The column's Rust type, for example `String` or `Option<Timestamp>`.
    type Value;

    /// The column's name, without the table.
    fn name(&self) -> &'static str;
}

/// Binds the typed columns of one or more models to Halogen's builders. Write it next to the model:
///
/// ```ignore
/// #[model]
/// pub struct Post { /* .. */ }
///
/// halogen::columns!(Post);
/// ```
#[macro_export]
macro_rules! columns {
    ($($model:ty),+ $(,)?) => {
        $(
            impl<T: 'static> $crate::ModelColumn<$model> for ::laravel::model::Column<$model, T> {
                type Value = T;

                fn name(&self) -> &'static str {
                    ::laravel::model::Column::name(self)
                }
            }
        )+
    };
}

/// A column type that `TextInput` can edit: text, a password hash or a number, or an `Option` of
/// text or a number. The trait is sealed: Halogen knows how each one is typed, checked and written.
#[diagnostic::on_unimplemented(
    message = "a text input can't edit a column of type `{Self}`",
    label = "this column isn't text or a number",
    note = "`TextInput` takes a `String`, `PasswordHash`, `i16`, `i32`, `i64`, `f32` or `f64` column, or an `Option` of text or a number; use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`"
)]
pub trait TextInputValue: sealed::Sealed {
    /// Whether the column takes `null`, which an empty input then writes.
    const NULLABLE: bool;

    /// Whether the column holds a number, which the input asks for as one.
    const NUMBER: bool;

    /// Whether the column holds whole numbers only.
    const INTEGER: bool;

    /// Whether the column holds a password hash, which the input masks and never fills.
    const PASSWORD: bool;
}

mod sealed {
    pub trait Sealed {}
}

macro_rules! text_input_value {
    ($($ty:ty => $nullable:literal, $number:literal, $integer:literal, $password:literal;)*) => {
        $(
            impl sealed::Sealed for $ty {}

            impl TextInputValue for $ty {
                const NULLABLE: bool = $nullable;
                const NUMBER: bool = $number;
                const INTEGER: bool = $integer;
                const PASSWORD: bool = $password;
            }
        )*
    };
}

text_input_value! {
    String => false, false, false, false;
    Option<String> => true, false, false, false;
    PasswordHash => false, false, false, true;
    i16 => false, true, true, false;
    i32 => false, true, true, false;
    i64 => false, true, true, false;
    f32 => false, true, false, false;
    f64 => false, true, false, false;
    Option<i16> => true, true, true, false;
    Option<i32> => true, true, true, false;
    Option<i64> => true, true, true, false;
    Option<f32> => true, true, false, false;
    Option<f64> => true, true, false, false;
}

/// A column type that text fields can edit, and that text modifiers such as `max_length` and
/// `email` apply to. A `PasswordHash` is edited as a password: the form sends the plaintext, and the
/// model's setter hashes it.
#[diagnostic::on_unimplemented(
    message = "a text field can't edit a column of type `{Self}`",
    label = "this column isn't text",
    note = "text fields and modifiers take a `String`, `Option<String>` or `PasswordHash` column; use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`"
)]
pub trait Text {
    /// Whether the column takes `null`, which an empty input then writes.
    const NULLABLE: bool;
}

impl Text for String {
    const NULLABLE: bool = false;
}

impl Text for Option<String> {
    const NULLABLE: bool = true;
}

impl Text for PasswordHash {
    const NULLABLE: bool = false;
}

/// A column type that a search can look in: a table's searchable column, or the title of a
/// relationship select. The search matches with `LIKE`, which a database only runs on text.
#[diagnostic::on_unimplemented(
    message = "a search can't look in a column of type `{Self}`",
    label = "this column isn't text",
    note = "search matches text with `LIKE`, so only `String` and `Option<String>` columns are searchable"
)]
pub trait Searchable {}

impl Searchable for String {}
impl Searchable for Option<String> {}

/// A column type that `Toggle`, `Checkbox`, `Radio::boolean` and `IconColumn::boolean` can show.
#[diagnostic::on_unimplemented(
    message = "a boolean component can't show a column of type `{Self}`",
    label = "this column isn't `bool`",
    note = "`Toggle`, `Checkbox`, `Radio::boolean` and `IconColumn::boolean` take a `bool` column"
)]
pub trait Boolean {}

impl Boolean for bool {}

/// A column type that `DateTimePicker` and `TextColumn::date_time` can show: an instant, or a calendar
/// date.
#[diagnostic::on_unimplemented(
    message = "a date component can't show a column of type `{Self}`",
    label = "this column isn't a `Timestamp` or a `Date`",
    note = "date components take a `Timestamp` or `civil::Date` column, or an `Option` of one"
)]
pub trait DateTime {
    /// Whether the column takes `null`.
    const NULLABLE: bool;

    /// Whether the column holds a calendar date, which has no time of day and no time zone.
    const WITHOUT_TIME: bool;
}

impl DateTime for Timestamp {
    const NULLABLE: bool = false;
    const WITHOUT_TIME: bool = false;
}

impl DateTime for civil::Date {
    const NULLABLE: bool = false;
    const WITHOUT_TIME: bool = true;
}

impl<T: DateTime> DateTime for Option<T> {
    const NULLABLE: bool = true;
    const WITHOUT_TIME: bool = T::WITHOUT_TIME;
}

/// A number column, an integer or a float or an `Option` of one, which number modifiers such as
/// `TextInput::min_value` apply to.
#[diagnostic::on_unimplemented(
    message = "a number modifier can't apply to a column of type `{Self}`",
    label = "this column isn't a number",
    note = "`min_value`, `max_value` and `step` take an `i16`, `i32`, `i64`, `f32` or `f64` column, or an `Option` of one; `numeric()` and `integer()` check that text reads as a number"
)]
pub trait Numeric {
    /// The column's number type, without its `Option`, which bounds and defaults are written in.
    type Number: Copy + Into<laravel::validation::Number> + Into<serde_json::Value> + 'static;
}

macro_rules! numeric {
    ($($ty:ty),*) => {
        $(impl Numeric for $ty {
            type Number = $ty;
        })*
    };
}

numeric!(i16, i32, i64, f32, f64);

impl<T: Numeric> Numeric for Option<T> {
    type Number = T::Number;
}

/// A column type that `ImageColumn` can show: an image's URL, a JSON array of them, or an `Option`
/// of either.
#[diagnostic::on_unimplemented(
    message = "an image column can't show a column of type `{Self}`",
    label = "this column doesn't hold image URLs",
    note = "`ImageColumn` takes a `String` or `Json<Vec<String>>` column of URLs, or an `Option` of one"
)]
pub trait ImageUrl {}

impl ImageUrl for String {}
impl ImageUrl for Option<String> {}
impl ImageUrl for Json<Vec<String>> {}
impl ImageUrl for Option<Json<Vec<String>>> {}

/// A column type that `TernaryFilter` can split three ways: a `bool` or `Option<bool>` on its value,
/// or any other nullable column, whose "true" means "not null".
#[diagnostic::on_unimplemented(
    message = "a ternary filter can't split a column of type `{Self}`",
    label = "this column is neither `bool` nor an `Option`",
    note = "`TernaryFilter` takes a `bool` column, or an `Option<_>` column to filter on null"
)]
pub trait Ternary {
    /// Whether "true" means "not null" rather than the value `true`.
    fn should_check_null() -> bool;
}

impl Ternary for bool {
    fn should_check_null() -> bool {
        false
    }
}

impl<T: 'static> Ternary for Option<T> {
    // A nullable `bool` is split on its value, so that "false" finds `false` rather than null.
    // Without specialization, `TypeId` is what tells it apart from other `Option`s.
    fn should_check_null() -> bool {
        TypeId::of::<T>() != TypeId::of::<bool>()
    }
}

/// "created_at" becomes "Created at", as Filament derives labels.
pub(crate) fn label_for(name: &str) -> String {
    let words = name.replace('_', " ");
    let mut chars = words.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// A stand-in model for unit tests, since `halogen` can't use `#[model]`.
#[cfg(test)]
pub(crate) mod fixtures {
    use std::marker::PhantomData;

    use laravel::hash::PasswordHash;
    use laravel::time::{Timestamp, civil};
    use sqlx::types::Json;

    use super::ModelColumn;

    pub struct Post;

    pub struct Column<T>(&'static str, PhantomData<T>);

    impl<T> ModelColumn<Post> for Column<T> {
        type Value = T;

        fn name(&self) -> &'static str {
            self.0
        }
    }

    impl Post {
        pub const ID: Column<i64> = Column("id", PhantomData);
        pub const TITLE: Column<String> = Column("title", PhantomData);
        pub const VIEWS: Column<i32> = Column("views", PhantomData);
        pub const RATING: Column<Option<f64>> = Column("rating", PhantomData);
        pub const BODY: Column<Option<String>> = Column("body", PhantomData);
        pub const SECRET: Column<PasswordHash> = Column("secret", PhantomData);
        pub const PUBLISHED: Column<bool> = Column("published", PhantomData);
        pub const FEATURED: Column<Option<bool>> = Column("featured", PhantomData);
        pub const PUBLISHED_AT: Column<Option<Timestamp>> = Column("published_at", PhantomData);
        pub const CREATED_AT: Column<Timestamp> = Column("created_at", PhantomData);
        pub const EXPIRES_ON: Column<Option<civil::Date>> = Column("expires_on", PhantomData);
        pub const TAGS: Column<Json<Vec<String>>> = Column("tags", PhantomData);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_come_from_column_names() {
        assert_eq!(label_for("created_at"), "Created at");
        assert_eq!(label_for("email"), "Email");
        assert_eq!(label_for(""), "");
    }
}
