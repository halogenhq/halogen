mod support;

use halogen::form::{Form, Select};

support::model!(Post { id: i64, status: String });

fn main() {
    let _ = Form::<Post>::new().components((Select::new(Post::status).options([("draft", "Draft")]).max_items(2),));
}
