//! The samples of docs/forms/hidden.md.

pub mod usage {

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
                //#region forms/field-basics/hidden-1
                Hidden::fill_on_create(Order::user_id, |user: &User| user.id),
                //#endregion forms/field-basics/hidden-1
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
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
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
    //#region forms/field-basics/hidden-3
    use halogen::form::{Form, Hidden};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, ShippingMethod};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([
                Hidden::new(Order::shipping_method).default(ShippingMethod::Pickup)
            ])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }
    }
    //#endregion forms/field-basics/hidden-3
}

pub mod notes {
    use crate::models::{Order, User};
    use halogen::form::{Form, Hidden};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components([
            //#region forms/hidden/notes
            Hidden::new(Order::notes)
                .default_with(async |user: &User| Ok(format!("Taken by {}", user.name))),
            //#endregion forms/hidden/notes
        ])
    }
}
