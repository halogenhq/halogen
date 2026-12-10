mod support;

use halogen::form::{Form, Select};

support::model!(Post { id: i64, title: String, status: Option<String> });

fn main() {
    let _ = Form::<Post>::new().components((
        Select::new(Post::title).multiple(),
        Select::new(Post::status).options([("draft", "Draft")]).multiple(),
        Select::relationship(Post::id, Post::title).multiple(),
    ));
}
