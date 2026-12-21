use app::*;
//#region getting-started/how-it-works/type-safety-2
use halogen::form::{Form, Toggle};

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components((Toggle::new(Product::name),))
}
//#endregion getting-started/how-it-works/type-safety-2
fn main() {}
