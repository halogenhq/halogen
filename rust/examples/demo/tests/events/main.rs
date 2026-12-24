//! Events: the meetups, their agenda and guest speakers, and the venues they are held at.

#[path = "../support/mod.rs"]
mod support;

mod actions;
mod agenda;
mod agenda_pages;
mod api;
mod calendar;
mod deleted_files;
mod description;
mod file_viewer;
mod fill;
mod form;
mod hidden_entries;
mod hidden_fields;
mod item_secrets;
mod left_out_pages;
mod list;
mod mcp;
mod meetup_photos;
mod number_rules;
mod photos;
mod reactivity;
mod relation_pages;
mod replicate;
mod selects;
mod slides;
mod speakers;
mod stack;
mod topics;
mod undo;
mod unviewed_files;
mod unviewed_titles;
mod venue_import;
mod venues;
mod write_order;

use app::models::Meetup;
use laravel::model::create;
use laravel::testing::TestResponse;
use serde_json::{Value, json};

/// When the meetups of these tests start, as the date and time pickers send it.
const STARTS_AT: &str = "2027-03-04T11:00:00Z";

/// When they end, three hours later.
const ENDS_AT: &str = "2027-03-04T14:00:00Z";

/// An in-person talk called `title`, a week from now.
async fn meetup(title: &str) -> laravel::Result<Meetup> {
    create!(Meetup::factory() { title: title }).await
}

/// The meetup called `title` that a save wrote.
async fn saved(title: &str) -> laravel::Result<Meetup> {
    Ok(Meetup::first_where(Meetup::title.eq(title))
        .await?
        .expect("the meetup is saved"))
}

/// A save's input of a meetup called `title` that runs from [`STARTS_AT`] to [`ENDS_AT`], with `fields`
/// besides.
fn input(title: &str, fields: Value) -> Value {
    let mut input = json!({ "title": title, "starts_at": STARTS_AT, "ends_at": ENDS_AT });
    if let Value::Object(fields) = fields {
        input.as_object_mut().unwrap().extend(fields);
    }
    input
}

/// The names of the fields that a JSON response's errors name, in order.
#[track_caller]
fn error_names(response: &TestResponse) -> Vec<String> {
    response.assert_status(422);
    let errors = response.json()["errors"].clone();
    errors.as_object().expect("the errors").keys().cloned().collect()
}
