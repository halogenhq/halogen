mod support;

use halogen::form::{DateRangePicker, Form};
use laravel::time::Timestamp;

support::model!(Meetup { id: i64, title: String, starts_at: Timestamp });

fn main() {
    let _ = Form::<Meetup>::new().components([DateRangePicker::new(Meetup::starts_at, Meetup::title)]);
}
