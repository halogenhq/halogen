//! The samples of docs/forms/sections.md.

pub mod usage {
    //#region forms/sections/tabs-1
    use halogen::Icon;
    use halogen::form::{Form, KeyValue, RichEditor, Select, Tab, Tabs, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((Tabs::new()
                .tab(Tab::new("Details").icon(Icon::Info).schema((
                    TextInput::new(Product::name).required().max_length(255),
                    TextInput::new(Product::slug).required().unique(),
                    Select::relationship(Product::category_id, Category::name).required(),
                    RichEditor::new(Product::description),
                )))
                .tab(
                    Tab::new("Pricing").icon(Icon::Tag).columns(3).schema((
                        TextInput::new(Product::price)
                            .prefix("$")
                            .required()
                            .min_value(0.0),
                        TextInput::new(Product::sku)
                            .required()
                            .max_length(32)
                            .unique(),
                        TextInput::new(Product::stock).min_value(0).suffix("units"),
                    )),
                )
                .tab(Tab::new("Specifications").icon(Icon::Package).schema((
                    KeyValue::new(Product::specifications).key_label("Specification"),
                ))),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion forms/sections/tabs-1

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod vertical {
    //#region forms/sections/tabs-2
    use halogen::form::*;

    use crate::models::Product;

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((Tabs::new()
            .vertical()
            .tab(Tab::new("Details").schema((TextInput::new(Product::name),)))
            .tab(Tab::new("Pricing").schema((TextInput::new(Product::price),))),))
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
            .tab(Tab::new("Pricing").schema((TextInput::new(Product::price),))),))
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
            .tab(Tab::new("Pricing").schema((TextInput::new(Product::price),))),))
    }
    //#endregion forms/sections/tabs-4
}

pub mod inline_label {
    //#region forms/sections/tabs-5
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((Tabs::new()
            .inline_label()
            .tab(Tab::new("Details").schema((TextInput::new(Product::name),)))
            .tab(Tab::new("Pricing").schema((TextInput::new(Product::price),))),))
    }
    //#endregion forms/sections/tabs-5
}

pub mod tabbadge {
    //#region forms/sections/tabs-6
    use halogen::form::*;

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((Tabs::new().tab(
            Tab::new("Details")
                .badge("Public")
                .schema((TextInput::new(Product::name),)),
        ),))
    }
    //#endregion forms/sections/tabs-6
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
                            Select::relationship(OrderItem::product_id, Product::name),
                            TextInput::new(OrderItem::quantity),
                            TextInput::new(OrderItem::unit_price).prefix("$"),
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
