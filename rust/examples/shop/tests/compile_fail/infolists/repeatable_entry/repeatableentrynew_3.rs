use app::*;
//#region infolists/repeatable-entry/5
use halogen::entries::{Infolist, RepeatableEntry};

use crate::models::Order;

fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((RepeatableEntry::new(Order::notes),))
}
//#endregion infolists/repeatable-entry/5
fn main() {}
