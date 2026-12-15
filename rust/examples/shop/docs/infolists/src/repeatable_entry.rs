//! The samples of docs/rust/infolists/repeatable-entry.md.

pub mod usage {
    use halogen::entries::{
        Alignment, Infolist, RepeatableEntry, TableColumn, TextEntry,
    };
    use halogen::form::Form;
    use halogen::table::Table;
    use halogen::{HasColor, HasOptions};

    use crate::models::{Customer, CustomerPolicy, Order, OrderStatus};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
        }

        //#region infolists/repeatable-entry/1
        fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
            infolist.components((
                TextEntry::new(Customer::name).column_span_full(),
                RepeatableEntry::relationship(Customer::orders)
                    .label("Orders")
                    .placeholder("No orders yet")
                    .schema((
                        TextEntry::new(Order::number).prefix("#"),
                        TextEntry::new(Order::status)
                            .badge()
                            .labels(OrderStatus::options())
                            .colors(OrderStatus::colors()),
                        TextEntry::new(Order::total).money("USD"),
                        TextEntry::new(Order::placed_at).date(),
                    ))
                    .table([
                        TableColumn::new("Order"),
                        TableColumn::new("Status"),
                        TableColumn::new("Total")
                            .alignment(Alignment::End)
                            .width("8rem"),
                        TableColumn::new("Placed"),
                    ])
                    .column_span_full(),
            ))
        }
        //#endregion infolists/repeatable-entry/1
    }
}

pub mod repeatableentrynew {
    //#region infolists/repeatable-entry/3
    use serde::{Deserialize, Serialize};

    #[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
    pub struct Address {
        pub label: String,
        pub street: String,
        pub city: String,
        #[serde(default)]
        pub postal_code: Option<String>,
        pub country: String,
        #[serde(default)]
        pub primary: bool,
    }
    //#endregion infolists/repeatable-entry/3
}

pub mod repeatableentrynew_2 {
    //#region infolists/repeatable-entry/4
    use halogen::entries::{IconEntry, Infolist, RepeatableEntry, TextEntry};
    use halogen::table::FontWeight;

    use crate::models::{Address, Customer};

    pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components((RepeatableEntry::new(Customer::addresses)
            .label("Addresses")
            .placeholder("No addresses")
            .grid(2)
            .columns(2)
            .schema((
                TextEntry::new(Address::label)
                    .hidden_label()
                    .weight(FontWeight::Medium),
                IconEntry::new(Address::primary)
                    .boolean()
                    .labels([(true, "Primary"), (false, "Other")])
                    .icon_only(),
                TextEntry::new(Address::street).column_span_full(),
                TextEntry::new(Address::city),
                TextEntry::new(Address::country),
            ))
            .column_span_full(),))
    }
    //#endregion infolists/repeatable-entry/4
}

pub mod without_container {
    use crate::models::*;
    use halogen::entries::*;
    //#region infolists/repeatable-entry/7
    pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components((RepeatableEntry::new(Customer::addresses)
            .label("Addresses")
            .schema((
                TextEntry::new(Address::label),
                TextEntry::new(Address::street),
            ))
            .without_container()
            .column_span_full(),))
    }
    //#endregion infolists/repeatable-entry/7
}

pub mod max_items_processing {
    use crate::models::*;
    use halogen::entries::*;
    fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components((
            //#region infolists/repeatable-entry/9
            RepeatableEntry::relationship(Order::items)
                .schema((
                    TextEntry::new(OrderItem::quantity),
                    TextEntry::new(OrderItem::unit_price).money("USD"),
                ))
                .max_items_for_processing(100),
            //#endregion infolists/repeatable-entry/9
        ))
    }
}
