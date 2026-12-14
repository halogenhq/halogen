use app::*;
//#region infolists/image-entry/2
use halogen::entries::{ImageEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((ImageEntry::new(Product::images).disk("public"),))
}
//#endregion infolists/image-entry/2
fn main() {}
