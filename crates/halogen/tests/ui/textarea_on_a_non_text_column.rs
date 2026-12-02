mod support;

use halogen::form::{Form, Textarea};

support::model!(Post { id: i64, body: Option<String>, published: bool, views: Option<i64> });

fn main() {
    let _ = Form::<Post>::new().components((Textarea::new(Post::body), Textarea::new(Post::views)));
    let _ = Form::<Post>::new().components((Textarea::new(Post::published),));
}
