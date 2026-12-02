mod support;

use halogen::form::{Form, TextInput, Textarea};

support::model!(Post { id: i64, title: String, published: bool });

fn main() {
    let _ = Form::<Post>::new().components((TextInput::new(Post::published), Textarea::new(Post::id)));
}
