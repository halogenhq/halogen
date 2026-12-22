use app::*;
//#region infolists/icon-entry/color-entry-2
use halogen::entries::{ColorEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((ColorEntry::new(Product::stock),))
}
//#endregion infolists/icon-entry/color-entry-2
fn main() {}
