mod support;

// The user of a resource that names none.
mod models {
    pub use super::support::User;
}

use halogen::form::Form;
use halogen::table::{SourcePage, SourceQuery, Table, TableSource};
use laravel::auth::policy;
use serde::{Deserialize, Serialize};
use support::User;

#[derive(Clone, Serialize, halogen::Row)]
pub struct Note {
    #[row(key)]
    pub id: String,
}

pub struct Notes;

impl TableSource<User> for Notes {
    type Row = Note;

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Note>> {
        Ok(SourcePage { rows: Vec::new(), total: Some(0) })
    }
}

pub struct NotePolicy;

#[policy]
impl NotePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _note: &Note) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _note: &Note) -> bool {
        false
    }

    pub fn delete(_user: &User, _note: &Note) -> bool {
        false
    }

    pub fn view_settings(_user: &User) -> bool {
        true
    }
}

// A resource's store implements `RecordStore`, and a page's implements `PageStore`.
#[halogen::resource(store = Notes, policy = NotePolicy)]
impl halogen::StoreHooks for NoteResource {
    fn form(form: Form<Note>) -> Form<Note> {
        form
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Settings {
    pub name: String,
}

#[halogen::page(title = "Settings", policy = NotePolicy::view_settings, store = Notes)]
impl halogen::Page for SettingsPage {
    fn components(form: Form<Settings>) -> Form<Settings> {
        form
    }
}

fn main() {}
