//! The samples of docs/rust/resources/exports.md.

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
            form.components((TextInput::new(Product::name).required().max_length(255),))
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
    //#region resources/exports/2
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

        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion resources/exports/2
}

pub mod offer_workbook_output {
    //#region resources/exports/3
    use halogen::export::{Csv, ExportAction, Xlsx};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(model = Product, policy = ProductPolicy, record_title_attribute = Product::name)]
    impl halogen::ResourceHooks for ProductResource {
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action.formats((Xlsx, Csv))
        }
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }
        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion resources/exports/3
}

pub mod write_format_own_2 {
    //#region resources/exports/5
    use halogen::export::{Csv, ExportAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::exports::JsonLines;
    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(model = Product, policy = ProductPolicy, record_title_attribute = Product::name)]
    impl halogen::ResourceHooks for ProductResource {
        fn export(action: ExportAction<Product>) -> ExportAction<Product> {
            action.formats((Csv, JsonLines))
        }
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }
        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion resources/exports/5
}

pub mod export_selected_records {
    //#region resources/exports/6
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
        fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
            actions.add::<ExportBulkAction>().add::<DeleteBulkAction>()
        }
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }
        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion resources/exports/6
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
    //#region resources/exports/8
    use halogen::export::{ExportAction, ExportColumn};
    use halogen::form::{DateTimePicker, Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, Order};

    #[halogen::relation_manager(
        relationship = Customer::orders,
        record_title_attribute = Order::number
    )]
    impl halogen::RelationManagerHooks for OrdersRelationManager {
        fn export(action: ExportAction<Order>) -> ExportAction<Order> {
            action.columns((
                ExportColumn::new(Order::placed_at),
                ExportColumn::new(Order::total),
            ))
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
    //#endregion resources/exports/8
}

pub mod collect_export_options {
    //#region resources/exports/9
    use halogen::export::{ExportAction, ExportColumn};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::{Product, ProductPolicy};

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
                .columns((ExportColumn::new(Product::price).format_with_options(
                    |price: Decimal, options: &PriceListOptions| {
                        let factor =
                            Decimal::from(100 - options.discount) / Decimal::from(100);
                        (price * factor).round(2).to_string()
                    },
                ),))
                .options::<PriceListOptions>((TextInput::new(PriceListOptions::discount)
                    .suffix("%")
                    .required()
                    .min_value(0)
                    .max_value(50)
                    .default(0),))
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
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
