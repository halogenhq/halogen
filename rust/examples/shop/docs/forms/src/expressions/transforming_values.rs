//! The samples of docs/forms/conditional-fields.md.

pub mod fill_field_others {
    //#region forms/expressions/transforming-values-1
    use halogen::form::{Derive, Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                TextInput::new(Product::slug)
                    .derive_from(Product::name, Derive::Slug)
                    .required()
                    .max_length(255)
                    .unique(),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/expressions/transforming-values-1
}

pub mod fill_field_others_2 {
    //#region forms/expressions/transforming-values-2
    use halogen::form::{Form, TextInput};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct ListingInput {
        brand: String,
        name: String,
        title: String,
    }

    pub fn form(form: Form<ListingInput>) -> Form<ListingInput> {
        form.components((TextInput::new(ListingInput::title)
            .derive_from_template((ListingInput::brand, ListingInput::name), "{} {}"),))
    }
    //#endregion forms/expressions/transforming-values-2
}

pub mod clean_text_checked {
    //#region forms/expressions/transforming-values-3
    use halogen::form::{Form, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::phone)
            .tel()
            .strip_characters(["(", ")", "-", " "])
            .max_length(32),))
    }
    //#endregion forms/expressions/transforming-values-3
}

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

pub mod change_value_page_shows {
    //#region forms/expressions/transforming-values-6
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::sku)
            .after_state_hydrated(|sku: String| sku.to_uppercase()),))
    }
    //#endregion forms/expressions/transforming-values-6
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
