//! The samples of docs/tables/query-builder.md.

pub mod usage {
    //#region tables/filters/query-builder-1
    use halogen::HasOptions;
    use halogen::form::{Form, TextInput};
    use halogen::table::{
        DateConstraint, QueryBuilder, SelectConstraint, Table, TextColumn, TextConstraint,
    };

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
                .columns((TextColumn::new(Order::number),))
                .filters((QueryBuilder::new().label("Rules").constraints((
                    TextConstraint::new(Order::shipping_country).label("Ships to"),
                    SelectConstraint::new(Order::status).options(OrderStatus::options()),
                    DateConstraint::new(Order::placed_at).label("Placed"),
                )),))
        }
    }
    //#endregion tables/filters/query-builder-1
}

pub mod textconstraint {
    use crate::models::*;
    use halogen::table::{QueryBuilder, Table, TextColumn, TextConstraint};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table
            .columns((TextColumn::new(Customer::name),))
            .filters((QueryBuilder::new().constraints((
                //#region tables/query-builder/text
                TextConstraint::new(Customer::email),
                //#endregion tables/query-builder/text
            )),))
    }
}

pub mod operators {
    use crate::models::*;
    use halogen::table::{QueryBuilder, Table, TextColumn, TextConstraint, TextOperator};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table
            .columns((TextColumn::new(Customer::name),))
            .filters((QueryBuilder::new().constraints((
                //#region tables/filters/query-builder-4
                TextConstraint::new(Customer::email)
                    .operators([TextOperator::EndsWith, TextOperator::Equals]),
                //#endregion tables/filters/query-builder-4
            )),))
    }
}

pub mod numberconstraint {
    use crate::models::*;
    use halogen::table::{NumberConstraint, QueryBuilder, Table, TextColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name),))
            .filters((QueryBuilder::new().constraints((
                //#region tables/query-builder/number
                NumberConstraint::new(Product::stock),
                //#endregion tables/query-builder/number
            )),))
    }
}

pub mod dateconstraint {
    use crate::models::*;
    use halogen::table::{DateConstraint, QueryBuilder, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number),))
            .filters((QueryBuilder::new().constraints((
                //#region tables/query-builder/date
                DateConstraint::new(Order::placed_at).label("Placed"),
                //#endregion tables/query-builder/date
            )),))
    }
}

pub mod booleanconstraint {
    use crate::models::*;
    use halogen::table::{BooleanConstraint, QueryBuilder, Table, TextColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name),))
            .filters((QueryBuilder::new().constraints((
                //#region tables/filters/query-builder-5
                BooleanConstraint::new(Product::featured).label("Home page"),
                //#endregion tables/filters/query-builder-5
            )),))
    }
}

pub mod selectconstraint {
    use crate::models::*;
    use halogen::table::{QueryBuilder, SelectConstraint, Table, TextColumn};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number),))
            .filters((QueryBuilder::new().constraints((
                //#region tables/query-builder/select
                SelectConstraint::new(Order::status).options([
                    (OrderStatus::Pending, "Waiting for payment"),
                    (OrderStatus::Processing, "Being packed"),
                ]),
                //#endregion tables/query-builder/select
            )),))
    }
}

pub mod relationshipconstraint {
    use halogen::form::Form;
    use halogen::table::{QueryBuilder, RelationshipConstraint, Table, TextColumn};

    use crate::models::*;

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name),)).filters((
                QueryBuilder::new().constraints((
                    //#region tables/query-builder/relationship
                    RelationshipConstraint::new(Customer::orders),
                    //#endregion tables/query-builder/relationship
                )),
            ))
        }
    }
}

pub mod nullable {
    use crate::models::*;
    use halogen::table::{QueryBuilder, SelectConstraint, Table, TextColumn};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table
            .columns((TextColumn::new(Customer::name),))
            .filters((QueryBuilder::new().constraints((
                //#region tables/query-builder/nullable
                SelectConstraint::new(Customer::region)
                    .options([("CA", "California"), ("NY", "New York")])
                    .nullable(),
                //#endregion tables/query-builder/nullable
            )),))
    }
}

pub mod max_depth {
    use crate::models::*;
    use halogen::table::{
        BooleanConstraint, NumberConstraint, QueryBuilder, Table, TextColumn,
    };
    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),)).filters((
            //#region tables/filters/query-builder-3
            QueryBuilder::new()
                .constraints((
                    NumberConstraint::new(Product::stock),
                    BooleanConstraint::new(Product::featured),
                ))
                .max_rules(10)
                .max_depth(2),
            //#endregion tables/filters/query-builder-3
        ))
    }
}
