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
