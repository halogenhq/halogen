mod support;

use halogen::form::{DateTimePicker, Form};
use halogen::table::{DateColumn, Table};

support::model!(Post { id: i64, title: String, published: bool });

fn main() {
    let _ = Form::<Post>::new().components([DateTimePicker::new(Post::title)]);
    let _ = Table::<Post>::new().columns([DateColumn::new(Post::published)]);
}
