//! The samples of docs/forms/conditional-fields.md.

pub mod dependent_options;
pub mod live_fields;
pub mod transforming_values;

pub mod show_field_while_another {
    //#region forms/expressions/1
    use halogen::form::{DateTimePicker, Form, TextInput, ToggleButtons, field};
    use halogen::table::{Table, TextColumn};
    use halogen::{HasColor, HasIcon, HasOptions};

    use crate::models::{Order, OrderPolicy, OrderStatus};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20),
                ToggleButtons::new(Order::status)
                    .options(OrderStatus::options())
                    .colors(OrderStatus::colors())
                    .icons(OrderStatus::icons())
                    .default(OrderStatus::Pending),
                DateTimePicker::new(Order::shipped_at)
                    .visible_when(field(Order::status).is_in(["shipped", "delivered"]))
                    .required_when(field(Order::status).eq("shipped")),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/expressions/1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod combine_expressions {
    //#region forms/expressions/2
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            Select::new(Product::status).enum_options(),
            TextInput::new(Product::stock),
            Toggle::new(Product::featured).visible_when(
                field(Product::status)
                    .eq("active")
                    .and(field(Product::stock).gt(0)),
            ),
        ))
    }
    //#endregion forms/expressions/2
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

pub mod disable_field_while_expression {
    //#region forms/expressions/4
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::status).enum_options(),
            TextInput::new(Order::shipping_country)
                .required()
                .disabled_when(field(Order::status).is_in(["shipped", "delivered"])),
        ))
    }
    //#endregion forms/expressions/4
}

pub mod show_hide_group_fields {
    //#region forms/expressions/5
    use halogen::Status;
    use halogen::form::{Callout, Form, Group, Select, TextInput, Toggle, field};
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
                Select::new(Product::status).enum_options(),
                TextInput::new(Product::stock)
                    .min_value(0)
                    .default(0)
                    .suffix("units"),
                Callout::new("Running low")
                    .description(
                        "Fewer than 10 units are left. Reorder before they run out.",
                    )
                    .status(Status::Warning)
                    .visible_when(field(Product::stock).lt(10)),
                Group::new()
                    .visible_when(field(Product::status).eq("active"))
                    .schema((Toggle::new(Product::featured),)),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/expressions/5

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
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
    use halogen::form::*;

    use crate::models::Customer;
    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number)
                .required()
                .disabled_on(Operation::Edit),
            Select::relationship(Order::customer_id, Customer::name)
                .disabled_on(Operation::Edit),
            Select::new(Order::status).enum_options(),
            DateTimePicker::new(Order::shipped_at)
                .hidden_on(Operation::Create)
                .visible_when(field(Order::status).eq("shipped")),
        ))
    }
    //#endregion forms/expressions/7
}

pub mod show_field_some_pages_2 {
    //#region forms/expressions/8
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::status).enum_options(),
            DateTimePicker::new(Order::shipped_at)
                .visible_on(Operation::Edit)
                .visible_on(Operation::View)
                .visible_when(field(Order::status).eq("shipped")),
        ))
    }
    //#endregion forms/expressions/8
}

pub mod disable_whole_form {
    //#region forms/expressions/9
    use halogen::form::*;

    use crate::models::Order;

    fn form(form: Form<Order>) -> Form<Order> {
        form.disabled_when(field(Order::status).is_in(["delivered", "cancelled"]))
            .components((
                Select::new(Order::status).enum_options(),
                TextInput::new(Order::number).required(),
            ))
    }
    //#endregion forms/expressions/9
}
