mod support;

use halogen::form::{Form, Radio};

support::model!(Post { id: i64, title: String });

fn main() {
    let _ = Form::<Post>::new().components([Radio::new(Post::title).boolean()]);
}
