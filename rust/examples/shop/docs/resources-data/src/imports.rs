//! The samples of docs/rust/resources/imports.md.

pub mod update_matching_records_only {
    //#region resources/imports/2
    use halogen::form::{Form, TextInput};
    use halogen::import::{ImportAction, ImportColumn};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        /// The supplier's price list, which writes `1.299,50` for 1,299.50.
        fn import(action: ImportAction<Product>) -> ImportAction<Product> {
            action
                .columns([
                    ImportColumn::new(Product::sku)
                        .label("SKU")
                        .required_mapping()
                        .guess(["Item number"]),
                    ImportColumn::new(Product::price)
                        .cast_with(|cell| Some(cell.replace('.', "").replace(',', "."))),
                    ImportColumn::new(Product::stock)
                        .guess(["Available", "Qty"])
                        .ignore_blank_state(),
                ])
                .resolve_record(Product::sku)
                .update_only()
                .header_offset(2)
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                TextInput::new(Product::sku)
                    .required()
                    .max_length(32)
                    .unique(),
                TextInput::new(Product::price)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                TextInput::new(Product::stock).min_value(0),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion resources/imports/2
}

pub mod import_related_rows {
    //#region resources/imports/3
    use halogen::form::{DateTimePicker, Form, TextInput};
    use halogen::import::{ImportAction, ImportColumn};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order};

    #[halogen::relation_manager(
        relationship = Customer::orders,
        record_title_attribute = Order::number
    )]
    impl halogen::RelationManagerHooks for OrdersRelationManager {
        fn import(action: ImportAction<Order>) -> ImportAction<Order> {
            action.columns([
                ImportColumn::new(Order::number).required_mapping(),
                ImportColumn::new(Order::total).required_mapping(),
                ImportColumn::new(Order::shipping_country).required_mapping(),
                ImportColumn::new(Order::placed_at).required_mapping(),
            ])
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                TextInput::new(Order::total).required(),
                TextInput::new(Order::shipping_country).required(),
                DateTimePicker::new(Order::placed_at).required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion resources/imports/3
}

pub mod collect_import_options {
    //#region resources/imports/4
    use halogen::form::{Form, Slider, TextInput};
    use halogen::import::{ImportAction, ImportColumn};
    use halogen::table::{Table, TextColumn};
    use serde::{Deserialize, Serialize};

    use crate::models::{Customer, CustomerPolicy};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct CustomerImportOptions {
        /// The percent off every order of the customers that the file adds.
        pub discount: i32,
    }

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
            action
                .columns([
                    ImportColumn::new(Customer::name).required_mapping(),
                    ImportColumn::new(Customer::email).required_mapping(),
                    ImportColumn::new(Customer::country).required_mapping(),
                ])
                .resolve_record(Customer::email)
                .fill_on_create_with(
                    Customer::discount,
                    |options: &CustomerImportOptions| options.discount,
                )
                .options::<CustomerImportOptions>((Slider::new(
                    CustomerImportOptions::discount,
                )
                .max_value(30)
                .step(5)
                .helper_text(
                    "Percent off every order of the customers that the file adds.",
                ),))
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::country).required().max_length(100),
                Slider::new(Customer::discount).max_value(30).step(5),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
    //#endregion resources/imports/4
}
