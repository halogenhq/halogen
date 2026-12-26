//! The samples of docs/tables/text-column.md.

pub mod usage {
    //#region tables/text-column/text-formatting-1
    use halogen::table::{Table, TextColumn};

    use crate::models::Product;

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            TextColumn::new(Product::price).money("USD").numeric(0),
        ))
    }
    //#endregion tables/text-column/text-formatting-1
}

pub mod date {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([
            //#region tables/text-column/text-formatting-2
            TextColumn::new(Customer::created_at)
                .label("Customer since")
                .date(),
            //#endregion tables/text-column/text-formatting-2
        ])
    }
}

pub mod date_time {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-3
            TextColumn::new(Order::placed_at).date_time(),
            //#endregion tables/text-column/text-formatting-3
        ])
    }
}

pub mod time {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-4
            TextColumn::new(Order::placed_at).time(),
            //#endregion tables/text-column/text-formatting-4
        ])
    }
}

pub mod since {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-5
            TextColumn::new(Order::placed_at).since(),
            //#endregion tables/text-column/text-formatting-5
        ])
    }
}

pub mod date_style {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-6
            TextColumn::new(Order::placed_at)
                .date()
                .date_style(DateStyle::Long),
            //#endregion tables/text-column/text-formatting-6
        ])
    }
}

pub mod time_style {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-7
            TextColumn::new(Order::placed_at)
                .date_time()
                .time_style(DateStyle::Medium),
            //#endregion tables/text-column/text-formatting-7
        ])
    }
}

pub mod date_tooltip {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-8
            TextColumn::new(Order::placed_at).since().date_tooltip(),
            //#endregion tables/text-column/text-formatting-8
        ])
    }
}

pub mod date_time_tooltip {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-9
            TextColumn::new(Order::placed_at)
                .since()
                .date_time_tooltip(),
            //#endregion tables/text-column/text-formatting-9
        ])
    }
}

pub mod time_tooltip {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-10
            TextColumn::new(Order::placed_at).date().time_tooltip(),
            //#endregion tables/text-column/text-formatting-10
        ])
    }
}

pub mod since_tooltip {
    use crate::models::*;
    use halogen::table::*;
    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-11
            TextColumn::new(Order::placed_at)
                .date_time()
                .since_tooltip(),
            //#endregion tables/text-column/text-formatting-11
        ])
    }
}

pub mod timezone {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-12
            TextColumn::new(Order::shipped_at)
                .date_time()
                .timezone("Europe/Berlin"),
            //#endregion tables/text-column/text-formatting-12
        ])
    }
}

pub mod numeric {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            //#region tables/text-column/text-formatting-13
            TextColumn::new(Product::stock).numeric(0),
            //#endregion tables/text-column/text-formatting-13
        ))
    }
}

pub mod money {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            //#region tables/text-column/text-formatting-14
            TextColumn::new(Product::price).money("USD"),
            //#endregion tables/text-column/text-formatting-14
        ))
    }
}

pub mod money_with {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number),
            //#region tables/text-column/text-formatting-money-with
            TextColumn::new(Order::total).money_with(|order: &Order| {
                match order.shipping_country.as_str() {
                    "United Kingdom" => "GBP".to_owned(),
                    "France" => "EUR".to_owned(),
                    _ => "USD".to_owned(),
                }
            }),
            //#endregion tables/text-column/text-formatting-money-with
        ))
    }
}

pub mod divide {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            //#region tables/text-column/text-formatting-15
            TextColumn::new(Product::stock)
                .numeric(1)
                .divide_by(12)
                .suffix(" dozen"),
            //#endregion tables/text-column/text-formatting-15
        ))
    }
}

pub mod locale {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number),
            //#region tables/text-column/text-formatting-16
            TextColumn::new(Order::total).money("EUR").locale("de-DE"),
            //#endregion tables/text-column/text-formatting-16
        ))
    }
}

pub mod compact {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name),
            //#region tables/text-column/text-formatting-17
            TextColumn::new(Product::stock).numeric(0).compact(),
            //#endregion tables/text-column/text-formatting-17
        ))
    }
}

pub mod phone {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([
            //#region tables/text-column/text-formatting-phone
            TextColumn::new(Customer::phone).phone(PhoneFormat::International),
            //#endregion tables/text-column/text-formatting-phone
        ])
    }
}

pub mod country_name {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([
            //#region tables/text-column/text-formatting-country-name
            TextColumn::new(Customer::country).country_name(),
            //#endregion tables/text-column/text-formatting-country-name
        ])
    }
}

pub mod list {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/text-column/text-formatting-18
            TextColumn::new(Product::images).label("Files").list(),
            //#endregion tables/text-column/text-formatting-18
        ])
    }
}

pub mod bulleted {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/text-column/text-formatting-19
            TextColumn::new(Product::images).label("Files").bulleted(),
            //#endregion tables/text-column/text-formatting-19
        ])
    }
}

pub mod limit_list {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/text-column/text-formatting-20
            TextColumn::new(Product::images)
                .label("Files")
                .list()
                .limit_list(2),
            //#endregion tables/text-column/text-formatting-20
        ])
    }
}

pub mod expandable_limited_list {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/text-column/text-formatting-21
            TextColumn::new(Product::images)
                .list()
                .limit_list(2)
                .expandable_limited_list(),
            //#endregion tables/text-column/text-formatting-21
        ])
    }
}

pub mod separator {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-22
            TextColumn::new(Order::notes).separator(";").badge(),
            //#endregion tables/text-column/text-formatting-22
        ])
    }
}

pub mod markdown {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-23
            TextColumn::new(Order::notes).markdown().line_clamp(2),
            //#endregion tables/text-column/text-formatting-23
        ])
    }
}

pub mod html {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/text-column/text-formatting-24
            TextColumn::new(Product::description).html().line_clamp(3),
            //#endregion tables/text-column/text-formatting-24
        ])
    }
}

pub mod team {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<User>) -> Table<User> {
        table.columns((
            //#region tables/text-column/text-formatting-team
            TextColumn::new(User::locale).language_name(),
            TextColumn::new(User::timezone).time_zone_name(),
            //#endregion tables/text-column/text-formatting-team
        ))
    }
}

pub mod currency {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/text-column/text-formatting-currency
            TextColumn::computed("currency", |_: &Order| String::from("USD"))
                .currency_name(),
            //#endregion tables/text-column/text-formatting-currency
        ])
    }
}
