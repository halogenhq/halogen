use app::*;
//#region tables/icon-column/progress-column-2
use halogen::table::{ProgressColumn, Table};

use crate::models::Product;

fn table(table: Table<Product>) -> Table<Product> {
    table.columns((ProgressColumn::new(Product::status),))
}
//#endregion tables/icon-column/progress-column-2
fn main() {}
