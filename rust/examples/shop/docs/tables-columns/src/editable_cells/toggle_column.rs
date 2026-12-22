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
    use halogen::Icon;
    use halogen::table::{Table, ToggleColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/editable-cells/toggle-column-4
            ToggleColumn::new(Product::featured)
                .on_icon(Icon::Star)
                .off_icon(Icon::EyeOff),
            //#endregion tables/editable-cells/toggle-column-4
        ))
    }
}

pub mod colors {
    use crate::models::Product;
    use halogen::Color;
    use halogen::table::{Table, ToggleColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            //#region tables/editable-cells/toggle-column-colors
            ToggleColumn::new(Product::featured)
                .on_color(Color::Success)
                .off_color(Color::Danger),
            //#endregion tables/editable-cells/toggle-column-colors
        ))
    }
}
