use std::any::type_name;
use std::fmt;
use std::marker::PhantomData;

use laravel::db::{self, Expr};
use laravel::model::Column;
use schemars::Schema;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::conditions::untyped;
use crate::form::FormValue;
use crate::model_database::is_null;

pub(super) type Literal = fn(Value) -> Option<Expr>;

/// The name of a column, with the JSON Schema of what its type holds.
pub type DescribedAs = (&'static str, fn() -> Schema);

/// A column of a model, with what its type decides: how a filter's value and a search's term bind.
pub struct ColumnFact {
    name: &'static str,
    pub(super) is_nullable: bool,
    pub(super) literal: Literal,
    pub(super) search: Searched,
    pub(super) json_schema: Option<fn() -> Schema>,
}

impl ColumnFact {
    /// The column `name`, whose type gave the rest through [`ColumnType`].
    pub fn new(name: &'static str, is_nullable: bool, literal: fn(Value) -> Option<Expr>, search: Searched) -> Self {
        Self {
            name,
            is_nullable,
            literal,
            search,
            json_schema: None,
        }
    }

    /// With the JSON Schema of its type, which [`Named`] reads.
    #[must_use]
    pub fn described(mut self, described: Option<DescribedAs>) -> Self {
        self.json_schema = described.map(|(_, schema)| schema);
        self
    }

    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    pub(super) fn is_text(&self) -> bool {
        matches!(self.search, Searched::Text)
    }
}

impl fmt::Debug for ColumnFact {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("ColumnFact").field(&self.name).finish()
    }
}

/// How a search's term matches a column.
#[derive(Clone, Copy)]
pub enum Searched {
    /// By the text that it contains.
    Text,
    /// By the value that the term decodes as, if it does.
    Value(fn(&str) -> Option<Expr>),
    /// Never.
    Nothing,
}

impl fmt::Debug for Searched {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Text => "Text",
            Self::Value(_) => "Value",
            Self::Nothing => "Nothing",
        })
    }
}

/// The type of a column. The macro reads a [`ColumnFact`] off it with the traits below in scope,
/// where the most references pick the most specific impl that applies.
pub struct ColumnType<T>(PhantomData<fn() -> T>);

impl<T> ColumnType<T> {
    /// The type of `column`.
    pub fn of<M>(_column: &Column<M, T>) -> Self {
        Self(PhantomData)
    }
}

impl<T> fmt::Debug for ColumnType<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("ColumnType").field(&type_name::<T>()).finish()
    }
}

/// Of an `Option`.
pub trait NullableColumn {
    /// `true`.
    fn is_nullable(&self) -> bool {
        true
    }
}

impl<T> NullableColumn for &ColumnType<Option<T>> {}

/// Of any other type.
pub trait RequiredColumn {
    /// `false`.
    fn is_nullable(&self) -> bool {
        false
    }
}

impl<T> RequiredColumn for ColumnType<T> {}

/// Of a type that decodes from JSON and binds.
pub trait TypedColumn {
    /// Decodes a value as the type and binds it, unless it is `null`.
    fn literal(&self) -> fn(Value) -> Option<Expr>;
}

impl<T: DeserializeOwned + Into<db::Value<'static>>> TypedColumn for &ColumnType<T> {
    fn literal(&self) -> fn(Value) -> Option<Expr> {
        typed_literal::<T>
    }
}

/// Of any other type.
pub trait UntypedColumn {
    /// Binds a boolean, a text or a number as it is.
    fn literal(&self) -> fn(Value) -> Option<Expr> {
        untyped
    }
}

impl<T> UntypedColumn for ColumnType<T> {}

/// Of a text column.
pub trait TextColumnType {
    /// Searched by the text that it contains.
    fn search(&self) -> Searched {
        Searched::Text
    }
}

impl TextColumnType for &&ColumnType<String> {}

impl TextColumnType for &&ColumnType<Option<String>> {}

/// Of a column of another type that decodes from JSON and binds.
pub trait ValueColumnType {
    /// Searched by the value that the term decodes as.
    fn search(&self) -> Searched;
}

impl<T: DeserializeOwned + Into<db::Value<'static>>> ValueColumnType for &ColumnType<T> {
    fn search(&self) -> Searched {
        Searched::Value(searched_value::<T>)
    }
}

/// Of a column of any other type.
pub trait UnsearchedColumnType {
    /// Never searched.
    fn search(&self) -> Searched {
        Searched::Nothing
    }
}

impl<T> UnsearchedColumnType for ColumnType<T> {}

/// What a declaration names, as `Post::title` in `TextColumn::new(Post::title)`. The macro reads the
/// JSON Schema of a column's type off it, as it reads a [`ColumnFact`] off a [`ColumnType`].
pub struct Named<'a, C>(&'a C);

impl<'a, C> Named<'a, C> {
    /// `named`, a column or anything else.
    pub fn new(named: &'a C) -> Self {
        Self(named)
    }
}

impl<C> fmt::Debug for Named<'_, C> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Named").field(&type_name::<C>()).finish()
    }
}

/// Of a column whose type a form's field holds.
pub trait DescribedColumn {
    /// The column's name, with the JSON Schema of its type.
    fn described(&self) -> Option<DescribedAs>;
}

impl<M, T: FormValue> DescribedColumn for &Named<'_, Column<M, T>> {
    fn described(&self) -> Option<DescribedAs> {
        Some((self.0.name(), T::json_schema))
    }
}

/// Of anything else.
pub trait UndescribedColumn {
    /// `None`.
    fn described(&self) -> Option<DescribedAs> {
        None
    }
}

impl<C> UndescribedColumn for Named<'_, C> {}

fn typed_literal<T: DeserializeOwned + Into<db::Value<'static>>>(value: Value) -> Option<Expr> {
    bound(serde_json::from_value::<T>(value).ok()?)
}

// A number or a key decodes from the term as JSON, and an enum or a UUID as a string. A term that decodes as `null`
// matches nothing, rather than the rows without a value.
fn searched_value<T: DeserializeOwned + Into<db::Value<'static>>>(term: &str) -> Option<Expr> {
    let value = serde_json::from_value::<T>(Value::String(term.to_owned()))
        .or_else(|_| serde_json::from_str(term))
        .ok()?;
    bound(value)
}

fn bound(value: impl Into<db::Value<'static>>) -> Option<Expr> {
    let value = value.into();
    (!is_null(&value)).then(|| db::expr(value))
}
