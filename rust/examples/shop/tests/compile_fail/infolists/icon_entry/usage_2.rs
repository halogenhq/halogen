use app::*;
//#region infolists/icon-entry/2
use halogen::entries::{IconEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((IconEntry::new(Product::status).boolean(),))
}
//#endregion infolists/icon-entry/2
fn main() {}
