use std::collections::BTreeMap;

use laravel::validation::{InvalidInput, Rule, Rules};
use serde_json::{Map, Value};

use crate::Resource;
use crate::action::Input;
use crate::form::{FormInput, FormSpec, Operation};
use crate::resource::{Write, WriteKind};
use crate::resource_url::bracketed;

pub(crate) const FILTERS: &str = "filters";

pub(crate) struct Filters<F> {
    pub filters: F,
    pub values: Map<String, Value>,
    pub errors: BTreeMap<String, String>,
}

pub(crate) async fn validate<F: Input, U: Send + Sync + 'static>(
    form: &FormSpec,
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
    form: &FormSpec,
    user: &U,
    related: &[(&str, &dyn Resource<U>)],
    input: Map<String, Value>,
) -> laravel::Result<(F, Map<String, Value>)> {
    let unique = |_| -> Rule { unreachable!("a dashboard's filters form has no unique field") };
    let validated = FormInput::validate(
        form,
        Operation::Create,
        user,
        // A dashboard's filters come with its page's visit, which no Precognition request makes.
        Write::unversioned(WriteKind::Form, input),
        None,
        Rules::new(),
        &[],
        unique,
    )
    .await?;
    validated
        .check_relationships(form, user, related, None, None, Operation::Create)
        .await?;
    let values = validated.into_values();
    Ok((F::decode(values.clone())?, values))
}
