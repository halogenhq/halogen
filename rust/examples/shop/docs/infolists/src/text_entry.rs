//! The samples of docs/infolists/text-entry.md.

pub mod usage {
    //#region infolists/text-entry/1
    use halogen::entries::{Infolist, TextEntry};

    use crate::models::Customer;

    pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components([TextEntry::new(Customer::name)])
    }
    //#endregion infolists/text-entry/1
}

pub mod prefix {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/4
            TextEntry::new(Order::number).prefix("#"),
            //#endregion infolists/text-entry/4
        ])
    }
}

pub mod suffix {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/text-entry/5
            TextEntry::new(Product::stock).numeric(0).suffix(" units"),
            //#endregion infolists/text-entry/5
        ])
    }
}

pub mod limit {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/6
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([TextEntry::new(Product::name).limit(10)])
    }
    //#endregion infolists/text-entry/6
}

pub mod words {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/7
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([TextEntry::new(Product::name).words(2)])
    }
    //#endregion infolists/text-entry/7
}

pub mod line_clamp {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/8
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([TextEntry::new(Order::notes).line_clamp(1).column_span(1)])
    }
    //#endregion infolists/text-entry/8
}

pub mod without_wrap {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/without-wrap
            TextEntry::new(Order::notes).without_wrap().column_span(1),
            //#endregion infolists/text-entry/without-wrap
        ])
    }
}

pub mod size {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::table::{FontWeight, TextSize};
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/text-entry/9
            TextEntry::new(Product::name)
                .size(TextSize::Large)
                .weight(FontWeight::SemiBold),
            //#endregion infolists/text-entry/9
        ])
    }
}

pub mod font_family {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::table::FontFamily;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/text-entry/10
            TextEntry::new(Product::sku)
                .label("SKU")
                .font_family(FontFamily::Mono)
                .copyable(),
            //#endregion infolists/text-entry/10
        ])
    }
}

pub mod icon {
    use crate::models::*;
    use halogen::Icon;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/11
            TextEntry::new(Order::shipping_country)
                .label("Ships to")
                .icon(Icon::MapPin),
            //#endregion infolists/text-entry/11
        ])
    }
}

pub mod icon_color {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::{Color, Icon};
    //#region infolists/text-entry/12
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([TextEntry::new(Order::shipping_country)
            .icon(Icon::MapPin)
            .icon_color(Color::Success)])
    }
    //#endregion infolists/text-entry/12
}

pub mod icon_position {
    use crate::models::*;
    use halogen::Icon;
    use halogen::entries::*;
    use halogen::schema::IconPosition;
    //#region infolists/text-entry/13
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([TextEntry::new(Order::shipping_country)
            .icon(Icon::MapPin)
            .icon_position(IconPosition::After)])
    }
    //#endregion infolists/text-entry/13
}

pub mod badge {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/14
            TextEntry::new(Order::status)
                .badge()
                .enum_labels()
                .enum_colors(),
            //#endregion infolists/text-entry/14
        ])
    }
}

pub mod badge_icon {
    use crate::models::*;
    use halogen::entries::*;

    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/badge-icon
            TextEntry::new(Order::status)
                .badge()
                .enum_labels()
                .enum_colors()
                .enum_icons(),
            //#endregion infolists/text-entry/badge-icon
        ])
    }
}

pub mod color {
    use crate::models::*;
    use halogen::Color;
    use halogen::entries::*;
    //#region infolists/text-entry/15
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([TextEntry::new(Product::name).color(Color::Success)])
    }
    //#endregion infolists/text-entry/15
}

pub mod color_of_record {
    use crate::models::*;
    use halogen::Color;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/text-entry/color-of-record
            TextEntry::new(Product::stock)
                .numeric(0)
                .color_with(|product: &Product| match product.stock {
                    0 => Some(Color::Danger),
                    1..10 => Some(Color::Warning),
                    _ => None,
                }),
            //#endregion infolists/text-entry/color-of-record
        ])
    }
}

pub mod icon_of_record {
    use crate::models::*;
    use halogen::Icon;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/icon-of-record
            TextEntry::new(Order::number).icon_with(|order: &Order| {
                order.notes.is_some().then_some(Icon::MessageSquare)
            }),
            //#endregion infolists/text-entry/icon-of-record
        ])
    }
}

pub mod date {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/16
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([TextEntry::new(Order::placed_at).date()])
    }
    //#endregion infolists/text-entry/16
}

pub mod date_time {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/17
            TextEntry::new(Order::shipped_at)
                .date_time()
                .placeholder("Not shipped yet"),
            //#endregion infolists/text-entry/17
        ])
    }
}

pub mod time {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/18
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([TextEntry::new(Order::placed_at).time()])
    }
    //#endregion infolists/text-entry/18
}

