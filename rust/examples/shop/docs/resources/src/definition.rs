//! The samples of docs/rust/resources/definition.md.

pub mod usage {
    //#region resources/definition/1
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Icon, Width};

    use crate::admin::Department;
    use crate::models::{Customer, Order, OrderPolicy};

    /// The customers' orders, which the team ships from the list.
    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        version = Order::lock_version,
        navigation_icon = Icon::ShoppingCart,
        navigation_group = Department::Sales,
        navigation_sort = 1,
        max_content_width = Width::Full,
        globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20)
                    .unique(),
                Select::relationship(Order::customer_id, Customer::name)
                    .searchable()
                    .required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).sortable().searchable(),))
        }
    }
    //#endregion resources/definition/1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}
