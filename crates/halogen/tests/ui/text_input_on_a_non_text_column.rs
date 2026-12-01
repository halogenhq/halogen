mod support;

use halogen::form::{Form, TextInput};

support::model!(Post { id: i64, title: String, views: Option<u32> });

fn main() {
    let _ = Form::<Post>::new().schema((
        TextInput::new(Post::title).email(),
        TextInput::new(Post::id),
        TextInput::new(Post::views).max_length(10),
    ));
}
