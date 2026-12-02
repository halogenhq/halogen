mod support;

use halogen::form::{DateTimePicker, Form};

support::model!(Post { id: i64, title: String });

fn main() {
    let _ = Form::<Post>::new().components([DateTimePicker::new(Post::title)]);
}
