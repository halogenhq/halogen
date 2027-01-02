//! The samples of docs/forms/layout.md.

pub mod set_forms_columns {
    //#region forms/layout/compose-2
    use halogen::form::{Form, TextInput, Textarea};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.columns(3).components((
            TextInput::new(Order::number)
                .prefix("#")
                .required()
                .column_span(1),
            TextInput::new(Order::total)
                .prefix("$")
                .required()
                .column_span(1),
            TextInput::new(Order::shipping_country)
                .required()
                .column_span(1),
            Textarea::new(Order::notes).rows(3).column_span_full(),
        ))
    }
    //#endregion forms/layout/compose-2
}

pub mod container_sizes {
    //#region forms/layout/compose-3
    use halogen::form::{ContainerSize, Form, Grid, Responsive, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([Grid::new()
            .columns(
                Responsive::new(1)
                    .from(ContainerSize::Sm, 2)
                    .from(ContainerSize::Xl, 4),
            )
            .schema((
                TextInput::new(Customer::name).required(),
                TextInput::new(Customer::email).email().required(),
                TextInput::new(Customer::phone).tel(),
                TextInput::new(Customer::country).required(),
            ))])
    }
    //#endregion forms/layout/compose-3
}

pub mod set_labels_beside_inputs {
    //#region forms/layout/compose-5
    use halogen::form::{Form, Section, TextInput};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([Section::new("Contact").inline_label().schema((
            TextInput::new(Customer::email).email().required(),
            TextInput::new(Customer::phone).tel(),
        ))])
    }
    //#endregion forms/layout/compose-5
}

pub mod bound_forms_width {
    //#region forms/layout/compose-6
    use halogen::form::{Form, TextInput, Width};

    use crate::models::Customer;

    pub fn form(form: Form<Customer>) -> Form<Customer> {
        form.max_width(Width::FourExtraLarge).components((
            TextInput::new(Customer::name).required(),
            TextInput::new(Customer::email).email().required(),
        ))
    }
    //#endregion forms/layout/compose-6
}

pub mod list_sections_above_form {
    //#region forms/layout/compose-7
    use halogen::form::{Form, Section, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.table_of_contents().components((
            Section::new("Details").schema([TextInput::new(Product::name).required()]),
            Section::new("Inventory")
                .schema([TextInput::new(Product::sku).label("SKU").required()]),
        ))
    }
    //#endregion forms/layout/compose-7
}

pub mod hide_layout {
    //#region forms/layout/visibility
    use halogen::form::{Form, Group, Operation, TextInput};

    use crate::models::{Product, ProductPolicy};

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            Group::new()
                .hidden_on(Operation::Create)
                .visible_for(ProductPolicy::view_cost)
                .schema((
                    TextInput::new(Product::cost).prefix("$"),
                    TextInput::new(Product::sale_price).prefix("$"),
                )),
        ))
    }
    //#endregion forms/layout/visibility
}

pub mod lock_layout {
    //#region forms/layout/lock
    use halogen::form::{Form, Section, Select, Toggle, field};

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::status).enum_options(),
            Section::new("Shipping")
                .disabled_when(field(Order::status).is_in(["shipped", "delivered"]))
                .schema((
                    Select::new(Order::shipping_method).enum_options(),
                    Toggle::new(Order::gift_wrap),
                )),
        ))
    }
    //#endregion forms/layout/lock
}

pub mod lock_layout_for_users {
    use halogen::form::{Form, Section, TextInput};

    use crate::models::{Product, ProductPolicy};

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            //#region forms/layout/lock-for-users
            Section::new("Prices")
                .editable_for(ProductPolicy::view_cost)
                .schema((
                    TextInput::new(Product::price).prefix("$"),
                    TextInput::new(Product::sale_price).prefix("$"),
                )),
            //#endregion forms/layout/lock-for-users
        ))
    }
}
