//! The samples of docs/forms/radio.md.

pub mod options_1 {
    //#region forms/checkbox-list/radio-3
    use halogen::form::{Form, Radio};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, ShippingMethod};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([Radio::new(Order::shipping_method).options([
                (ShippingMethod::Standard, "Standard, free over $50"),
                (ShippingMethod::Express, "Express, $12"),
            ])])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }
    }
    //#endregion forms/checkbox-list/radio-3
}

pub mod enum_options {
    use crate::models::Order;
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/checkbox-list/radio-4
            Radio::new(Order::shipping_method).enum_options(),
            //#endregion forms/checkbox-list/radio-4
        ])
    }
}

pub mod boolean {
    use crate::models::Order;
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/checkbox-list/radio-5
            Radio::new(Order::gift_wrap)
                .boolean()
                .label("Gift wrap")
                .inline(),
            //#endregion forms/checkbox-list/radio-5
        ])
    }
}

pub mod dependent {
    use crate::models::{Order, ShippingMethod};
    //#region forms/checkbox-list/radio-dependent
    use halogen::form::{Form, Radio, Select};

    // A customer collects an order from the counter in New York.
    async fn shipping_methods(
        country: String,
    ) -> laravel::Result<Vec<(ShippingMethod, &'static str)>> {
        let mut methods = vec![
            (ShippingMethod::Standard, "Standard"),
            (ShippingMethod::Express, "Express"),
        ];
        if country == "United States" {
            methods.push((ShippingMethod::Pickup, "Pickup"));
        }
        Ok(methods)
    }

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Select::new(Order::shipping_country)
                .options([("Canada", "Canada"), ("United States", "United States")]),
            Radio::new(Order::shipping_method)
                .options_with(Order::shipping_country, shipping_methods),
        ))
    }
    //#endregion forms/checkbox-list/radio-dependent
}

pub mod default {
    use crate::models::{Order, ShippingMethod};
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/checkbox-list/radio-default
            Radio::new(Order::shipping_method)
                .enum_options()
                .default(ShippingMethod::Standard),
            //#endregion forms/checkbox-list/radio-default
        ])
    }
}

pub mod default_with {
    use crate::models::{Order, ShippingMethod, User};
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/checkbox-list/radio-6
            // The staff take phone orders at the counter, where most customers collect
            // them.
            Radio::new(Order::shipping_method)
                .enum_options()
                .default_with(async |user: &User| {
                    Ok(if user.is_admin() {
                        ShippingMethod::Standard
                    } else {
                        ShippingMethod::Pickup
                    })
                }),
            //#endregion forms/checkbox-list/radio-6
        ])
    }
}

pub mod descriptions {
    use crate::models::{Order, ShippingMethod};
    use halogen::HasDescription;
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/checkbox-list/radio-7
            Radio::new(Order::shipping_method)
                .enum_options()
                .descriptions(ShippingMethod::descriptions()),
            //#endregion forms/checkbox-list/radio-7
        ])
    }
}

pub mod cards {
    use crate::models::{Order, ShippingMethod};
    use halogen::HasDescription;
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/checkbox-list/radio-cards
            Radio::new(Order::shipping_method)
                .enum_options()
                .descriptions(ShippingMethod::descriptions())
                .cards()
                .enum_icons(),
            //#endregion forms/checkbox-list/radio-cards
        ])
    }
}

pub mod disabled_options {
    use crate::models::Order;
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/checkbox-list/radio-8
            // The counter is closed while the shop moves, so no order is collected.
            Radio::new(Order::shipping_method)
                .enum_options()
                .disabled_options_with(|method: &str| method == "pickup"),
            //#endregion forms/checkbox-list/radio-8
        ])
    }
}

pub mod inline {
    use crate::models::Order;
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/checkbox-list/radio-9
            Radio::new(Order::shipping_method).enum_options().inline(),
            //#endregion forms/checkbox-list/radio-9
        ])
    }
}

pub mod columns {
    use crate::models::Order;
    use halogen::form::{Form, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/checkbox-list/radio-10
            Radio::new(Order::status).enum_options().columns(2),
            //#endregion forms/checkbox-list/radio-10
        ])
    }
}

pub mod grid_direction {
    use crate::models::Order;
    use halogen::form::{Form, GridDirection, Radio};
    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/checkbox-list/radio-11
            Radio::new(Order::status)
                .enum_options()
                .columns(2)
                .grid_direction(GridDirection::Column),
            //#endregion forms/checkbox-list/radio-11
        ])
    }
}
