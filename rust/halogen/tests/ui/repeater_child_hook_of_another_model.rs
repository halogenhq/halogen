mod support;

use halogen::form::{Form, Repeater, Textarea};

support::model!(Comment { id: i64, body: String });
support::model!(Post { id: i64, title: String });
support::model!(User { id: i64 });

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
        .after_create(async |_post: &Post, _user: &User| Ok(())),));
}
