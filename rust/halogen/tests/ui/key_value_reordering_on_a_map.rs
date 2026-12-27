mod support;

use std::collections::BTreeMap;

use halogen::form::{Form, KeyValue};
use laravel::db::Json;

support::model!(Venue { id: i64, details: Json<BTreeMap<String, String>> });

fn main() {
    let _ = Form::<Venue>::new().components([KeyValue::new(Venue::details).without_reordering_buttons()]);
}
