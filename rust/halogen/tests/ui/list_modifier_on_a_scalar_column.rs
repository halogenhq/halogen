mod support;

use halogen::form::{Callout, CheckboxList, FileUpload, Form, Select, field};

support::model!(Post { id: i64, status: String, cover: Option<String> });

fn main() {
    let _ = Form::<Post>::new().components((
        CheckboxList::new(Post::status),
        Select::new(Post::status).multiple(),
        Select::new(Post::status).max_items(2),
        Select::new(Post::status).reorderable(),
        Select::relationship(Post::id, Post::status).multiple(),
        FileUpload::new(Post::cover).reorderable(),
        Callout::new("Busy").visible_when(field(Post::status).count_gt(2)),
    ));
}
