mod support;

use halogen::form::{Form, TagsInput};

support::model!(Post { id: i64, keywords: String });

fn main() {
    let _ = Form::<Post>::new().components([TagsInput::new(Post::keywords)]);
}
