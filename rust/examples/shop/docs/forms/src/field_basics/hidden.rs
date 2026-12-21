//! The samples of docs/forms/field-basics.md.

pub mod usage {
    //#region forms/field-basics/hidden-1
    use halogen::form::{DateTimePicker, Form, Hidden, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order, OrderPolicy, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                // Whoever enters an order by phone took it.
                Hidden::fill_on_create(Order::user_id, |user: &User| user.id),
                TextInput::new(Order::number)
                    .required()
                    .max_length(20)
                    .unique(),
                Select::relationship(Order::customer_id, Customer::name).required(),
                TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion forms/field-basics/hidden-1
}

pub mod hiddennew {
    use crate::models::Product;
    use halogen::form::{FileUpload, Form, Hidden};
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            //#region forms/field-basics/hidden-2
            FileUpload::new(Product::manual)
                .accepted_file_types(["application/pdf"])
                .store_file_names_in(Product::manual_name),
            Hidden::new(Product::manual_name),
            //#endregion forms/field-basics/hidden-2
        ))
    }
}

pub mod default {
    use crate::models::{Order, ShippingMethod};
    use halogen::form::{Form, Hidden};
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            //#region forms/field-basics/hidden-3
            // The counter's form takes orders that the customer collects.
            Hidden::new(Order::shipping_method).default(ShippingMethod::Pickup),
            //#endregion forms/field-basics/hidden-3
        ))
    }
}
