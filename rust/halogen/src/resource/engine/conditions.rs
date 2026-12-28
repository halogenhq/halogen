use laravel::db::{self, Condition, Expr};
use serde_json::Value;

use super::model::ModelFacts;
use super::order::ShownRelated;
use crate::table::Constraint;

// The condition of a filter's `constraint` on the model's columns and relations, or `None` for a value that its column
// can't take, and for a closure's or a query's, which the list applies itself. A query builder's group of rules is `None` when one
// of its rules is.
pub(crate) fn condition(model: &ModelFacts, constraint: Constraint) -> Option<Condition> {
    condition_among(model, constraint, &ShownRelated::default())
}

// `condition`, of the records that `rows` leaves of each relation.
pub(crate) fn condition_among(model: &ModelFacts, constraint: Constraint, rows: &ShownRelated) -> Option<Condition> {
    let literal = |name, value| model.literal(name, value);
    let all = |constraints: Vec<Constraint>| -> Option<Vec<Condition>> {
        constraints
            .into_iter()
            .map(|constraint| condition_among(model, constraint, rows))
            .collect()
    };
    Some(match constraint {
        Constraint::IsNull(name) => model.column(name).is_null(),
        Constraint::IsNotNull(name) => model.column(name).is_not_null(),
        Constraint::Equals(name, value) => model.column(name).eq(literal(name, value)?),
        Constraint::In(name, values) => model.column(name).is_in(
            values
                .into_iter()
                .map(|value| literal(name, value))
                .collect::<Option<Vec<_>>>()?,
        ),
        Constraint::Gt(name, value) => model.column(name).gt(literal(name, value)?),
        Constraint::Gte(name, value) => model.column(name).ge(literal(name, value)?),
        Constraint::Lt(name, value) => model.column(name).lt(literal(name, value)?),
        Constraint::Lte(name, value) => model.column(name).le(literal(name, value)?),
        Constraint::Between(name, low, high) => model.column(name).between(literal(name, low)?, literal(name, high)?),
        Constraint::Contains(name, text) => model.column(name).contains(text),
        Constraint::StartsWith(name, text) => model.column(name).starts_with(text),
        Constraint::EndsWith(name, text) => model.column(name).ends_with(text),
        Constraint::Related(name, keys) => relates_keys(model, name, &keys)?,
        Constraint::Unrelated(name) => model.relation(name)?.is_unrelated(rows.shown(name)),
        Constraint::All(constraints) => db::all(all(constraints)?),
        Constraint::Any(constraints) => db::any(all(constraints)?),
        Constraint::Not(constraint) => !condition_among(model, *constraint, rows)?,
        Constraint::Query(..) | Constraint::Keys(..) | Constraint::Trashed(..) | Constraint::Untranslated(..) => {
            return None;
        }
    })
}

// The condition that the relation `name` relates the record of one of `keys`, or `None` when none of them is a key of
// the related model's.
pub(crate) fn relates_keys(model: &ModelFacts, name: &str, keys: &[Value]) -> Option<Condition> {
    let relation = model.relation(name)?;
    let keys = relation.decode_keys(keys);
    (!keys.is_empty()).then(|| relation.relates(relation.key().is_in(keys)))
}

// A filter's value as a bound value: a boolean, a string, or a whole or decimal number, and `None` for any other.
pub(crate) fn untyped(value: Value) -> Option<Expr> {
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
    use laravel::model::Relation;
    use serde_json::json;

    use super::super::fixtures::{Article, articles};
    use super::*;
    use crate::table::{QueryFilter, TableFilter};

    fn same(condition: Option<Condition>, expected: Condition) {
        assert_eq!(format!("{condition:?}"), format!("{:?}", Some(expected)));
    }

    #[test]
    fn a_constraint_compares_the_qualified_column_with_its_bound_value() {
        same(
            condition(&articles(), Constraint::Gt("votes", json!(3))),
            db::col("articles.votes").gt(db::expr(3_i64)),
        );
        same(
            condition(&articles(), Constraint::Between("votes", json!(1), json!(2))),
            db::col("articles.votes").between(db::expr(1_i64), db::expr(2_i64)),
        );
    }

    #[test]
    fn a_value_that_doesnt_bind_drops_the_whole_group() {
        let rules = vec![Constraint::IsNull("title"), Constraint::Equals("votes", json!(null))];
        assert!(condition(&articles(), Constraint::All(rules)).is_none());
        assert!(condition(&articles(), Constraint::In("votes", vec![json!(1), json!("many")])).is_none());
    }

    #[test]
    fn a_relationship_filter_relates_the_records_by_the_keys_that_decode() {
        same(
            condition(&articles(), Constraint::Related("author", vec![json!(7), json!("x")])),
            Article::author.exists_where(db::col("authors.id").is_in([db::expr(7_i64)])),
        );
        assert!(condition(&articles(), Constraint::Related("author", vec![json!("x")])).is_none());
        same(
            condition(&articles(), Constraint::Unrelated("author")),
            !Article::author.exists(),
        );
        assert!(condition(&articles(), Constraint::Unrelated("editor")).is_none());
    }

    #[test]
    fn a_closures_constraint_is_left_to_the_list() {
        let popular = QueryFilter::<Article>::new("popular").scope(|query| query);
        let constraint = TableFilter::into_spec(Box::new(popular))
            .constraint(&"1".into())
            .expect("the filter is on");
        assert!(condition(&articles(), constraint).is_none());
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
