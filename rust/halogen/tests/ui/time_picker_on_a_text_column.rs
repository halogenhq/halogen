mod support;

use halogen::form::{Form, TimePicker};

support::model!(Post { id: i64, opens_at: String });

fn main() {
    let _ = Form::<Post>::new().components([TimePicker::new(Post::opens_at)]);
}
