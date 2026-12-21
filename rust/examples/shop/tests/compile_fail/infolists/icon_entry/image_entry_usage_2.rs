use app::*;
//#region infolists/icon-entry/image-entry-2
use halogen::entries::{ImageEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((ImageEntry::new(Product::images).disk("public"),))
}
//#endregion infolists/icon-entry/image-entry-2
fn main() {}
