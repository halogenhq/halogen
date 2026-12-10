mod support;

use halogen::form::{Callout, Form, field};

support::model!(Meetup { title: String, capacity: Option<i32> });

fn main() {
    let _ = Form::<Meetup>::new().components((
        Callout::new("Big").visible_when(field(Meetup::title).gt(100)),
        Callout::new("Big").visible_when(field(Meetup::capacity).gt("100")),
        Callout::new("Online").visible_when(field(Meetup::capacity).contains("0")),
        Callout::new("Busy").visible_when(field(Meetup::title).count_gt(2)),
    ));
}
