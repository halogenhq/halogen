mod support;

use halogen::form::{FileUpload, Form};

support::model!(Post { id: i64, published: bool });

fn main() {
    let _ = Form::<Post>::new().components([FileUpload::new(Post::published)]);
}
