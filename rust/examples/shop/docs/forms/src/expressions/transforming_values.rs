//! The samples of docs/forms/conditional-fields.md.

pub mod change_value_checked {
    //#region forms/expressions/transforming-values-4
    use halogen::form::{Form, TextInput};
    use halogen::json::Value;

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::email)
            .email()
            .required()
            .unique()
            .dehydrate_state_with(|email| match email {
                Value::String(email) => Value::String(email.to_lowercase()),
                other => other,
            }),))
    }
    //#endregion forms/expressions/transforming-values-4
}

pub mod change_value_written {
    //#region forms/expressions/transforming-values-5
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name)
            .required()
            .max_length(255)
            .mutate_dehydrated_state_with(|name: String| {
                name.split_whitespace().collect::<Vec<_>>().join(" ")
            }),))
    }
    //#endregion forms/expressions/transforming-values-5
}

pub mod change_value_page_shows_2 {
    //#region forms/expressions/transforming-values-7
    use halogen::form::{Form, TextInput};
    use halogen::json::Value;
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct ParcelInput {
        weight: f64,
    }

    pub fn form(form: Form<ParcelInput>) -> Form<ParcelInput> {
        form.components((TextInput::new(ParcelInput::weight)
            .suffix("kg")
            .format_state_with(|grams| {
                Value::from(grams.as_f64().map(|grams| grams / 1000.0))
            })
            .dehydrate_state_with(|kg| Value::from(kg.as_f64().map(|kg| kg * 1000.0))),))
    }
    //#endregion forms/expressions/transforming-values-7
}
