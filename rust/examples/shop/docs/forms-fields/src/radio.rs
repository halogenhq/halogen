//! The samples of docs/rust/forms/radio.md.

pub mod usage {
    //#region forms/radio/1
    use halogen::HasDescription;
    use halogen::form::{DateTimePicker, Form, Radio, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy, ShippingMethod};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .required()
                    .max_length(20)
                    .unique(),
                Select::relationship(Order::customer_id, Customer::name).required(),
                TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
                Radio::new(Order::shipping_method)
                    .enum_options()
                    .descriptions(ShippingMethod::descriptions())
                    .default(ShippingMethod::Standard),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/radio/1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod options_1 {
    use crate::models::{Order, ShippingMethod};
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/radio/3
            Radio::new(Order::shipping_method).options([
                (ShippingMethod::Standard, "Standard, free over $50"),
                (ShippingMethod::Express, "Express, $12"),
            ]),
            //#endregion forms/radio/3
        ))
    }
}

pub mod enum_options {
    use crate::models::Order;
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/radio/4
            Radio::new(Order::shipping_method).enum_options(),
            //#endregion forms/radio/4
        ))
    }
}

pub mod boolean {
    use crate::models::Order;
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/radio/5
            Radio::new(Order::gift_wrap)
                .boolean()
                .label("Gift wrap")
                .inline(),
            //#endregion forms/radio/5
        ))
    }
}

pub mod default {
    use crate::models::{Order, ShippingMethod, User};
    use halogen::form::{Form, Radio};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/radio/6
            // The staff take phone orders at the counter, where most customers collect
            // them.
            Radio::new(Order::shipping_method)
                .enum_options()
                .default_with(|user: &User| {
                    if user.is_admin() {
                        ShippingMethod::Standard
                    } else {
                        ShippingMethod::Pickup
                    }
                }),
            //#endregion forms/radio/6
        ))
    }
}

pub mod descriptions {
    use crate::models::{Order, ShippingMethod};
    use halogen::HasDescription;
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/radio/7
            Radio::new(Order::shipping_method)
                .enum_options()
                .descriptions(ShippingMethod::descriptions()),
            //#endregion forms/radio/7
        ))
    }
}

pub mod disabled_options {
    use crate::models::Order;
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/radio/8
            // The counter is closed while the shop moves, so no order is collected.
            Radio::new(Order::shipping_method)
                .enum_options()
                .disabled_options_with(|method: &str| method == "pickup"),
            //#endregion forms/radio/8
        ))
    }
}

pub mod inline {
    //#region forms/radio/9
    use halogen::form::*;

    use crate::models::Order;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Radio::new(Order::shipping_method).enum_options().inline(),))
    }
    //#endregion forms/radio/9
}

pub mod columns {
    //#region forms/radio/10
    use halogen::HasOptions;
    use halogen::form::*;

    use crate::models::Order;
    use crate::models::OrderStatus;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Radio::new(Order::status)
            .options(OrderStatus::options())
            .columns(2),))
    }
    //#endregion forms/radio/10
}

pub mod grid_direction {
    //#region forms/radio/11
    use halogen::HasOptions;
    use halogen::form::*;

    use crate::models::Order;
    use crate::models::OrderStatus;

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Radio::new(Order::status)
            .options(OrderStatus::options())
            .columns(2)
            .grid_direction(GridDirection::Column),))
    }
    //#endregion forms/radio/11
}
