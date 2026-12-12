mod support;

use halogen::custom::CustomField;
use halogen::form::Form;

support::model!(Post { id: i64, title: String });

/// A stepper of whole numbers, which can't write a text column.
pub struct Stepper;

impl CustomField for Stepper {
    const COMPONENT: &'static str = "Stepper";
    type Props = ();
    type Value = i32;
}

fn main() {
    let _ = Form::<Post>::new().components([Stepper::new(Post::title, ())]);
}
