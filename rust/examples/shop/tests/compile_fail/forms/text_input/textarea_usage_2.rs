use app::*;
//#region forms/text-input/textarea-2
use crate::models::Product;
use halogen::form::Textarea;

fn main() {
    let _ = Textarea::new(Product::stock);
}
//#endregion forms/text-input/textarea-2
