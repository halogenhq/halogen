use app::*;
//#region forms/textarea/2
use halogen::form::Textarea;
use crate::models::Product;

fn main() {
    let _ = Textarea::new(Product::stock);
}
//#endregion forms/textarea/2
