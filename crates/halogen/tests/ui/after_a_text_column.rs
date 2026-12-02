mod support;

use halogen::form::{DateTimePicker, Form, TextInput};
use laravel::time::Timestamp;

support::model!(Post { id: i64, title: String, starts_at: Timestamp, ends_at: Timestamp });

fn main() {
    let _ = Form::<Post>::new().components((
        TextInput::new(Post::title),
        DateTimePicker::new(Post::starts_at),
        DateTimePicker::new(Post::ends_at).after(Post::starts_at).after(Post::title),
    ));
}
