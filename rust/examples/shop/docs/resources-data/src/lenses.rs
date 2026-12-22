//! The samples of docs/resources/lenses.md.

pub mod list_low_stock {
    //#region resources/lenses/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{SortDirection, Table, TextColumn};
    use halogen::{Icon, Lens};
    use laravel::db::Builder;

    use crate::models::{Category, Product, ProductPolicy, ProductStatus, User};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        /// The active products below 10 units, the next to restock.
        fn lenses() -> Vec<Lens<Product>> {
            vec![
                Lens::new("low-stock")
                    .label("To restock")
                    .icon(Icon::PackageMinus)
                    .table(|table| {
                        table
                            .columns((
                                TextColumn::new(Product::name)
                                    .description(Product::sku)
                                    .searchable(),
                                TextColumn::relationship(
                                    Product::category,
                                    Category::name,
                                )
                                .label("Category"),
                                TextColumn::new(Product::stock).numeric(0).sortable(),
                            ))
                            .default_sort(Product::stock, SortDirection::Asc)
                    })
                    .query_with(|query: Builder<Product>, _user: &User| {
                        query
                            .filter(Product::status.eq(ProductStatus::Active))
                            .filter(Product::stock.lt(10))
                    }),
            ]
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                TextInput::new(Product::stock).required().min_value(0),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion resources/lenses/1
}
