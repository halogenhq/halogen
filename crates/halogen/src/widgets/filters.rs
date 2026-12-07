//! The dashboard's filters: a struct that derives [`Input`], whose form the dashboard shows above its
//! widgets, and which the query string carries as `filters[from]=2026-11-01&filters[status][]=paid`
//! (D12). Every request reads each value as its field's type takes it, and validates them with the
//! form's fields' rules before any widget reads them.

use std::collections::BTreeMap;

use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

use crate::Resource;
use crate::action::Input;
use crate::form::{Form, FormInput, Operation};
use crate::resource_url::bracketed;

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
/// defaults, and whose relationship selects choose among the records that `related`, the resources
/// of their related models by field, offer the user. Invalid filters are rejected: the widgets read
/// the defaults instead, and the form shows the request's values with their errors.
pub(crate) async fn validate<F: Input, U: Send + Sync + 'static>(
    form: &Form<F>,
    user: &U,
    related: &[(&str, &dyn Resource<U>)],
    query_string: &str,
) -> laravel::Result<Filters<F>> {
    let input = F::from_query(bracketed(query_string, FILTERS));
    match decode(form, user, related, input.clone()).await {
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
            let (filters, _) = decode(form, user, related, Map::new()).await?;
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
    related: &[(&str, &dyn Resource<U>)],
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
    validated.check_relationships(form, user, related, None, None).await?;
    let values = validated.into_values();
    Ok((F::decode(values.clone())?, values))
}
