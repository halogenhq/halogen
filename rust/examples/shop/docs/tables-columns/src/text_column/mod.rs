//! The samples of docs/tables/text-column.md.

pub mod text_formatting;

pub mod usage {
    //#region tables/text-column/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
    }
    //#endregion tables/text-column/1
}

pub mod sort_collation {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/text-column/4
            TextColumn::new(Product::sku)
                .sortable()
                .sort_collation(Collation::Binary),
            //#endregion tables/text-column/4
        ))
    }
}

pub mod searchable {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/text-column/5
            TextColumn::new(Customer::name).searchable(),
            //#endregion tables/text-column/5
        ))
    }
}

pub mod without_search_folding {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/text-column/6
            TextColumn::new(Product::sku)
                .searchable()
                .without_search_folding(),
            //#endregion tables/text-column/6
        ))
    }
}

pub mod searchable_individually {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/text-column/7
            TextColumn::new(Customer::email).searchable_individually(),
            //#endregion tables/text-column/7
        ))
    }
}

pub mod without_global_search {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/text-column/8
            TextColumn::new(Customer::phone)
                .searchable_individually()
                .without_global_search(),
            //#endregion tables/text-column/8
        ))
    }
}

pub mod description {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/text-column/9
            TextColumn::new(Order::number).description(Order::shipping_country),
            //#endregion tables/text-column/9
        ))
    }
}

pub mod prefix {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/text-column/10
            TextColumn::new(Order::number).prefix("#"),
            //#endregion tables/text-column/10
        ))
    }
}

pub mod suffix {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            //#region tables/text-column/11
            TextColumn::new(Product::stock).numeric(0).suffix(" units"),
            //#endregion tables/text-column/11
        ))
    }
}

pub mod placeholder {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/text-column/12
            TextColumn::new(Order::shipped_at)
                .date_time()
                .placeholder("Not shipped"),
            //#endregion tables/text-column/12
        ))
    }
}

pub mod default {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/text-column/13
            TextColumn::new(Customer::phone).default(String::from("Not given")),
            //#endregion tables/text-column/13
        ))
    }
}

pub mod limit {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/text-column/14
            TextColumn::new(Order::notes).limit(60),
            //#endregion tables/text-column/14
        ))
    }
}

pub mod words {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/text-column/15
            TextColumn::new(Order::notes).words(12),
            //#endregion tables/text-column/15
        ))
    }
}

pub mod wrap {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/text-column/16
            TextColumn::new(Order::notes).wrap(),
            //#endregion tables/text-column/16
        ))
    }
}

pub mod line_clamp {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/text-column/17
            TextColumn::new(Order::notes).line_clamp(2),
            //#endregion tables/text-column/17
        ))
    }
}

pub mod size {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/text-column/18
            TextColumn::new(Product::sku).size(TextSize::ExtraSmall),
            //#endregion tables/text-column/18
        ))
    }
}

pub mod weight {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/text-column/19
            TextColumn::new(Product::name).weight(FontWeight::SemiBold),
            //#endregion tables/text-column/19
        ))
    }
}

pub mod font_family {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/text-column/20
            TextColumn::new(Product::sku).font_family(FontFamily::Mono),
            //#endregion tables/text-column/20
        ))
    }
}

pub mod avatar {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/text-column/avatar
            TextColumn::new(Customer::name).avatar(),
            //#endregion tables/text-column/avatar
        ))
    }
}

pub mod icon {
    //#region tables/text-column/21
    use halogen::Icon;
    use halogen::table::*;

    use crate::models::*;

    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::shipping_country).icon(Icon::MapPin),))
    }
    //#endregion tables/text-column/21
}

pub mod copyable {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/text-column/22
            TextColumn::new(Product::sku).copyable(),
            //#endregion tables/text-column/22
        ))
    }
}

pub mod tooltip {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/text-column/23
            TextColumn::new(Order::total)
                .money("USD")
                .tooltip("Shipping included"),
            //#endregion tables/text-column/23
        ))
    }
}

pub mod badge {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/text-column/24
            TextColumn::new(Product::status).badge(),
            //#endregion tables/text-column/24
        ))
    }
}

pub mod color {
    //#region tables/text-column/25
    use halogen::Color;
    use halogen::table::*;

    use crate::models::*;

    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::country)
            .badge()
            .color(Color::Info),))
    }
    //#endregion tables/text-column/25
}

pub mod colors {
    //#region tables/text-column/26
    use halogen::table::*;
    use halogen::{HasColor, HasOptions};

    use crate::models::*;

    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::status)
            .badge()
            .labels(OrderStatus::options())
            .colors(OrderStatus::colors()),))
    }
    //#endregion tables/text-column/26
}

pub mod labels {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/text-column/27
            TextColumn::new(Product::featured)
                .labels([(true, "Featured"), (false, "Not featured")]),
            //#endregion tables/text-column/27
        ))
    }
}

pub mod description_2 {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/text-column/28
            TextColumn::new(Order::number).description_with(|order: &Order| {
                order
                    .shipped_at
                    .map(|_| format!("Shipped to {}", order.shipping_country))
            }),
            //#endregion tables/text-column/28
        ))
    }
}

pub mod tooltip_2 {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/text-column/29
            TextColumn::new(Order::number)
                .tooltip_with(|order: &Order| order.notes.clone()),
            //#endregion tables/text-column/29
        ))
    }
}

pub mod color_2 {
    //#region tables/text-column/30
    use halogen::Color;
    use halogen::table::*;

    use crate::models::*;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            TextColumn::new(Product::stock)
                .numeric(0)
                .color_with(|product: &Product| match product.stock {
                    0 => Some(Color::Danger),
                    1..10 => Some(Color::Warning),
                    _ => None,
                }),
        ))
    }
    //#endregion tables/text-column/30
}

pub mod icon_2 {
    //#region tables/text-column/31
    use halogen::table::*;
    use halogen::{HasIcon, HasOptions};

    use crate::models::*;

    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::status)
            .badge()
            .labels(OrderStatus::options())
            .icons(OrderStatus::icons()),))
    }
    //#endregion tables/text-column/31
}

pub mod icon_of_record {
    //#region tables/text-column/icon-of-record
    use halogen::table::*;

    use crate::models::*;

    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).icon_with(|order: &Order| {
            (order.status.is_open() && order.notes.is_some())
                .then_some(Icon::MessageSquare)
        }),))
    }
    //#endregion tables/text-column/icon-of-record
}

pub mod action {
    //#region tables/text-column/32
    use halogen::table::*;

    use crate::admin::actions::MarkAsShipped;
    use crate::models::*;

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::status)
            .badge()
            .action::<MarkAsShipped>(),))
    }
    //#endregion tables/text-column/32
}

pub mod without_click {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/text-column/33
            TextColumn::new(Product::sku).without_click(),
            //#endregion tables/text-column/33
        ))
    }
}

pub mod translated {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/text-column/translated
            TextColumn::new(Product::summary).translatable(),
            //#endregion tables/text-column/translated
        ))
    }
}
