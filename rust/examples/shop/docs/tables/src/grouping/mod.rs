//! The samples of docs/tables/grouping.md.

pub mod summaries;

pub mod offer_groups {
    //#region tables/grouping/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Group, Table, TextColumn};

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
            table
                .columns((
                    TextColumn::new(Order::number),
                    TextColumn::new(Order::total).money("USD"),
                ))
                .groups((
                    Group::new(Order::status),
                    Group::new(Order::shipping_country),
                ))
        }
    }
    //#endregion tables/grouping/1
}

pub mod group_label {
    use crate::models::*;
    use halogen::table::{Group, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/grouping/label
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .groups((Group::new(Order::shipping_country).label("Destination"),))
        //#endregion tables/grouping/label
    }
}

pub mod group_labels {
    use crate::models::*;
    use halogen::table::{Group, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/grouping/labels
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .groups((Group::new(Order::status).labels([
                (OrderStatus::Processing, "Being packed"),
                (OrderStatus::Pending, "Waiting for payment"),
                (OrderStatus::Shipped, "With the carrier"),
            ]),))
        //#endregion tables/grouping/labels
    }
}

pub mod group_days {
    use crate::models::*;
    use halogen::table::{Group, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/grouping/3
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .groups((Group::date(Order::placed_at)
                .label("Day placed")
                .descending(),))
        //#endregion tables/grouping/3
    }
}

pub mod group_related_record {
    use halogen::form::Form;
    use halogen::table::{Group, Table, TextColumn};

    use crate::models::*;

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form
        }

        fn table(table: Table<Product>) -> Table<Product> {
            //#region tables/grouping/2
            table
                .columns((
                    TextColumn::new(Product::name),
                    TextColumn::new(Product::price).money("USD"),
                ))
                .groups((Group::relationship(Product::category, Category::name),))
            //#endregion tables/grouping/2
        }
    }
}

pub mod group_start {
    use crate::models::*;
    use halogen::table::{Group, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/grouping/default
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .default_group(Group::new(Order::shipping_country))
        //#endregion tables/grouping/default
    }
}

pub mod group_collapsible {
    use crate::models::*;
    use halogen::table::{Group, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/grouping/collapsible
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .groups((Group::new(Order::shipping_country).collapsible(),))
        //#endregion tables/grouping/collapsible
    }
}

pub mod group_collapsed {
    use crate::models::*;
    use halogen::table::{Group, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        //#region tables/grouping/collapsed
        table
            .columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::total).money("USD"),
            ))
            .default_group(Group::new(Order::shipping_country).collapsed())
        //#endregion tables/grouping/collapsed
    }
}
