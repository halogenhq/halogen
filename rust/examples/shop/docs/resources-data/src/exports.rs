//! The samples of docs/resources/exporting.md and importing.md.

pub mod offer_export {
    //#region resources/exports/1
    use halogen::export::ExportAction;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name)
                    .description(Product::sku)
                    .searchable(),
                TextColumn::relationship(Product::category, Category::name)
                    .label("Category"),
                TextColumn::new(Product::price).money("USD").sortable(),
                TextColumn::new(Product::stock).numeric(0).sortable(),
            ))
        }
    }
    //#endregion resources/exports/1
}

pub mod select_data_formatting {
    use halogen::HasLabel;
    use halogen::export::{ExportAction, ExportColumn};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, OrderItem, Product, ProductPolicy, ProductStatus};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        //#region resources/exports/2
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action.columns((
                ExportColumn::new(Product::sku).label("SKU"),
                ExportColumn::relationship(Product::category, Category::name)
                    .label("Category"),
                ExportColumn::new(Product::price).prefix("$"),
                ExportColumn::new(Product::status).format_with(
                    |status: ProductStatus| status.label().text().to_uppercase(),
                ),
                ExportColumn::sum(Product::order_items, OrderItem::quantity)
                    .label("Units sold"),
                ExportColumn::new(Product::description).limit(200),
            ))
        }
        //#endregion resources/exports/2

        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).searchable()])
        }
    }
}

pub mod offer_workbook_output {
    use halogen::export::{Csv, ExportAction, Xlsx};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(model = Product, policy = ProductPolicy, record_title_attribute = Product::name)]
    impl halogen::ResourceHooks for ProductResource {
        //#region resources/exports/3
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action.formats((Xlsx, Csv))
        }
        //#endregion resources/exports/3
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }
        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).searchable()])
        }
    }
}

pub mod write_format_own_2 {
    use halogen::export::{Csv, ExportAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::exports::JsonLines;
    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(model = Product, policy = ProductPolicy, record_title_attribute = Product::name)]
    impl halogen::ResourceHooks for ProductResource {
        //#region resources/exports/5
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action.formats((Csv, JsonLines))
        }
        //#endregion resources/exports/5
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }
        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).searchable()])
        }
    }
}

pub mod export_selected_records {
    use halogen::action::{BulkActions, DeleteBulkAction};
    use halogen::export::{ExportAction, ExportBulkAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(model = Product, policy = ProductPolicy, record_title_attribute = Product::name)]
    impl halogen::ResourceHooks for ProductResource {
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action
        }
        //#region resources/exports/6
        fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
            actions.add::<ExportBulkAction>().add::<DeleteBulkAction>()
        }
        //#endregion resources/exports/6
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }
        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).searchable()])
        }
    }
}

pub mod authorize_every_stage {
    //#region resources/exports/7
    use laravel::auth::{Access, policy};

    use crate::models::User;

    pub struct CustomerPolicy;

    #[policy]
    impl CustomerPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn export(user: &User) -> Access {
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin exports the customers.")
            }
        }
    }
    //#endregion resources/exports/7
}

pub mod export_relationship {
    use halogen::export::{ExportAction, ExportColumn};
    use halogen::form::{DateTimePicker, Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order};

    #[halogen::relation_manager(
        relationship = Customer::orders,
        record_title_attribute = Order::number
    )]
    impl halogen::RelationManagerHooks for OrdersRelationManager {
        //#region resources/exports/8
        fn export(action: ExportAction<Order>) -> ExportAction<Order> {
            action.columns((
                ExportColumn::new(Order::placed_at),
                ExportColumn::new(Order::total),
            ))
        }
        //#endregion resources/exports/8

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                TextInput::new(Order::total).required(),
                TextInput::new(Order::shipping_country).required(),
                DateTimePicker::new(Order::placed_at).required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
}

pub mod collect_export_options {
    use halogen::export::{ExportAction, ExportColumn};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::{Product, ProductPolicy};

