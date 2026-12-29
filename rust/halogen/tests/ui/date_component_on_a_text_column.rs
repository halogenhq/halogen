mod support;

use halogen::form::{DatePicker, DateRangePicker, DateTimePicker, Form};
use halogen::table::{Table, TextColumn};
use laravel::time::Timestamp;

support::model!(Post { title: String, starts_at: Timestamp });

fn main() {
    let _ = Form::<Post>::new().components((
        DatePicker::new(Post::title),
        DateTimePicker::new(Post::title),
        DateTimePicker::new(Post::starts_at).after(Post::title),
        DateRangePicker::new(Post::starts_at, Post::title),
    ));
    let _ = Table::<Post>::new().columns((TextColumn::new(Post::title).date(), TextColumn::new(Post::title).since()));
}
