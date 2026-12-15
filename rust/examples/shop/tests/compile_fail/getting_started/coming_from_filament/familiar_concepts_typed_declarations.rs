use app::*;
//#region getting-started/coming-from-filament/1
use halogen::form::{Form, Toggle};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((Toggle::new(Product::name),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),))
    }
}
//#endregion getting-started/coming-from-filament/1
fn main() {}