pub mod clock_time {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/clock-time
            TextEntry::new(Order::deliver_after).time(),
            //#endregion infolists/text-entry/clock-time
        ])
    }
}

pub mod date_style {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::table::DateStyle;
    //#region infolists/text-entry/19
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([TextEntry::new(Order::placed_at)
            .date()
            .date_style(DateStyle::Long)])
    }
    //#endregion infolists/text-entry/19
}

pub mod time_style {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::table::DateStyle;
    //#region infolists/text-entry/20
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([TextEntry::new(Order::placed_at)
            .time()
            .time_style(DateStyle::Medium)])
    }
    //#endregion infolists/text-entry/20
}

pub mod since {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/since
            TextEntry::new(Order::placed_at).since(),
            //#endregion infolists/text-entry/since
        ])
    }
}

pub mod date_time_tooltip {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/21
            TextEntry::new(Order::placed_at).since().date_time_tooltip(),
            //#endregion infolists/text-entry/21
        ])
    }
}

pub mod tooltips {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/date-tooltips
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components((
            TextEntry::new(Order::placed_at).since().date_tooltip(),
            TextEntry::new(Order::shipped_at).date().time_tooltip(),
            TextEntry::new(Order::created_at)
                .date_time()
                .since_tooltip(),
        ))
    }
    //#endregion infolists/text-entry/date-tooltips
}

pub mod timezone {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/22
            TextEntry::new(Order::shipped_at)
                .label("Shipped, warehouse time")
                .date_time()
                .timezone("America/Chicago"),
            //#endregion infolists/text-entry/22
        ])
    }
}

pub mod numeric {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/24
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([TextEntry::new(Product::price).numeric(2)])
    }
    //#endregion infolists/text-entry/24
}

pub mod money {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/25
            TextEntry::new(Order::total).money("USD"),
            //#endregion infolists/text-entry/25
        ])
    }
}

pub mod money_with {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/money-with
            TextEntry::new(Order::total).money_with(|order: &Order| {
                match order.shipping_country.as_str() {
                    "United Kingdom" => "GBP".to_owned(),
                    "France" => "EUR".to_owned(),
                    _ => "USD".to_owned(),
                }
            }),
            //#endregion infolists/text-entry/money-with
        ])
    }
}

pub mod whole_money {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/whole-money
            TextEntry::new(Order::total).money("USD").numeric(0),
            //#endregion infolists/text-entry/whole-money
        ])
    }
}

pub mod locale {
    //#region infolists/text-entry/26
    use halogen::entries::{Infolist, TextEntry};

    use crate::models::Order;

    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([TextEntry::new(Order::total).money("EUR").locale("de-DE")])
    }
    //#endregion infolists/text-entry/26
}

pub mod phone {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/phone
    use halogen::schema::PhoneFormat;

    pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components([
            TextEntry::new(Customer::phone).phone(PhoneFormat::International)
        ])
    }
    //#endregion infolists/text-entry/phone
}

pub mod country_name {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/country-name
    pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components([TextEntry::new(Customer::country).country_name()])
    }
    //#endregion infolists/text-entry/country-name
}

pub mod currency_name {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([
            //#region infolists/text-entry/currency-name
            TextEntry::computed("currency", |_: &Order| String::from("USD"))
                .currency_name(),
            //#endregion infolists/text-entry/currency-name
        ])
    }
}

pub mod team {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<User>) -> Infolist<User> {
        infolist.components((
            //#region infolists/text-entry/language-and-time-zone
            TextEntry::new(User::locale).language_name(),
            TextEntry::new(User::timezone).time_zone_name(),
            //#endregion infolists/text-entry/language-and-time-zone
        ))
    }
}

pub mod list {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/27
    pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components([TextEntry::new(Customer::tags).list()])
    }
    //#endregion infolists/text-entry/27
}

pub mod avatar {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/avatar
    pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components([TextEntry::new(Customer::name).avatar()])
    }
    //#endregion infolists/text-entry/avatar
}

pub mod bulleted {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/28
    pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components([TextEntry::new(Customer::tags).bulleted()])
    }
    //#endregion infolists/text-entry/28
}

pub mod limited {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components([
            //#region infolists/text-entry/limit-list
            TextEntry::new(Customer::tags).limit_list(2),
            //#endregion infolists/text-entry/limit-list
        ])
    }
}

pub mod limit_list {
    use halogen::entries::*;
    use halogen::form::Form;
    use halogen::table::Table;

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
        }

        fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
            infolist.components([
                //#region infolists/text-entry/29
                TextEntry::relationship(Customer::orders, Order::number)
                    .label("Orders")
                    .badge()
                    .prefix("#")
                    .limit_list(5)
                    .expandable_limited_list(),
                //#endregion infolists/text-entry/29
            ])
        }
    }
}

