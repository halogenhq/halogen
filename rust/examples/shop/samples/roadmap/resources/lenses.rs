// The samples of docs/rust/resources/lenses.md, which no target compiles.

//#region resources/lenses/1
use halogen::Lens;
use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Category, Product, ProductPolicy, ProductStatus, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn lenses() -> Vec<Lens<Product>> {
        vec![
            Lens::new("low-stock")
                .table(|table: Table<Product>| {
                    table
                        .columns((
                            TextColumn::new(Product::name).description(Product::sku),
                            TextColumn::relationship(Product::category, Category::name),
                            TextColumn::new(Product::stock).numeric(0).sortable(),
                        ))
                        .default_sort(Product::stock, SortDirection::Asc)
                })
                .query("low-stock"),
        ]
    }

    /// The active products below 10 units, the next to restock.
    #[lens("low-stock")]
    fn low_stock(query: Builder<Product>, _user: &User) -> Builder<Product> {
        query
            .filter(Product::status.eq(ProductStatus::Active))
            .filter(Product::stock.lt(10))
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
//#endregion resources/lenses/1
