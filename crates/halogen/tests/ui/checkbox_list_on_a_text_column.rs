mod support;

use halogen::form::{CheckboxList, Form};

support::model!(Post { id: i64, status: String });

fn main() {
    let _ = Form::<Post>::new().components([CheckboxList::new(Post::status).options([("draft", "Draft")])]);
}