pub mod separator {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/text-entry/30
            TextEntry::new(Product::keywords)
                .separator(",")
                .badge()
                .placeholder("No keywords"),
            //#endregion infolists/text-entry/30
        ])
    }
}

pub mod markdown {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/text-entry/31
    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([TextEntry::new(Order::notes).markdown().column_span_full()])
    }
    //#endregion infolists/text-entry/31
}

pub mod html {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/text-entry/32
            TextEntry::new(Product::description)
                .html()
                .placeholder("Not written yet")
                .column_span_full(),
            //#endregion infolists/text-entry/32
        ])
    }
}

pub mod attachments {
    use crate::models::*;
    use halogen::entries::*;
    use halogen::form::FileVisibility;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/text-entry/attachments
            TextEntry::new(Product::description)
                .html()
                .file_attachments_disk("s3")
                .file_attachments_visibility(FileVisibility::Public),
            //#endregion infolists/text-entry/attachments
        ])
    }
}

pub mod translated {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/text-entry/translated
            TextEntry::new(Product::summary).translatable(),
            //#endregion infolists/text-entry/translated
        ])
    }
}

pub mod textentryrelationship {
    use halogen::entries::*;
    use halogen::form::Form;
    use halogen::table::Table;

    use crate::models::*;

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
        }

        fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
            infolist.components([
                //#region infolists/text-entry/33
                TextEntry::relationship(Product::category, Category::name)
                    .label("Category"),
                //#endregion infolists/text-entry/33
            ])
        }
    }
}

pub mod peek {
    use halogen::entries::*;
    use halogen::form::Form;
    use halogen::table::Table;

    use crate::models::*;

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
            infolist.components([
                //#region infolists/text-entry/peek
                TextEntry::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .peek(),
                //#endregion infolists/text-entry/peek
            ])
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
        }
    }
}

pub mod peek_with {
    use halogen::entries::*;
    use halogen::form::Form;
    use halogen::table::Table;

    use crate::models::*;

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
            infolist.components([
                //#region infolists/text-entry/peek-with
                TextEntry::relationship(Order::customer, Customer::name)
                    .label("Customer")
                    .peek_with(|peek| peek.entry(Customer::email).entry(Customer::phone)),
                //#endregion infolists/text-entry/peek-with
            ])
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
        }
    }
}

pub mod textentrycomputed {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/text-entry/35
            TextEntry::computed("margin", |product: &Product| {
                product
                    .cost
                    .as_ref()
                    .map(|cost| product.price.clone() - cost.clone())
            })
            .money("USD")
            .placeholder("No cost set")
            .visible_for(ProductPolicy::view_cost),
            //#endregion infolists/text-entry/35
        ])
    }
}

pub mod loaded {
    //#region infolists/text-entry/delivery
    use std::collections::HashMap;

    use halogen::entries::{Infolist, TextEntry};
    use laravel::http::client;

    use crate::models::Order;

    pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components((
            TextEntry::new(Order::number),
            TextEntry::loaded(
                "delivery",
                |order: &Order| order.number.clone(),
                deliveries,
            )
            .placeholder("Not with the carrier"),
        ))
    }

    async fn deliveries(
        numbers: Vec<String>,
    ) -> laravel::Result<HashMap<String, String>> {
        let answers = client::post("https://api.carrier.example/tracking")
            .json(numbers)
            .ensure_successful()
            .await?
            .json()?;
        Ok(answers)
    }
    //#endregion infolists/text-entry/delivery
}

pub mod aggregates {
    use halogen::entries::{Infolist, TextEntry};
    use halogen::form::Form;
    use halogen::table::Table;

    use crate::models::{Order, OrderItem, OrderPolicy};

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        //#region infolists/text-entry/36
        fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
            infolist.components((
                TextEntry::count(Order::items).label("Order lines"),
                TextEntry::sum(Order::items, OrderItem::quantity).label("Units"),
                TextEntry::avg(Order::items, OrderItem::unit_price)
                    .label("Average line price")
                    .money("USD"),
                TextEntry::exists(Order::items).label("Has items"),
            ))
        }
        //#endregion infolists/text-entry/36

        fn form(form: Form<Order>) -> Form<Order> {
            form
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
        }
    }
}

pub mod divided {
    use crate::models::*;
    use halogen::entries::*;
    pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components([
            //#region infolists/text-entry/divided
            TextEntry::new(Product::stock)
                .numeric(1)
                .divide_by(12)
                .suffix(" dozen"),
            //#endregion infolists/text-entry/divided
        ])
    }
}
