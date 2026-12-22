mod support;

use halogen::form::{IconPicker, Form};

support::model!(Post { id: i64, published: bool });

fn main() {
    let _ = Form::<Post>::new().components([IconPicker::new(Post::published)]);
}
