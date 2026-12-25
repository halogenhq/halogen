mod support;

use halogen::form::Form;
use halogen::table::QueryFilter;
use support::Post;

pub struct Reason {
    pub text: String,
}

// A form that isn't a model's collects an input.
fn main() {
    let _ = QueryFilter::<Post>::new("reason").schema(|form: Form<Reason>| form);
}
