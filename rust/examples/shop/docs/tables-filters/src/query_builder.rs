//! The samples of docs/rust/tables/query-builder.md.

pub mod usage {
    //#region tables/query-builder/1
    use halogen::HasOptions;
    use halogen::form::{Form, TextInput};
    use halogen::table::{
        DateConstraint, NumberConstraint, QueryBuilder, RelationshipConstraint,
        SelectConstraint, Table, TextColumn, TextConstraint,
    };

    use crate::models::{Order, OrderPolicy, OrderStatus};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns((TextColumn::new(Order::number).searchable(),))
                .filters((QueryBuilder::new().label("Segment").constraints((
                    TextConstraint::new(Order::shipping_country).label("Ships to"),
                    NumberConstraint::new(Order::total),
                    SelectConstraint::new(Order::status).options(OrderStatus::options()),
                    DateConstraint::new(Order::placed_at).label("Placed"),
                    DateConstraint::new(Order::shipped_at).label("Shipped"),
                    RelationshipConstraint::new(Order::items),
                )),))
        }
    }
    //#endregion tables/query-builder/1
}

pub mod max_depth {
    use crate::models::{Order, OrderStatus};
    use halogen::HasOptions;
    use halogen::table::{QueryBuilder, SelectConstraint, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.filters((
            //#region tables/query-builder/3
            QueryBuilder::<Order>::new()
                .constraints((
                    SelectConstraint::new(Order::status).options(OrderStatus::options()),
                ))
                .max_rules(10)
                .max_depth(2),
            //#endregion tables/query-builder/3
        ))
    }
}

pub mod textconstraint {
    use crate::models::Customer;
    use halogen::table::{TextConstraint, TextOperator};
    fn main() {
        //#region tables/query-builder/4
        // The customers of one company, by their email's domain.
        TextConstraint::<Customer>::new(Customer::email)
            .operators([TextOperator::EndsWith, TextOperator::Equals]);
        //#endregion tables/query-builder/4
    }
}

pub mod booleanconstraint {
    use crate::models::Product;
    use halogen::table::BooleanConstraint;
    fn main() {
        //#region tables/query-builder/5
        BooleanConstraint::<Product>::new(Product::featured).label("On the home page");
        //#endregion tables/query-builder/5
    }
}
