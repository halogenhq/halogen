mod support;

use halogen::table::{ColorColumn, Table};

support::model!(Category { id: i64, featured: bool });

fn main() {
    let _ = Table::<Category>::new().columns([ColorColumn::new(Category::featured)]);
}
