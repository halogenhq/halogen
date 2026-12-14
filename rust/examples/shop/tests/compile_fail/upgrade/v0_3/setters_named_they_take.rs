use app::*;
//#region upgrade/0-3/8
use halogen::form::{Form, TextInput, Toggle};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy, User};

fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        Toggle::new(Product::featured)
            .default_with(|user: &User| user.is_admin())
            .inline(false),
        TextInput::new(Product::cost).prefix("$").visible_to(ProductPolicy::view_cost),
    ))
}

fn table(table: Table<Product>) -> Table<Product> {
    table
        .columns((TextColumn::new(Product::name)
            .searchable()
            .tooltip_using(|product: &Product| product.sku.clone()),))
        .split_search_terms(false)
}
//#endregion upgrade/0-3/8
fn main() {}
