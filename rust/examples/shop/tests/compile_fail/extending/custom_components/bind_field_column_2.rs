use app::*;
//#region extending/custom-components/6
use halogen::custom::CustomField;
use halogen::form::Form;

use crate::admin::components::{StockStepper, StockStepperProps};
use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((StockStepper::new(Product::sku, StockStepperProps { step: 10 }),))
}
//#endregion extending/custom-components/6
fn main() {}
