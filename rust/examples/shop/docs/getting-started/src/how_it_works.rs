//! The samples of docs/getting-started/how-it-works.md.

pub mod declarations_produce_descriptions {
    //#region getting-started/how-it-works/schema-and-renderers-1
    use halogen::form::{Form, Select, TextInput};

    use crate::models::{Category, Product};

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::sku)
                .label("SKU")
                .required()
                .max_length(32),
            Select::relationship(Product::category_id, Category::name)
                .label("Category")
                .searchable()
                .required(),
        ))
    }
    //#endregion getting-started/how-it-works/schema-and-renderers-1
}

pub mod typed_columns {
    //#region getting-started/how-it-works/type-safety-1
    use halogen::form::{Form, TextInput, Toggle};

    use crate::models::Product;

    pub fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::sku).required().max_length(32),
            TextInput::new(Product::stock).min_value(0).suffix("units"),
            Toggle::new(Product::featured),
        ))
    }
    //#endregion getting-started/how-it-works/type-safety-1
}

pub mod hooks_write_events {
    //#region getting-started/how-it-works/writes-1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        /// An order that left the warehouse stays on the books: cancel it instead.
        async fn before_delete(order: &Order, _user: &User) -> laravel::Result<()> {
            if !order.status.is_open() {
                return Err(laravel::abort_with(
                    409,
                    format!("Order #{} has shipped. Cancel it instead.", order.number),
                ));
            }
            Ok(())
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion getting-started/how-it-works/writes-1
}
