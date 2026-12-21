use app::*;
//#region forms/tags-input/key-value-description
use halogen::form::{Form, KeyValue};

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components((KeyValue::new(Product::description),))
}
//#endregion forms/tags-input/key-value-description
fn main() {}
