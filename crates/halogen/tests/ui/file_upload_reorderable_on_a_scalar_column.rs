mod support;

use halogen::form::{FileUpload, Form};

support::model!(Post { id: i64, cover: Option<String> });

fn main() {
    let _ = Form::<Post>::new().components([FileUpload::new(Post::cover).reorderable()]);
}
