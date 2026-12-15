//! The samples of docs/rust/tables/index.md.

pub mod table_resource {
    //#region tables/index/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{SelectFilter, Table, TextColumn};
    use halogen::{HasColor, HasOptions};

    use crate::models::{Category, Product, ProductPolicy, ProductStatus};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((
                    TextColumn::new(Product::name)
                        .description(Product::sku)
                        .sortable()
                        .searchable(),
                    TextColumn::relationship(Product::category, Category::name)
                        .label("Category"),
                    TextColumn::new(Product::price).money("USD").sortable(),
                    TextColumn::new(Product::status)
                        .badge()
                        .labels(ProductStatus::options())
                        .colors(ProductStatus::colors()),
                ))
                .filters((
                    SelectFilter::new(Product::status).options(ProductStatus::options()),
                ))
        }
    }
    //#endregion tables/index/2
}
