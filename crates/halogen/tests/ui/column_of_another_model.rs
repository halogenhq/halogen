mod support;

use halogen::form::{Form, TextInput};

support::model!(Post { id: i64, title: String });
support::model!(Comment { id: i64, body: String });

fn main() {
    let _ = Form::<Post>::new().schema([TextInput::make(Comment::body)]);
}
