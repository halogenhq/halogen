mod support;

use halogen::form::{Callout, Form, field};
use laravel::time::{Timestamp, civil};

support::model!(Meetup { capacity: Option<i32>, reserved_seats: i32, starts_at: Timestamp, ends_on: civil::Date });

fn main() {
    let _ = Form::<Meetup>::new().components((
        Callout::new("Fully booked").visible_when(field(Meetup::reserved_seats).gte(field(Meetup::capacity))),
        Callout::new("Too late").visible_when(field(Meetup::capacity).gt(field(Meetup::starts_at))),
        Callout::new("Over").visible_when(field(Meetup::starts_at).gt(field(Meetup::ends_on))),
    ));
}
