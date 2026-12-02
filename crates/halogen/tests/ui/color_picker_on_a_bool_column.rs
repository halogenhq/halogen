mod support;

use halogen::form::{ColorPicker, Form};

support::model!(Post { id: i64, published: bool });

fn main() {
    let _ = Form::<Post>::new().components([ColorPicker::new(Post::published)]);
}
