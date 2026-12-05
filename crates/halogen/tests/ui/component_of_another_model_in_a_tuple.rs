mod support;

use halogen::form::{Form, TextInput, Toggle};
use halogen::table::{Table, TextColumn};

support::model!(Post { id: i64, title: String, published: bool });
support::model!(Comment { id: i64, body: String });

// Each element of a tuple is checked on its own, so the error points at the one of another model.
fn main() {
    let _ = Form::<Post>::new().components((
        TextInput::new(Post::title),
        TextInput::new(Comment::body),
        Toggle::new(Post::published),
    ));
    let _ = Table::<Post>::new().columns((TextColumn::new(Post::title), TextColumn::new(Comment::body)));
}
