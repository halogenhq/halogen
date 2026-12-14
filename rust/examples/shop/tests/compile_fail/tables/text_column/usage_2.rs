use app::*;
//#region tables/text-column/2
use halogen::table::{Table, TextColumn};

use crate::models::Order;

fn table(table: Table<Order>) -> Table<Order> {
    table.columns((TextColumn::new(Order::number).date_time(),))
}
//#endregion tables/text-column/2
fn main() {}
