mod support;

use halogen::form::{Form, RichEditor};

support::model!(Post { id: i64, published: bool });

fn main() {
    let _ = Form::<Post>::new().components([RichEditor::new(Post::published)]);
}
