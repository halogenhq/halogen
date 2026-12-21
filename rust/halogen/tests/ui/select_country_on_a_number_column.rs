mod support;

use halogen::form::{Form, Select};

support::model!(Venue { id: i64, capacity: i32 });

fn main() {
    let _ = Form::<Venue>::new().components([Select::country(Venue::capacity)]);
}
