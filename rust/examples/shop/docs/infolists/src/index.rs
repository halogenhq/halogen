//! The samples of docs/rust/infolists/index.md.

pub mod infolist_resource {
    //#region infolists/index/2
    use halogen::entries::{ImageEntry, Infolist, TextEntry};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{HasColor, HasOptions};

    use crate::models::{Category, Product, ProductPolicy, ProductStatus};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        view = true,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
            infolist.components((
                ImageEntry::new(Product::images)
                    .alt("Photo of the product")
                    .disk("public")
                    .stacked()
                    .column_span_full(),
                TextEntry::new(Product::status)
                    .badge()
                    .labels(ProductStatus::options())
                    .colors(ProductStatus::colors()),
                TextEntry::relationship(Product::category, Category::name)
                    .label("Category"),
                TextEntry::new(Product::price).money("USD"),
                TextEntry::new(Product::stock).numeric(0).suffix(" units"),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion infolists/index/2
}
