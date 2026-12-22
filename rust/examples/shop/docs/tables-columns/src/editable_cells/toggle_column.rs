//! The samples of docs/tables/editable-columns.md.

pub mod usage {
    //#region tables/editable-cells/toggle-column-1
    use halogen::form::{Form, TextInput, Toggle};
    use halogen::table::{Table, TextColumn, ToggleColumn};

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
                Toggle::new(Product::featured)
                    .helper_text("Shown on the store's home page."),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                ToggleColumn::new(Product::featured).label("On the home page"),
            ))
        }
    }
    //#endregion tables/editable-cells/toggle-column-1
}

pub mod icon {
    use crate::models::Product;
    use halogen::table::{Table, ToggleColumn};
    use halogen::{Color, Icon};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/editable-cells/toggle-column-4
            ToggleColumn::new(Product::featured)
                .on_icon(Icon::Star)
                .on_color(Color::Warning)
                .off_icon(Icon::EyeOff),
            //#endregion tables/editable-cells/toggle-column-4
        ))
    }
}

pub mod without_optimistic {
    use crate::models::Product;
    use halogen::table::{Table, ToggleColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/editable-cells/toggle-column-5
            ToggleColumn::new(Product::featured).without_optimistic(),
            //#endregion tables/editable-cells/toggle-column-5
        ))
    }
}

pub mod disabled {
    use crate::models::{Product, ProductStatus};
    use halogen::table::{Table, ToggleColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/editable-cells/toggle-column-6
            ToggleColumn::new(Product::featured).disabled_with(|product: &Product| {
                product.status == ProductStatus::Archived
            }),
            //#endregion tables/editable-cells/toggle-column-6
        ))
    }
}
