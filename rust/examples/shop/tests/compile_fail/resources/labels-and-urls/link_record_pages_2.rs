use app::*;
//#region resources/labels-and-urls/linking-2
use halogen::ResourcePage;

use crate::admin::resources::ProductResource;
use crate::models::Product;

fn edit_url(product: &Product) -> laravel::Result<String> {
    // A product's URLs name it by its slug, not its id.
    ProductResource::url(ResourcePage::Edit(&product.id))
}
//#endregion resources/labels-and-urls/linking-2
fn main() {}
