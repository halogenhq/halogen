//! The samples of docs/forms/sections.md.

pub mod usage {
    //#region forms/sections/tabs-1
    use halogen::Icon;
    use halogen::form::{Form, Tab, Tabs, TextInput, Textarea};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((Tabs::new()
            .tab(Tab::new("Details").icon(Icon::Info).schema((
                TextInput::new(Product::name).required(),
                Textarea::new(Product::keywords),
            )))
            .tab(Tab::new("Pricing").icon(Icon::Tag).columns(2).schema((
                TextInput::new(Product::price).prefix("$").required(),
                TextInput::new(Product::cost).prefix("$"),
            ))),))
    }
    //#endregion forms/sections/tabs-1
}

pub mod vertical {
    //#region forms/sections/tabs-2
    use halogen::form::*;

    use crate::models::Product;

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((Tabs::new()
            .vertical()
            .tab(Tab::new("Details").schema((TextInput::new(Product::name),)))
            .tab(
                Tab::new("Pricing").schema((TextInput::new(Product::price).prefix("$"),)),
            ),))
    }
    //#endregion forms/sections/tabs-2
}

pub mod active_tab {
    //#region forms/sections/tabs-3
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((Tabs::new()
            .active_tab(2)
            .tab(Tab::new("Details").schema((TextInput::new(Product::name),)))
            .tab(
                Tab::new("Pricing").schema((TextInput::new(Product::price).prefix("$"),)),
            ),))
    }
    //#endregion forms/sections/tabs-3
}

pub mod without_container {
    //#region forms/sections/tabs-4
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((Tabs::new()
            .without_container()
            .tab(Tab::new("Details").schema((TextInput::new(Product::name),)))
            .tab(
                Tab::new("Pricing").schema((TextInput::new(Product::price).prefix("$"),)),
            ),))
    }
    //#endregion forms/sections/tabs-4
}

pub mod tabbadge_color {
    //#region forms/sections/tabs-7
    use halogen::Color;
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((Tabs::new().tab(
            Tab::new("Details")
                .badge("Public")
                .badge_color(Color::Success)
                .schema((TextInput::new(Product::name),)),
        ),))
    }
    //#endregion forms/sections/tabs-7
}

pub mod tabbadge_count {
    //#region forms/sections/tabs-8
    use halogen::form::*;

    use crate::models::Order;
    use crate::models::{OrderItem, Product};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Tabs::new().tab(
            Tab::new("Items")
                .badge_count(Order::items)
                .schema((Repeater::has_many(Order::items).schema(
                    |item: Form<OrderItem>| {
                        item.components((
                            Select::relationship(OrderItem::product_id, Product::name)
                                .label("Product")
                                .required(),
                            TextInput::new(OrderItem::quantity).required(),
                            TextInput::new(OrderItem::unit_price).prefix("$").required(),
                        ))
                    },
                ),)),
        ),))
    }
    //#endregion forms/sections/tabs-8
}

pub mod visibility {
    //#region forms/sections/tabs-9
    use halogen::form::*;
    use laravel::numeric::Decimal;

    use crate::models::{Order, User};

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((Tabs::new()
            .tab(Tab::new("Order").schema((TextInput::new(Order::number).required(),)))
            .tab(
                Tab::new("Totals")
                    .visible_for(|user: &User| user.is_admin())
                    .schema((TextInput::new(Order::total)
                        .prefix("$")
                        .required()
                        .default(Decimal::from(0)),)),
            ),))
    }
    //#endregion forms/sections/tabs-9
}

pub mod persist_tab {
    //#region forms/sections/tabs-persist
    use halogen::form::{Form, Tab, Tabs, TextInput};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((Tabs::new()
            .persist_tab()
            .tab(Tab::new("Details").schema((TextInput::new(Product::name),)))
            .tab(
                Tab::new("Pricing").schema((TextInput::new(Product::price).prefix("$"),)),
            ),))
    }
    //#endregion forms/sections/tabs-persist
}
