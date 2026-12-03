mod support;

use halogen::form::{Form, KeyValue};

support::model!(Post { id: i64, details: String });

fn main() {
    let _ = Form::<Post>::new().components([KeyValue::new(Post::details)]);
}
