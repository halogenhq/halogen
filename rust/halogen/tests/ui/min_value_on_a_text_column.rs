mod support;

use halogen::form::{Form, TextInput};

support::model!(Post { title: String, views: i32 });

fn main() {
    let _ = Form::<Post>::new().components((
        TextInput::new(Post::views).numeric().min_value(0),
        TextInput::new(Post::title).numeric().min_value(0),
    ));
}
