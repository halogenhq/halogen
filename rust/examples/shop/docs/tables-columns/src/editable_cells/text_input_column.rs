//! The samples of docs/tables/editable-columns.md.

pub mod usage {
    //#region tables/editable-cells/text-input-column-1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn, TextInputColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                TextInput::new(Product::stock).min_value(0).suffix("units"),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                TextInputColumn::new(Product::stock)
                    .suffix("units")
                    .width("8rem"),
            ))
        }
    }
    //#endregion tables/editable-cells/text-input-column-1
}

pub mod email {
    use crate::models::Customer;
    use halogen::table::{Table, TextInputColumn};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([
            //#region tables/editable-cells/text-input-column-4
            TextInputColumn::new(Customer::email).email(),
            //#endregion tables/editable-cells/text-input-column-4
        ])
    }
}

pub mod input_mode {
    use crate::models::Customer;
    use halogen::schema::InputMode;
    use halogen::table::{Table, TextInputColumn};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([
            //#region tables/editable-cells/text-input-column-5
            TextInputColumn::new(Customer::phone)
                .input_mode(InputMode::Tel)
                .placeholder("No phone"),
            //#endregion tables/editable-cells/text-input-column-5
        ])
    }
}

pub mod step {
    use crate::models::Product;
    use halogen::table::{Table, TextInputColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/editable-cells/text-input-column-6
            TextInputColumn::new(Product::stock).step(10),
            //#endregion tables/editable-cells/text-input-column-6
        ])
    }
}

pub mod prefix {
    use crate::models::Product;
    use halogen::table::{Table, TextInputColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/editable-cells/text-input-column-7
            TextInputColumn::new(Product::price)
                .prefix("$")
                .width("9rem"),
            //#endregion tables/editable-cells/text-input-column-7
        ])
    }
}

pub mod suffix_icon {
    use crate::models::Customer;
    use halogen::table::{Table, TextInputColumn};
    use halogen::{Color, Icon};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([
            //#region tables/editable-cells/text-input-column-8
            TextInputColumn::new(Customer::email)
                .email()
                .suffix_icon(Icon::Mail)
                .suffix_icon_color(Color::Gray),
            //#endregion tables/editable-cells/text-input-column-8
        ])
    }
}

pub mod prefix_icon {
    use crate::models::Customer;
    use halogen::table::{Table, TextInputColumn};
    use halogen::{Color, Icon};
    pub fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([
            //#region tables/editable-cells/text-input-column-prefix-icon
            TextInputColumn::new(Customer::phone)
                .prefix_icon(Icon::Phone)
                .prefix_icon_color(Color::Primary),
            //#endregion tables/editable-cells/text-input-column-prefix-icon
        ])
    }
}
