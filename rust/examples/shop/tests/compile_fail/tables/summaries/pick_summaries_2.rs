use app::*;
//#region tables/summaries/3
use halogen::table::{Sum, TextColumn};

use crate::models::Order;

fn main() {
    let _ = TextColumn::new(Order::number).summarize(Sum::new());
}
//#endregion tables/summaries/3
