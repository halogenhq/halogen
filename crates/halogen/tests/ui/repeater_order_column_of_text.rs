mod support;

use halogen::form::{Form, Repeater, Textarea};

support::model!(Comment { id: i64, body: String, position: i32 });
support::model!(Post { id: i64, title: String });

impl Post {
    pub fn comments(&self) -> Vec<Comment> {
        Vec::new()
    }
}

impl<R: Fn(&Post) -> Vec<Comment>> halogen::HasRelation<R> for Post {
    type Related = Comment;
}

fn main() {
    let _ = Form::<Post>::new().components((Repeater::has_many(Post::comments)
        .schema(|item: Form<Comment>| item.components((Textarea::new(Comment::body),)))
        .order_column(Comment::body),));
}
