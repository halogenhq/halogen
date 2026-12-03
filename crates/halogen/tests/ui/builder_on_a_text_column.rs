mod support;

use halogen::form::{Builder, Form};

support::model!(Page { id: i64, content: String });

fn main() {
    let _ = Form::<Page>::new().components((Builder::new(Page::content),));
}
