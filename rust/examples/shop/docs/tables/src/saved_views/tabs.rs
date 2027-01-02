//! The samples of docs/tables/tabs-and-saved-views.md.

pub mod add_tabs {
    //#region tables/saved-views/tabs-1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Tab, Table, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required()])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns([TextColumn::new(Order::number).searchable()])
                .tabs([
                    Tab::new("all"),
                    Tab::new("pending").filter(Order::status, OrderStatus::Pending),
                    Tab::new("shipped").filter(Order::status, OrderStatus::Shipped),
                ])
        }
    }
    //#endregion tables/saved-views/tabs-1
}

pub mod badges {
    use crate::models::*;
    use halogen::table::*;
    use halogen::{Color, Icon};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)]).tabs([
            Tab::new("all"),
            //#region tables/saved-views/tabs-badge
            Tab::new("pending")
                .filter(Order::status, OrderStatus::Pending)
                .icon(Icon::Clock)
                .badge_count()
                .badge_color(Color::Warning),
            //#endregion tables/saved-views/tabs-badge
        ])
    }
}

pub mod keep_records_condition {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)]).tabs([
            //#region tables/saved-views/tabs-2
            Tab::new("to_ship")
                .label("Waiting to ship")
                .constraint(
                    Order::status,
                    Is::OneOf(vec![OrderStatus::Pending, OrderStatus::Processing]),
                )
                .constraint(Order::shipped_at, Is::Null),
            //#endregion tables/saved-views/tabs-2
        ])
    }
}

pub mod keep_records_past_a_bound {
    use crate::models::*;
    use halogen::table::*;
    use laravel::numeric::Decimal;
    fn tabs() -> Vec<Tab<Order>> {
        vec![
            //#region tables/saved-views/tabs-bounds
            Tab::new("medium")
                .label("$100 to $500")
                .constraint(Order::total, Is::AtLeast(Decimal::from(100)))
                .constraint(Order::total, Is::Below(Decimal::from(500))),
            Tab::new("large")
                .label("$500 and more")
                .constraint(Order::total, Is::AtLeast(Decimal::from(500))),
            //#endregion tables/saved-views/tabs-bounds
        ]
    }
}

pub mod keep_records_through_a_closure {
    use crate::models::*;
    use halogen::table::*;
    use laravel::db::Builder;
    use laravel::time::{Timestamp, ToSpan};
    fn tabs() -> Vec<Tab<Order>> {
        vec![
            //#region tables/saved-views/tabs-3
            Tab::new("late")
                .constraint(Order::shipped_at, Is::Null)
                .scope(|query: Builder<Order>| {
                    query.filter(Order::placed_at.lt(Timestamp::now() - 3.days()))
                }),
            //#endregion tables/saved-views/tabs-3
        ]
    }
}

pub mod open_another_tab_first {
    use halogen::form::Form;
    use halogen::table::{Tab, Table, TextColumn};

    use crate::models::*;

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form
        }

        //#region tables/saved-views/tabs-4
        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns((
                    TextColumn::new(Order::number),
                    TextColumn::new(Order::status),
                ))
                .tabs([
                    Tab::new("pending").filter(Order::status, OrderStatus::Pending),
                    Tab::new("all"),
                ])
                .default_tab("all")
        }
        //#endregion tables/saved-views/tabs-4
    }
}

pub mod show_to_some_users {
    use crate::models::*;
    use halogen::table::*;
    fn tabs() -> Vec<Tab<Product>> {
        vec![
            //#region tables/saved-views/tabs-visible-for
            Tab::new("missing_cost")
                .filter(Product::cost, None)
                .visible_for(ProductPolicy::view_cost),
            //#endregion tables/saved-views/tabs-visible-for
        ]
    }
}
