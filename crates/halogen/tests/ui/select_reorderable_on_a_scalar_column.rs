mod support;

use halogen::form::{Form, Select};

support::model!(Meetup { id: i64, language: String });

fn main() {
    // One language has no order to keep: only a multiple select orders its choices.
    let _ = Form::<Meetup>::new().components((Select::new(Meetup::language)
        .options([("vi", "Vietnamese"), ("en", "English")])
        .reorderable(),));
}
