mod support;

use halogen::form::{Form, PhoneInput};

support::model!(Post { id: i64, published: bool });

fn main() {
    let _ = Form::<Post>::new().components([PhoneInput::new(Post::published)]);
}
