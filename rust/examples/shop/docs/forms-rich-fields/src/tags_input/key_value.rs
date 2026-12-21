//! The samples of docs/forms/tags-input.md.

pub mod usage {
    //#region forms/tags-input/key-value-1
    use halogen::form::{Form, KeyValue, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                TextInput::new(Product::slug).required().unique(),
                TextInput::new(Product::sku)
                    .required()
                    .max_length(32)
                    .unique(),
                TextInput::new(Product::price)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                Select::relationship(Product::category_id, Category::name).required(),
                KeyValue::new(Product::specifications)
                    .key_label("Specification")
                    .key_placeholder("Weight")
                    .value_placeholder("250 g")
                    .column_span_full(),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/tags-input/key-value-1

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod without_editing_values {
    use crate::models::Product;
    use halogen::form::*;
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/tags-input/key-value-3
            KeyValue::new(Product::specifications)
                .without_adding()
                .without_deleting()
                .without_editing_keys(),
            //#endregion forms/tags-input/key-value-3
        ))
    }
}

pub mod support_hours {
    use crate::models::Setting;
    use halogen::form::*;
    pub fn form(form: Form<Setting>) -> Form<Setting> {
        form.components((
            //#region forms/tags-input/key-value-support-hours
            KeyValue::new(Setting::support_hours)
                .key_label("Days")
                .value_label("Hours")
                .reorderable_with_buttons(),
            //#endregion forms/tags-input/key-value-support-hours
        ))
    }
}
