mod support;

use halogen::form::{Form, ToggleButtons};

support::model!(Post { id: i64, status: String });

fn main() {
    let _ = Form::<Post>::new().components([ToggleButtons::new(Post::status).boolean()]);
}
