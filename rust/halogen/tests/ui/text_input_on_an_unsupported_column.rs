mod support;

use halogen::form::{Form, TextInput};

support::model!(Post { id: i64, title: String, published: bool, views: Option<u32> });

fn main() {
    let _ = Form::<Post>::new().components((
        TextInput::new(Post::title).email(),
        TextInput::new(Post::id),
        TextInput::new(Post::published),
        TextInput::new(Post::views),
    ));
}
