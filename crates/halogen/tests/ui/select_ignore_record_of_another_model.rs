mod support;

use halogen::form::{Form, Select};

support::model!(Post { id: i64, user_id: i64 });
support::model!(User { id: i64, name: String });

// Only a relationship to the form's own model, such as a category's parent, holds the record being
// edited among its options.
fn main() {
    let _ = Form::<Post>::new().components((Select::relationship(Post::user_id, User::name).ignore_record(),));
}
