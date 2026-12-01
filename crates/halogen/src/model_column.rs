//! The bridge between builders and typed model columns.
//!
//! `halogen` builds without a database driver, so it can't name `laravel::model::Column`. The host
//! implements [`ModelColumn`] for its models' columns with one [`columns!`](crate::columns) line per
//! model, and fields such as `TextInput::make(Post::title)` bound the column's value type.

use laravel::hash::PasswordHash;
use laravel::time::Timestamp;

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

/// A column type that text fields such as `TextInput` and `Textarea` can edit. A `PasswordHash` is
/// edited as a password: the form sends the plaintext, and the model's setter hashes it.
#[diagnostic::on_unimplemented(
    message = "a text field can't edit a column of type `{Self}`",
    label = "this column isn't text",
    note = "text fields take a `String`, `Option<String>` or `PasswordHash` column; use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`"
)]
pub trait Text {}

impl Text for String {}
impl Text for Option<String> {}
impl Text for PasswordHash {}

/// A column type that `Toggle` and `BooleanColumn` can show.
#[diagnostic::on_unimplemented(
    message = "a boolean component can't show a column of type `{Self}`",
    label = "this column isn't `bool`",
    note = "`Toggle` and `BooleanColumn` take a `bool` column"
)]
pub trait Boolean {}

impl Boolean for bool {}

/// A column type that `DateTimePicker` and `DateColumn` can show.
#[diagnostic::on_unimplemented(
    message = "a date component can't show a column of type `{Self}`",
    label = "this column isn't a `Timestamp`",
    note = "date components take a `Timestamp` or `Option<Timestamp>` column"
)]
pub trait DateTime {}

impl DateTime for Timestamp {}
impl DateTime for Option<Timestamp> {}

/// A column type that `TernaryFilter` can split three ways: a `bool`, or any nullable column, whose
/// "true" means "not null".
#[diagnostic::on_unimplemented(
    message = "a ternary filter can't split a column of type `{Self}`",
    label = "this column is neither `bool` nor an `Option`",
    note = "`TernaryFilter` takes a `bool` column, or an `Option<_>` column to filter on null"
)]
pub trait Ternary {
    const NULLABLE: bool;
}

impl Ternary for bool {
    const NULLABLE: bool = false;
}

impl<T> Ternary for Option<T> {
    const NULLABLE: bool = true;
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
    use laravel::time::Timestamp;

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
        pub const BODY: Column<Option<String>> = Column("body", PhantomData);
        pub const SECRET: Column<PasswordHash> = Column("secret", PhantomData);
        pub const PUBLISHED: Column<bool> = Column("published", PhantomData);
        pub const PUBLISHED_AT: Column<Option<Timestamp>> = Column("published_at", PhantomData);
        pub const CREATED_AT: Column<Timestamp> = Column("created_at", PhantomData);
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
