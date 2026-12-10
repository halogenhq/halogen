mod support;

use halogen::form::{Form, Select};

support::model!(Post { id: i64, status: String });

// `enum_options` takes a column of a type with options, such as an enum that derives `HasOptions`.
fn main() {
    let _ = Form::<Post>::new().components((Select::new(Post::status).enum_options(),));
}
