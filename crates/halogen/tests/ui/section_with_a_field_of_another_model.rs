mod support;

use halogen::form::{Form, Grid, Section, TextInput, Toggle};

support::model!(Post { id: i64, title: String, published: bool });
support::model!(Comment { id: i64, body: String });

fn main() {
    let _ = Form::<Post>::new().schema((
        TextInput::new(Post::title),
        Section::new("Details").schema((Toggle::new(Post::published), TextInput::new(Comment::body))),
    ));
    let _ = Form::<Post>::new().schema([Grid::new().columns(3).schema([TextInput::new(Comment::body)])]);
}
