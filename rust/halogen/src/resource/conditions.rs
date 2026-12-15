//! The conditions that a table's filters and constraints put on a resource's model's columns.

use std::fmt;

use laravel::db::{self, Condition, Expr};
use laravel::model::{Column, Model};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::model_database::is_null;
use crate::table::Constraint;

/// The column `name` of `M`, named with its table, as the list's joins need.
pub fn qualified<M: Model>(name: &str) -> String {
    format!("{}.{name}", M::META.table)
}

/// The column `name` of `M` in SQL, named with its table.
pub fn column<M: Model>(name: &str) -> Expr {
    db::col(qualified::<M>(name))
}

/// What a resource's table filters by: its model's columns, its values bound by the columns'
/// types, and its relations.
pub trait FilterColumns {
    /// The model's column `name`, named with its table, as the list's joins need.
    fn column(&self, name: &str) -> Expr;

    /// A filter's value bound as the type of the table's column `name`, or `None` for a value that
    /// doesn't decode as the column's type, or that is `null`.
    fn literal(&self, name: &str, value: Value) -> Option<Expr>;

    /// The condition that the relation `name` of a relationship filter relates a record whose key is
    /// one of `keys`, or `None` when no key decodes as the related model's.
    fn related(&self, name: &str, keys: &[Value]) -> Option<Condition>;

    /// The condition that the relation `name` of a relationship filter relates no record.
    fn unrelated(&self, name: &str) -> Option<Condition>;
}

/// The condition of a filter's `constraint` on `columns`, or `None` for a value that its column
/// can't take, and for a closure's, which the list applies itself. A query builder's group of rules
/// is `None` when one of its rules is.
pub fn condition(columns: &impl FilterColumns, constraint: Constraint) -> Option<Condition> {
    let literal = |name, value| columns.literal(name, value);
    let all = |constraints: Vec<Constraint>| -> Option<Vec<Condition>> {
        constraints
            .into_iter()
            .map(|constraint| condition(columns, constraint))
            .collect()
    };
    Some(match constraint {
        Constraint::IsNull(name) => columns.column(name).is_null(),
        Constraint::IsNotNull(name) => columns.column(name).is_not_null(),
        Constraint::Equals(name, value) => columns.column(name).eq(literal(name, value)?),
        Constraint::In(name, values) => columns.column(name).is_in(
            values
                .into_iter()
                .map(|value| literal(name, value))
                .collect::<Option<Vec<_>>>()?,
        ),
        Constraint::Gt(name, value) => columns.column(name).gt(literal(name, value)?),
        Constraint::Gte(name, value) => columns.column(name).ge(literal(name, value)?),
        Constraint::Lt(name, value) => columns.column(name).lt(literal(name, value)?),
        Constraint::Lte(name, value) => columns.column(name).le(literal(name, value)?),
        Constraint::Between(name, low, high) => columns.column(name).between(literal(name, low)?, literal(name, high)?),
        Constraint::Contains(name, text) => columns.column(name).contains(text),
        Constraint::StartsWith(name, text) => columns.column(name).starts_with(text),
        Constraint::EndsWith(name, text) => columns.column(name).ends_with(text),
        Constraint::Related(name, keys) => columns.related(name, &keys)?,
        Constraint::Unrelated(name) => columns.unrelated(name)?,
        Constraint::All(constraints) => db::all(all(constraints)?),
        Constraint::Any(constraints) => db::any(all(constraints)?),
        Constraint::Not(constraint) => !condition(columns, *constraint)?,
        Constraint::Query(..) | Constraint::Trashed(..) => return None,
    })
}

/// A column of a model, or of a related model, whose filter values bind by its type when it decodes
/// from JSON and binds ([`TypedLiteral`]), and as [`untyped`] does otherwise ([`UntypedLiteral`]):
/// `(&&Filtered(Post::published_at)).literal(value)` with both traits in scope picks the first that
/// applies.
pub struct Filtered<M, T>(pub Column<M, T>);

impl<M, T> fmt::Debug for Filtered<M, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("Filtered").field(&self.0.name()).finish()
    }
}

/// The literal of a column whose type decodes from JSON and binds, which [`Filtered`] prefers.
pub trait TypedLiteral {
    /// `value` decoded as the column's type and bound, or `None` when it doesn't decode or is `null`.
    fn literal(&self, value: Value) -> Option<Expr>;
}

