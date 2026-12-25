//! The samples of docs/tables/editable-columns.md.

pub mod checkbox_column;
pub mod select_column;
pub mod text_input_column;
pub mod toggle_column;

pub mod add_editable_columns {
    //#region tables/editable-cells/1
    use halogen::form::{Form, Select, TextInput, Toggle};
    use halogen::table::{
        SelectColumn, Table, TextColumn, TextInputColumn, ToggleColumn,
    };
    use halogen::{Color, Icon};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required(),
                TextInput::new(Product::stock).min_value(0).suffix("units"),
                Select::new(Product::status).enum_options().required(),
                Toggle::new(Product::featured),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                TextInputColumn::new(Product::stock)
                    .suffix("units")
                    .width("8rem"),
                SelectColumn::new(Product::status).enum_options(),
                ToggleColumn::new(Product::featured)
                    .on_icon(Icon::Star)
                    .on_color(Color::Warning),
            ))
        }
    }
    //#endregion tables/editable-cells/1
}

pub mod user_sees {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns([
            //#region tables/editable-cells/3
            SelectColumn::new(Product::status)
                .enum_options()
                .without_optimistic(),
            //#endregion tables/editable-cells/3
        ])
    }
}

pub mod where_cells_stay_read {
    use crate::models::*;
    use halogen::table::*;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns([
            //#region tables/editable-cells/4
            SelectColumn::new(Order::status)
                .enum_options()
                .disabled_with(|order: &Order| order.shipped_at.is_some()),
            //#endregion tables/editable-cells/4
        ])
    }
}
