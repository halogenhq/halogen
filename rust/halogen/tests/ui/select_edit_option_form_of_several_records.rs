mod support;

use halogen::form::{Form, Select};

support::model!(Post { id: i64 });
support::model!(Tag { id: i64, name: String });

impl Post {
    pub fn tags(&self) -> Vec<Tag> {
        Vec::new()
    }
}

impl<R: Fn(&Post) -> Vec<Tag>> halogen::HasRelation<R> for Post {
    type Related = Tag;
}

// A select of several records has no one record to edit.
fn main() {
    let _ = Form::<Post>::new().components((Select::belongs_to_many(Post::tags, Tag::name).edit_option_form(),));
}
