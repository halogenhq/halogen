mod support;

use halogen::form::{Form, Select};

support::model!(Post { id: i64, user_id: i64 });
support::model!(User { id: i64, name: String });

// A relationship select's options are its related records.
fn main() {
    let _ = Form::<Post>::new().components((Select::relationship(Post::user_id, User::name).options([(1, "One")]),));
}
