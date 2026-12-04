//! The dashboard's filters: a struct that derives [`Input`], whose form the dashboard shows above its
//! widgets, and which the query string carries as `filters[from]=2026-11-01&filters[status][]=paid`
//! (D12). Every request reads each value as its field's type takes it, and validates them with the
//! form's fields' rules before any widget reads them.

use std::collections::BTreeMap;

use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

use crate::action::Input;
use crate::form::{Form, FormInput, Operation};

/// The query string key that holds the dashboard's filters.
pub(crate) const FILTERS: &str = "filters";

/// The dashboard's filters as one request sets them.
pub(crate) struct Filters<F> {
    /// The filters, validated, which the widgets read.
    pub filters: F,
    /// What the form shows: the validated values, or the request's own when they are invalid.
    pub values: Map<String, Value>,
    /// The first error of each invalid field, by name.
    pub errors: BTreeMap<String, String>,
}

/// The filters of `query_string` for `user`, validated by `form`'s fields, which fill in their
/// defaults. Invalid filters are rejected: the widgets read the defaults instead, and the form
/// shows the request's values with their errors.
pub(crate) async fn validate<F: Input, U: Send + Sync + 'static>(
    form: &Form<F>,
    user: &U,
    query_string: &str,
) -> laravel::Result<Filters<F>> {
    let input = F::from_query(input(query_string));
    match decode(form, user, input.clone()).await {
        Ok((filters, values)) => Ok(Filters {
            filters,
            values,
            errors: BTreeMap::new(),
        }),
        Err(error) => {
            let Some(invalid) = error.downcast_ref::<InvalidInput>() else {
                return Err(error);
            };
            let errors = invalid
                .errors()
                .iter()
                .filter_map(|(field, messages)| Some((field.clone(), messages.first()?.clone())))
                .collect();
            let (filters, _) = decode(form, user, Map::new()).await?;
            Ok(Filters {
                filters,
                values: input,
                errors,
            })
        }
    }
}

async fn decode<F: Input, U: Send + Sync + 'static>(
    form: &Form<F>,
    user: &U,
    input: Map<String, Value>,
) -> laravel::Result<(F, Map<String, Value>)> {
    let unique = |_| -> Rule { unreachable!("a dashboard's filters form has no unique field") };
    let validated = FormInput::validate(
        form,
        Operation::Create,
        user,
        input,
        None,
        Rules::new(),
        &[],
        &[],
        unique,
    )
    .await?;
    let values = validated.into_values();
    Ok((F::decode(values.clone())?, values))
}

/// The filters that `query_string` sets, by name: `filters[name]=value` a value, and a repeated
/// `filters[name][]=value` a list.
fn input(query_string: &str) -> Map<String, Value> {
    let prefix = format!("{FILTERS}[");
    let mut input = Map::new();
    for (key, value) in form_urlencoded::parse(query_string.as_bytes()) {
        let Some(name) = key.strip_prefix(&prefix) else {
            continue;
        };
        let value = Value::String(value.into_owned());
        if let Some(name) = name.strip_suffix("][]") {
            match input.entry(name).or_insert_with(|| Value::Array(Vec::new())) {
                Value::Array(values) => values.push(value),
                other => *other = Value::Array(vec![value]),
            }
        } else if let Some(name) = name.strip_suffix(']') {
            input.insert(name.to_owned(), value);
        }
    }
    input
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn filters_are_read_from_their_namespace() {
        let query = "filters%5Bfrom%5D=2026-11-01&filters[status][]=paid&filters[status][]=refunded&from=x&page=2";
        assert_eq!(
            Value::Object(input(query)),
            json!({ "from": "2026-11-01", "status": ["paid", "refunded"] })
        );
        assert!(input("posts[page]=2").is_empty());
    }
}
