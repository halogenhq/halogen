mod support;

use halogen::form::{DatePicker, Form};

support::model!(Post { id: i64, title: String });

fn main() {
    let _ = Form::<Post>::new().components([DatePicker::new(Post::title)]);
}
