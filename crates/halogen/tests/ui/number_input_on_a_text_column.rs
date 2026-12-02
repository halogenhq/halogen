mod support;

use halogen::form::{Form, NumberInput};

support::model!(Post { id: i64, title: String, views: Option<i32> });

fn main() {
    let _ = Form::<Post>::new().components([NumberInput::new(Post::views)]);
    let _ = Form::<Post>::new().components([NumberInput::new(Post::title)]);
}
