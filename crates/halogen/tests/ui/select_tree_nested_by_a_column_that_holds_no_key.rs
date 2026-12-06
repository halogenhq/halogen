mod support;

use halogen::form::{Form, Select};

support::model!(Category { id: i64, parent_id: Option<i64>, name: String, slug: String });

fn main() {
    // The slug holds no category's key, so no category can sit under the record it names.
    let _ = Form::<Category>::new().components((Select::tree(Category::parent_id, Category::name, Category::slug),));
}
