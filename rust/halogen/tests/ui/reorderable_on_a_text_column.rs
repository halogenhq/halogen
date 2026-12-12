mod support;

use halogen::table::Table;

support::model!(Category { id: i64, name: String, position: i32 });

fn main() {
    let _ = Table::<Category>::new().without_pagination().reorderable(Category::name);
}
