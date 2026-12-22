//! The samples of docs/tables/tabs-and-saved-views.md.

pub mod add_tabs {
    //#region tables/saved-views/tabs-1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Tab, Table, TextColumn};
    use halogen::{Color, Icon};

    use crate::models::{Order, OrderPolicy, OrderStatus};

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
            table.columns((TextColumn::new(Order::number),)).tabs([
                Tab::new("all"),
                Tab::new("pending")
                    .icon(Icon::Clock)
                    .filter(Order::status, OrderStatus::Pending)
                    .badge_count()
                    .badge_color(Color::Warning),
                Tab::new("processing")
                    .icon(Icon::Package)
                    .filter(Order::status, OrderStatus::Processing)
                    .badge_count()
                    .badge_color(Color::Info),
                Tab::new("shipped")
                    .icon(Icon::Truck)
                    .filter(Order::status, OrderStatus::Shipped),
            ])
        }
    }
    //#endregion tables/saved-views/tabs-1
}

pub mod keep_records_condition {
    use crate::models::*;
    use halogen::table::*;
    fn tabs() -> Vec<Tab<Order>> {
        vec![
            //#region tables/saved-views/tabs-2
            Tab::new("to_ship")
                .label("To ship")
                .constraint(
                    Order::status,
                    Is::OneOf(vec![OrderStatus::Pending, OrderStatus::Processing]),
                )
                .constraint(Order::shipped_at, Is::Null)
                .badge_count(),
            //#endregion tables/saved-views/tabs-2
        ]
    }
}

pub mod keep_records_through_a_closure {
    //#region tables/saved-views/tabs-3
    use halogen::form::{Form, TextInput};
    use halogen::table::{Is, Tab, Table, TextColumn};
    use halogen::{Color, Icon};
    use laravel::db::Builder;
    use laravel::time::{Timestamp, ToSpan};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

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
            table.columns((TextColumn::new(Order::number),)).tabs([
                Tab::new("all"),
                // Open orders placed more than three days ago, which the team ships first.
                Tab::new("late")
                    .icon(Icon::AlarmClock)
                    .constraint(Order::shipped_at, Is::Null)
                    .query_with(|query: Builder<Order>, _user: &User| {
                        query
                            .filter(
                                Order::status.is_in([
                                    OrderStatus::Pending,
                                    OrderStatus::Processing,
                                ]),
                            )
                            .filter(Order::placed_at.lt(Timestamp::now() - 3.days()))
                    })
                    .badge_count()
                    .badge_color(Color::Danger),
            ])
        }
    }
    //#endregion tables/saved-views/tabs-3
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
