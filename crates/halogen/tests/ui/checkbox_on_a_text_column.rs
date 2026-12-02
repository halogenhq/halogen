mod support;

use halogen::form::{Checkbox, Form};

support::model!(Post { id: i64, title: String, featured: Option<bool> });

fn main() {
    let _ = Form::<Post>::new().components([Checkbox::new(Post::title)]);
    let _ = Form::<Post>::new().components([Checkbox::new(Post::featured)]);
}
