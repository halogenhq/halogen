mod support;

use halogen::form::{Form, Toggle};

support::model!(Post { id: i64, title: String });

fn main() {
    let _ = Form::<Post>::new().components([Toggle::new(Post::title)]);
}
