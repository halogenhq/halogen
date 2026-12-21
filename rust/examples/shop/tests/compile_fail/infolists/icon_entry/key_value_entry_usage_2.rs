use app::*;
//#region infolists/icon-entry/key-value-entry-2
use halogen::entries::{Infolist, KeyValueEntry};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((KeyValueEntry::new(Product::description),))
}
//#endregion infolists/icon-entry/key-value-entry-2
fn main() {}
