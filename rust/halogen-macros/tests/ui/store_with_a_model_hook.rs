mod support;

use halogen::form::Form;
use halogen::store::RecordStore;
use halogen::table::{SourcePage, SourceQuery, Table, TableSource};
use laravel::auth::policy;
use laravel::db::Builder;
use serde::Serialize;
use support::User;

#[derive(Clone, Serialize, halogen::Row)]
pub struct Note {
    #[row(key)]
    pub id: String,
}

pub struct NoteStore;

impl TableSource<User> for NoteStore {
    type Row = Note;

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Note>> {
        Ok(SourcePage { rows: Vec::new(), total: Some(0) })
    }
}

impl RecordStore<User> for NoteStore {}

pub struct NotePolicy;

#[policy]
impl NotePolicy {
    pub fn view_any(_user: &User) -> bool {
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
}

// A store lists, finds and writes its records itself, so `StoreHooks` has no `query`.
#[halogen::resource(store = NoteStore, policy = NotePolicy, user = User)]
impl halogen::StoreHooks for NoteResource {
    fn form(form: Form<Note>) -> Form<Note> {
        form
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table
    }

    fn query(query: Builder<Note>, _user: Option<&User>, _: &()) -> Builder<Note> {
        query
    }
}

// Nor has it a model's deletion time.
#[halogen::resource(store = NoteStore, policy = NotePolicy, user = User, soft_deletes = Note::id)]
impl halogen::StoreHooks for TrashedNoteResource {
    fn form(form: Form<Note>) -> Form<Note> {
        form
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table
    }
}

fn main() {}
