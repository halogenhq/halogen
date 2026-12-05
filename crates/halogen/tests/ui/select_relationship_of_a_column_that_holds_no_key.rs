mod support;

use halogen::form::{Form, Select};

support::model!(Post { id: i64, user_id: i64, title: String });
support::model!(User { id: i64, name: String });

fn main() {
    // The title holds no user's key: only a foreign key column can choose a related record.
    let _ = Form::<Post>::new().components((Select::relationship(Post::title, User::name),));
}
