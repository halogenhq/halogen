mod support;

use halogen::form::{DatePicker, Form};
use laravel::time::Timestamp;

support::model!(Post { id: i64, published_at: Option<Timestamp> });

fn main() {
    let _ = Form::<Post>::new().components([DatePicker::new(Post::published_at)]);
}