    //#region resources/exports/9
    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct PriceListOptions {
        /// The percent that the list takes off each price, for a wholesale customer.
        pub discount: i32,
    }

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action
                .columns([ExportColumn::new(Product::price).format_with_options(
                    |price: Decimal, options: &PriceListOptions| {
                        let factor =
                            Decimal::from(100 - options.discount) / Decimal::from(100);
                        (price * factor).round(2).to_string()
                    },
                )])
                .options::<PriceListOptions>([TextInput::new(PriceListOptions::discount)
                    .suffix("%")
                    .required()
                    .min_value(0)
                    .max_value(50)
                    .default(0)])
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                TextColumn::new(Product::price).money("USD"),
            ))
        }
    }
    //#endregion resources/exports/9
}

pub mod import_customers {
    //#region resources/exports/imports-1
    use halogen::form::{Form, TextInput};
    use halogen::import::{ImportAction, ImportColumn};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
            action
                .columns([
                    ImportColumn::new(Customer::name)
                        .required_mapping()
                        .example("Olivia Martin"),
                    ImportColumn::new(Customer::email)
                        .required_mapping()
                        .guess(["E-mail", "Email address"])
                        .example("olivia@example.com"),
                    ImportColumn::new(Customer::phone)
                        .sensitive()
                        .ignore_blank_state(),
                    ImportColumn::new(Customer::country)
                        .required_mapping()
                        .example("Canada"),
                ])
                .resolve_record(Customer::email)
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::phone).tel(),
                TextInput::new(Customer::country).required().max_length(100),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name).searchable(),
                TextColumn::new(Customer::email),
            ))
        }
    }
    //#endregion resources/exports/imports-1
}

pub mod update_matching_records_only {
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
        //#region resources/exports/imports-2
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
        //#endregion resources/exports/imports-2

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
            table.columns([TextColumn::new(Product::name).searchable()])
        }
    }
}

pub mod import_related_rows {
    use halogen::form::{DateTimePicker, Form, TextInput};
    use halogen::import::{ImportAction, ImportColumn};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order};

    #[halogen::relation_manager(
        relationship = Customer::orders,
        record_title_attribute = Order::number
    )]
    impl halogen::RelationManagerHooks for OrdersRelationManager {
        //#region resources/exports/imports-3
        fn import(action: ImportAction<Order>) -> ImportAction<Order> {
            action.columns([
                ImportColumn::new(Order::number).required_mapping(),
                ImportColumn::new(Order::total).required_mapping(),
                ImportColumn::new(Order::shipping_country).required_mapping(),
                ImportColumn::new(Order::placed_at).required_mapping(),
            ])
        }
        //#endregion resources/exports/imports-3

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                TextInput::new(Order::total).required(),
                TextInput::new(Order::shipping_country).required(),
                DateTimePicker::new(Order::placed_at).required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
}

pub mod collect_import_options {
    use halogen::form::{Form, Slider, TextInput};
    use halogen::import::{ImportAction, ImportColumn};
    use halogen::table::{Table, TextColumn};
    use serde::{Deserialize, Serialize};

    use crate::models::{Customer, CustomerPolicy};

    //#region resources/exports/imports-4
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
                .options::<CustomerImportOptions>([Slider::new(
                    CustomerImportOptions::discount,
                )
                .max_value(30)
                .step(5)
                .helper_text(
                    "Percent off every order of the customers that the file adds.",
                )])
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
            table.columns([TextColumn::new(Customer::name).searchable()])
        }
    }
    //#endregion resources/exports/imports-4
}

pub mod start_unchecked {
    use halogen::export::ExportAction;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        //#region resources/exporting/selection
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action.without_default_selection()
        }
        //#endregion resources/exporting/selection

        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                TextColumn::new(Product::sku).label("SKU"),
                TextColumn::new(Product::price).money("USD"),
                TextColumn::new(Product::stock).numeric(0),
            ))
        }
    }
}

pub mod shape_file {
    use halogen::export::{ExportAction, ExportColumn};
    use laravel::prelude::*;

    use crate::models::{Customer, Order, Product, Tag};

    pub mod aggregates {
        use super::*;

