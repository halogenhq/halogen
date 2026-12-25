//! The samples of docs/forms/key-value.md.

pub mod usage {
    use crate::models::Product;
    use halogen::form::{Form, KeyValue};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/tags-input/key-value-1
            KeyValue::new(Product::specifications),
            //#endregion forms/tags-input/key-value-1
        ])
    }
}

pub mod labels {
    use crate::models::Product;
    use halogen::form::{Form, KeyValue};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/tags-input/key-value-labels
            KeyValue::new(Product::specifications)
                .key_label("Specification")
                .value_label("Detail")
                .key_placeholder("Weight")
                .value_placeholder("250 g"),
            //#endregion forms/tags-input/key-value-labels
        ])
    }
}

pub mod fixed_keys {
    use crate::models::Product;
    use halogen::form::{Form, KeyValue};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/tags-input/key-value-3
            KeyValue::new(Product::specifications)
                .without_adding()
                .without_deleting()
                .without_editing_keys(),
            //#endregion forms/tags-input/key-value-3
        ])
    }
}

pub mod fixed_values {
    use crate::models::Product;
    use halogen::form::{Form, KeyValue};
    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components([
            //#region forms/tags-input/key-value-fixed-values
            KeyValue::new(Product::specifications).without_editing_values(),
            //#endregion forms/tags-input/key-value-fixed-values
        ])
    }
}

pub mod support_hours {
    use crate::models::Setting;
    use halogen::form::{Form, KeyValue};
    pub fn form(form: Form<Setting>) -> Form<Setting> {
        form.components([
            //#region forms/tags-input/key-value-support-hours
            KeyValue::new(Setting::support_hours)
                .key_label("Days")
                .value_label("Hours")
                .reorderable_with_buttons(),
            //#endregion forms/tags-input/key-value-support-hours
        ])
    }
}
