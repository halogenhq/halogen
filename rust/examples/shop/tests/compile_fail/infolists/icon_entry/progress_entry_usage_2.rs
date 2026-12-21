use app::*;
//#region infolists/icon-entry/progress-entry-2
use halogen::entries::{Infolist, ProgressEntry};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((ProgressEntry::new(Product::status),))
}
//#endregion infolists/icon-entry/progress-entry-2
fn main() {}