        //#region resources/exporting/aggregates
        fn export(action: ExportAction<Customer>) -> ExportAction<Customer> {
            action.columns((
                ExportColumn::new(Customer::name),
                ExportColumn::count(Customer::orders).label("Orders"),
                ExportColumn::sum(Customer::orders, Order::total).label("Spent"),
                ExportColumn::avg(Customer::orders, Order::total).label("Average order"),
            ))
        }
        //#endregion resources/exporting/aggregates
    }

    pub mod state {
        use super::*;

        //#region resources/exporting/state
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action.columns((
                ExportColumn::new(Product::name),
                ExportColumn::new(Product::stock)
                    .label("To order")
                    .state_with(|product: &Product| (10 - product.stock).max(0)),
                ExportColumn::relationship(Product::tags, Tag::name)
                    .label("Tags")
                    .separator("; "),
            ))
        }
        //#endregion resources/exporting/state
    }

    pub mod formulas {
        use super::*;

        //#region resources/exporting/formulas
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action.columns([ExportColumn::new(Product::sku)
                .label("SKU")
                .without_formula_injection_protection()])
        }
        //#endregion resources/exporting/formulas
    }

    pub mod limits {
        use super::*;

        //#region resources/exporting/limits
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action.max_rows(10_000).timeout(2.minutes())
        }
        //#endregion resources/exporting/limits
    }

    pub mod queued {
        use super::*;

        //#region resources/exporting/queued
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action.queued().file_disk("exports")
        }
        //#endregion resources/exporting/queued
    }
}

pub mod map_cells {
    use halogen::form::Toggle;
    use halogen::import::{ImportAction, ImportColumn};
    use serde::{Deserialize, Serialize};

    use crate::models::{Category, Customer, Product, Tag};

    pub mod relationship {
        use super::*;

        //#region resources/importing/relationship
        fn import(action: ImportAction<Product>) -> ImportAction<Product> {
            action.columns([
                ImportColumn::new(Product::name).required_mapping(),
                ImportColumn::relationship(Product::category_id, Category::name)
                    .label("Category")
                    .fallback("Uncategorized"),
                ImportColumn::belongs_to_many(Product::tags, Tag::name),
            ])
        }
        //#endregion resources/importing/relationship
    }

    pub mod fixed {
        use super::*;

        //#region resources/importing/fill
        fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
            action
                .columns([
                    ImportColumn::new(Customer::name).required_mapping(),
                    ImportColumn::new(Customer::email).required_mapping(),
                ])
                .resolve_record(Customer::email)
                .fill_on_create(Customer::country, "Canada")
        }
        //#endregion resources/importing/fill
    }

    pub mod options {
        use super::*;

        //#region resources/importing/cast-options
        #[derive(halogen::Input, Serialize, Deserialize)]
        pub struct PriceImportOptions {
            /// Whether the file writes 1.299,50 for 1,299.50.
            pub decimal_comma: bool,
        }

        fn import(action: ImportAction<Product>) -> ImportAction<Product> {
            action
                .columns([
                    ImportColumn::new(Product::sku).required_mapping(),
                    ImportColumn::new(Product::price).cast_with_options(
                        |cell, options: &PriceImportOptions| {
                            Some(if options.decimal_comma {
                                cell.replace('.', "").replace(',', ".")
                            } else {
                                cell.replace(',', "")
                            })
                        },
                    ),
                ])
                .resolve_record(Product::sku)
                .options::<PriceImportOptions>([Toggle::new(
                    PriceImportOptions::decimal_comma,
                )])
        }
        //#endregion resources/importing/cast-options
    }

    pub mod limits {
        use super::*;

        //#region resources/importing/limits
        fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
            action
                .columns([ImportColumn::new(Customer::email).required_mapping()])
                .max_bytes(5 * 1024 * 1024)
                .max_rows(2_000)
                .chunk_size(50)
                .file_disk("imports")
        }
        //#endregion resources/importing/limits
    }

    pub mod encoding {
        use super::*;

        //#region resources/importing/encoding
        fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
            action
                .columns([
                    ImportColumn::new(Customer::name).required_mapping(),
                    ImportColumn::new(Customer::email).required_mapping(),
                ])
                .csv_encoding("windows-1250")
        }
        //#endregion resources/importing/encoding
    }
}
