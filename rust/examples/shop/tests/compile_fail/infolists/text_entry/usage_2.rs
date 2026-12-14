use app::*;
//#region infolists/text-entry/2
use halogen::entries::{Infolist, TextEntry};

use crate::models::Order;

fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((TextEntry::new(Order::number).date_time(),))
}
//#endregion infolists/text-entry/2
fn main() {}