impl<M, T: DeserializeOwned + Into<db::Value<'static>>> TypedLiteral for &Filtered<M, T> {
    fn literal(&self, value: Value) -> Option<Expr> {
        let value: db::Value<'static> = serde_json::from_value::<T>(value).ok()?.into();
        (!is_null(&value)).then(|| db::expr(value))
    }
}

/// The literal of a column of any other type, bound as [`untyped`] binds it.
pub trait UntypedLiteral {
    /// `value` bound as [`untyped`] binds it.
    fn literal(&self, value: Value) -> Option<Expr>;
}

impl<M, T> UntypedLiteral for Filtered<M, T> {
    fn literal(&self, value: Value) -> Option<Expr> {
        untyped(value)
    }
}

/// A filter's value as a bound value: a boolean, a string, or a whole or decimal number, and `None`
/// for any other.
pub fn untyped(value: Value) -> Option<Expr> {
    Some(match value {
        Value::Bool(value) => db::expr(value),
        Value::String(value) => db::expr(value),
        Value::Number(value) => match value.as_i64() {
            Some(value) => db::expr(value),
            None => db::expr(value.as_f64()?),
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;
    use crate::table::{QueryFilter, TableFilter};

    struct Columns;

    impl FilterColumns for Columns {
        fn column(&self, name: &str) -> Expr {
            db::col(format!("posts.{name}"))
        }

        fn literal(&self, _name: &str, value: Value) -> Option<Expr> {
            untyped(value)
        }

        fn related(&self, name: &str, keys: &[Value]) -> Option<Condition> {
            (name == "author")
                .then(|| db::col("posts.author_id").is_in(keys.iter().filter_map(Value::as_i64).collect::<Vec<_>>()))
        }

        fn unrelated(&self, name: &str) -> Option<Condition> {
            (name == "author").then(|| db::col("posts.author_id").is_null())
        }
    }

    fn same(condition: Option<Condition>, expected: Condition) {
        assert_eq!(format!("{condition:?}"), format!("{:?}", Some(expected)));
    }

    #[test]
    fn a_constraint_compares_the_qualified_column_with_its_bound_value() {
        same(
            condition(&Columns, Constraint::Gt("votes", json!(3))),
            db::col("posts.votes").gt(db::expr(3_i64)),
        );
        same(
            condition(&Columns, Constraint::Between("votes", json!(1), json!(2.5))),
            db::col("posts.votes").between(db::expr(1_i64), db::expr(2.5)),
        );
    }

    #[test]
    fn a_value_that_doesnt_bind_drops_the_whole_group() {
        let rules = vec![Constraint::IsNull("title"), Constraint::Equals("votes", json!(null))];
        assert!(condition(&Columns, Constraint::All(rules)).is_none());
        assert!(condition(&Columns, Constraint::In("votes", vec![json!(1), json!([])])).is_none());
    }

    #[test]
    fn a_relationship_filter_asks_the_resource_for_its_relation() {
        same(
            condition(&Columns, Constraint::Related("author", vec![json!(7)])),
            db::col("posts.author_id").is_in(vec![7_i64]),
        );
        assert!(condition(&Columns, Constraint::Unrelated("editor")).is_none());
    }

    #[test]
    fn a_closures_constraint_is_left_to_the_list() {
        let popular = QueryFilter::<Post>::new("popular").query_with(|query, _: &String| query);
        let constraint = popular.constraint(&"1".into()).expect("the filter is on");
        assert!(condition(&Columns, constraint).is_none());
    }

    #[test]
    fn an_untyped_value_binds_as_a_boolean_a_text_or_a_number() {
        assert_eq!(
            format!("{:?}", untyped(json!(true))),
            format!("{:?}", Some(db::expr(true)))
        );
        assert_eq!(
            format!("{:?}", untyped(json!(4))),
            format!("{:?}", Some(db::expr(4_i64)))
        );
        assert_eq!(
            format!("{:?}", untyped(json!(0.5))),
            format!("{:?}", Some(db::expr(0.5)))
        );
        assert!(untyped(json!(null)).is_none());
        assert!(untyped(json!({"a": 1})).is_none());
    }
}
