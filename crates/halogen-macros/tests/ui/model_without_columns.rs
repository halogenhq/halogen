mod support;

use halogen::form::{Form, TextInput};
use halogen::table::Table;
use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;
use support::User;

/// A model without its `halogen::columns!(Note);` line.
#[model]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct NotePolicy;

#[policy]
impl NotePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _note: &Note) -> bool {
        true
    }

    pub fn delete(_user: &User, _note: &Note) -> bool {
        true
    }
}

#[halogen::resource(model = Note, policy = NotePolicy, user = User)]
impl NoteResource {
    fn form(form: Form<Note>) -> Form<Note> {
        form.components((TextInput::new(Note::title),))
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table
    }
}

fn main() {}
