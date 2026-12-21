//! The samples of docs/tables/grouping.md.

pub mod summaries;

pub mod offer_groups {
    //#region tables/grouping/1
    use halogen::HasOptions;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Group, Table, TextColumn};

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
            table
                .columns((
                    TextColumn::new(Order::number),
                    TextColumn::new(Order::placed_at).date_time().sortable(),
                ))
                .groups((
                    Group::new(Order::status)
                        .labels(OrderStatus::options())
                        .collapsible(),
                    Group::date(Order::placed_at)
                        .label("Day placed")
                        .descending(),
                ))
        }
    }
    //#endregion tables/grouping/1
}

pub mod group_related_record {
    //#region tables/grouping/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Group, Table, TextColumn};

    use crate::models::{Category, Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((
                    TextColumn::new(Product::name).sortable(),
                    TextColumn::new(Product::price).money("USD"),
                ))
                .groups((
                    Group::relationship(Product::category, Category::name).collapsible(),
                ))
        }
    }
    //#endregion tables/grouping/2
}

pub mod group_start {
    //#region tables/grouping/3
    use halogen::table::{Group, Table, TextColumn};

    use crate::models::*;

    pub fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::placed_at).date_time(),
            ))
            .default_group(
                Group::date(Order::placed_at)
                    .label("Day placed")
                    .descending(),
            )
    }
    //#endregion tables/grouping/3
}
