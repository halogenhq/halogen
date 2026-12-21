use app::*;
//#region reference/boot-errors/compile-errors-2
use halogen::form::{Form, Toggle};

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components((Toggle::new(Product::name),))
}
//#endregion reference/boot-errors/compile-errors-2
fn main() {}
