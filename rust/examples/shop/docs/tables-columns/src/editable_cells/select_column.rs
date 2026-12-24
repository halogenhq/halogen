//! The samples of docs/tables/editable-columns.md.

pub mod usage {
    //#region tables/editable-cells/select-column-1
    use halogen::HasOptions;
    use halogen::form::{Form, TextInput, ToggleButtons};
    use halogen::table::{SelectColumn, Table, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                ToggleButtons::new(Order::status).options(OrderStatus::options()),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((
                TextColumn::new(Order::number).searchable(),
                SelectColumn::new(Order::status)
                    .enum_options()
                    .width("10rem"),
            ))
        }
    }
    //#endregion tables/editable-cells/select-column-1
}

pub mod options_1 {
    use crate::models::{Order, OrderStatus};
    use halogen::table::{SelectColumn, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/editable-cells/select-column-4
            SelectColumn::new(Order::status).options([
                (OrderStatus::Pending, "Waiting for payment"),
                (OrderStatus::Processing, "Packing"),
                (OrderStatus::Shipped, "On its way"),
            ]),
            //#endregion tables/editable-cells/select-column-4
        ))
    }
}

pub mod swatch {
    use crate::models::Order;
    use halogen::HasColor;
    use halogen::table::{SelectColumn, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/editable-cells/select-column-swatch
            SelectColumn::new(Order::status)
                .enum_options()
                .color_with(|order: &Order| Some(order.status.color())),
            //#endregion tables/editable-cells/select-column-swatch
        ))
    }
}

pub mod disabled_options {
    use crate::models::Order;
    use halogen::table::{SelectColumn, Table};
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            //#region tables/editable-cells/select-column-5
            // An order ships through Mark as shipped, which also records when it left.
            SelectColumn::new(Order::status)
                .enum_options()
                .disabled_options_with(|value: &str| value == "shipped"),
            //#endregion tables/editable-cells/select-column-5
        ))
    }
}

pub mod selectcolumnrelationship {
    use crate::models::{Category, Product};
    use halogen::table::{SelectColumn, Table};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/editable-cells/select-column-7
            SelectColumn::relationship(Product::category_id, Category::name)
                .label("Category")
                .searchable_options(),
            //#endregion tables/editable-cells/select-column-7
        ))
    }
}

pub mod searchable_options {
    use crate::models::Customer;
    use halogen::table::{SelectColumn, Table};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/editable-cells/select-column-search
            SelectColumn::new(Customer::region)
                .options([
                    ("California", "California"),
                    ("New York", "New York"),
                    ("Texas", "Texas"),
                ])
                .searchable_options(),
            //#endregion tables/editable-cells/select-column-search
        ))
    }
}

pub mod placeholder {
    use crate::models::Customer;
    use halogen::table::{SelectColumn, Table};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/editable-cells/select-column-placeholder
            SelectColumn::new(Customer::region)
                .options([
                    ("California", "California"),
                    ("New York", "New York"),
                    ("Texas", "Texas"),
                ])
                .placeholder("No state"),
            //#endregion tables/editable-cells/select-column-placeholder
        ))
    }
}

pub mod without_selectable_placeholder {
    use crate::models::Customer;
    use halogen::table::{SelectColumn, Table};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            //#region tables/editable-cells/select-column-required
            SelectColumn::new(Customer::region)
                .options([
                    ("California", "California"),
                    ("New York", "New York"),
                    ("Texas", "Texas"),
                ])
                .without_selectable_placeholder(),
            //#endregion tables/editable-cells/select-column-required
        ))
    }
}
