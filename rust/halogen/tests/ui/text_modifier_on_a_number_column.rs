mod support;

use halogen::form::{Form, TextInput};

support::model!(Post { views: i32 });

fn main() {
    let _ = Form::<Post>::new().components((
        TextInput::new(Post::views).max_length(10),
        TextInput::new(Post::views).password(),
    ));
}
