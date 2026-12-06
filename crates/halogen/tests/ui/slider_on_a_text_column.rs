mod support;

use halogen::form::{Form, Slider};

support::model!(Post { id: i64, title: String });

fn main() {
    let _ = Form::<Post>::new().components([Slider::new(Post::title)]);
}
