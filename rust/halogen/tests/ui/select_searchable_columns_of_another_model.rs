mod support;

use halogen::form::{Form, Select};

support::model!(Post { id: i64, title: String, user_id: i64 });
support::model!(User { id: i64, name: String });

// A relationship select searches columns of its related model, `User`.
fn main() {
    let _ = Form::<Post>::new()
        .components((Select::relationship(Post::user_id, User::name).searchable_columns([Post::title]),));
}
