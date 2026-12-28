//! The samples of docs/forms/conditional-fields.md.

pub mod dependent_options;
pub mod live_fields;
pub mod transforming_values;

pub mod show_field_while_another {
    //#region forms/expressions/1
    use halogen::form::{DateTimePicker, Form, Select, field};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::status).enum_options(),
            DateTimePicker::new(Order::shipped_at)
                .visible_when(field(Order::status).is_in(["shipped", "delivered"])),
        ))
    }
    //#endregion forms/expressions/1
}

pub mod filled {
    //#region forms/expressions/filled
    use halogen::form::{DateTimePicker, Form, TextInput, field};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::sale_price).prefix("$"),
            DateTimePicker::new(Product::sale_ends_at)
                .visible_when(field(Product::sale_price).filled()),
        ))
    }
    //#endregion forms/expressions/filled
}

pub mod compare_fields {
    //#region forms/expressions/compare-fields
    use halogen::Status;
    use halogen::form::{Callout, Form, TextInput, field};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::price).prefix("$"),
            TextInput::new(Product::sale_price).prefix("$"),
            Callout::new("The sale price isn't lower than the price")
                .status(Status::Warning)
                .visible_when(field(Product::sale_price).gte(field(Product::price))),
        ))
    }
    //#endregion forms/expressions/compare-fields
}

pub mod text {
    //#region forms/expressions/text
    use halogen::form::{FileUpload, Form, TextInput, field};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::sku).label("SKU"),
            FileUpload::new(Product::manual)
                .visible_when(field(Product::sku).starts_with("AUD-")),
        ))
    }
    //#endregion forms/expressions/text
}

pub mod outer_field {
    //#region forms/expressions/outer-field
    use halogen::form::{Form, Repeater, Select, TextInput, outer_field};

    use crate::models::{Address, Customer};

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            Select::new(Customer::country)
                .options([("Canada", "Canada"), ("United States", "United States")]),
            Repeater::new(Customer::addresses).schema(|address: Form<Address>| {
                address.components((
                    TextInput::new(Address::street),
                    TextInput::new(Address::postal_code).required_when(
                        outer_field(Customer::country).eq("United States"),
                    ),
                ))
            }),
        ))
    }
    //#endregion forms/expressions/outer-field
}

pub mod list {
    //#region forms/expressions/count-gt
    use halogen::form::{Callout, CheckboxList, Form, field};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            CheckboxList::new(Customer::newsletters).enum_options(),
            Callout::new("This customer gets several emails a week")
                .visible_when(field(Customer::newsletters).count_gt(1)),
        ))
    }
    //#endregion forms/expressions/count-gt
}

pub mod combine_expressions {
    //#region forms/expressions/2
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            Select::new(Product::status).enum_options(),
            TextInput::new(Product::stock).min_value(0),
            Toggle::new(Product::featured).visible_when(
                field(Product::status)
                    .eq("active")
                    .and(field(Product::stock).gt(0)),
            ),
        ))
    }
    //#endregion forms/expressions/2
}

pub mod either {
    //#region forms/expressions/or-not
    use halogen::form::{Form, TextInput, Textarea, Toggle, field};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::shipping_country),
            Toggle::new(Order::gift_wrap),
            Textarea::new(Order::notes).visible_when(
                field(Order::shipping_country)
                    .eq("United States")
                    .not()
                    .or(field(Order::gift_wrap).is_true()),
            ),
        ))
    }
    //#endregion forms/expressions/or-not
}

pub mod require_field_while_expression {
    //#region forms/expressions/3
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::status).enum_options(),
            Textarea::new(Order::notes)
                .rows(3)
                .required_when(field(Order::status).eq("cancelled"))
                .helper_text("Why the order was cancelled."),
        ))
    }
    //#endregion forms/expressions/3
}

pub mod disable_optional_field {
    //#region forms/expressions/disabled-when
    use halogen::form::{Form, Select, field};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::status).enum_options(),
            Select::new(Order::shipping_method)
                .enum_options()
                .disabled_when(field(Order::status).is_in(["shipped", "delivered"])),
        ))
    }
    //#endregion forms/expressions/disabled-when
}

pub mod hide_field {
    //#region forms/expressions/hidden-when
    use halogen::form::{DateTimePicker, Form, TextInput, field};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::sale_price).prefix("$"),
            DateTimePicker::new(Product::sale_ends_at)
                .hidden_when(field(Product::sale_price).blank()),
        ))
    }
    //#endregion forms/expressions/hidden-when
}

pub mod show_hide_group_fields {
    //#region forms/expressions/5
    use halogen::Status;
    use halogen::form::{Callout, Form, Group, Select, TextInput, Toggle, field};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            Select::new(Product::status).enum_options(),
            Group::new()
                .visible_when(field(Product::status).eq("active"))
                .schema((
                    TextInput::new(Product::stock).min_value(0),
                    Toggle::new(Product::featured),
                )),
            Callout::new("Running low")
                .description("Reorder before the last units are sold.")
                .status(Status::Warning)
                .visible_when(field(Product::stock).lt(10)),
        ))
    }
    //#endregion forms/expressions/5
}

pub mod keep_hidden_fields_value {
    //#region forms/expressions/6
    use halogen::form::*;

    use crate::models::Product;

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            Select::new(Product::status).enum_options(),
            Toggle::new(Product::featured)
                .visible_when(field(Product::status).eq("active"))
                .dehydrated_when_hidden(),
        ))
    }
    //#endregion forms/expressions/6
}

pub mod show_field_some_pages {
    //#region forms/expressions/7
    use halogen::form::{DateTimePicker, Form, Operation, Select, field};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::status).enum_options(),
            DateTimePicker::new(Order::shipped_at)
                .hidden_on(Operation::Create)
                .visible_when(field(Order::status).eq("shipped")),
        ))
    }
    //#endregion forms/expressions/7
}

pub mod disable_whole_form {
    //#region forms/expressions/9
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.disabled_when(field(Order::status).is_in(["delivered", "cancelled"]))
            .components((
                Select::new(Order::status).enum_options(),
                TextInput::new(Order::number).required(),
            ))
    }
    //#endregion forms/expressions/9
}
