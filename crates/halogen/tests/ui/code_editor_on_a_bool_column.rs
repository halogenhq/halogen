mod support;

use halogen::form::{CodeEditor, Form};

support::model!(Post { id: i64, published: bool });

fn main() {
    let _ = Form::<Post>::new().components([CodeEditor::new(Post::published)]);
}
