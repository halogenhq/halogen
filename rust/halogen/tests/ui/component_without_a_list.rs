mod support;

use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

support::model!(Post { id: i64, title: String });

// Parentheses around one component are no tuple: a list of one is an array.
fn main() {
    let _ = Form::<Post>::new().components((TextInput::new(Post::title)));
    let _ = Table::<Post>::new().columns(TextColumn::new(Post::title));
}
