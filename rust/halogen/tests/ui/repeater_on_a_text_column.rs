mod support;

use halogen::form::{Form, Repeater};

support::model!(Team { id: i64, members: String });

fn main() {
    let _ = Form::<Team>::new().components((Repeater::new(Team::members),));
}
