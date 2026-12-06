mod support;

use halogen::entries::{Infolist, RepeatableEntry};
use serde_json::Value;
use sqlx::types::Json;

support::model!(Meetup { speakers: Json<Vec<Value>>, topics: String });

fn main() {
    let _ = Infolist::<Meetup>::new().components((RepeatableEntry::<Meetup, Value>::new(Meetup::speakers),));
    let _ = Infolist::<Meetup>::new().components((RepeatableEntry::<Meetup, Value>::new(Meetup::topics),));
}
