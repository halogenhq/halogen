mod support;

use halogen::form::Form;
use halogen::store::RecordStore;
use halogen::table::{SourcePage, SourceQuery, Table, TableSource};
use laravel::auth::Authenticatable;
use serde::Serialize;

pub trait NoteUser: Authenticatable + Serialize {}

#[derive(Clone, Serialize, halogen::Row)]
pub struct Note {
    #[row(key)]
    pub id: String,
}

pub struct NoteStore;

impl<U: NoteUser> TableSource<U> for NoteStore {
    type Row = Note;

    async fn records(&self, _query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<Note>> {
        Ok(SourcePage { rows: Vec::new(), total: Some(0) })
    }
}

impl<U: NoteUser> RecordStore<U> for NoteStore {}

pub struct NotePolicy;

// The parameter is the user, so the argument names a second one.
#[halogen::resource(store = NoteStore, policy = NotePolicy, user = support::User)]
impl<U: NoteUser> halogen::StoreHooks for NoteResource<U> {
    fn form(form: Form<Note>) -> Form<Note> {
        form
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table
    }
}

// A store is named by its type, never by a parameter of the resource.
#[halogen::resource(store = NoteStore, policy = NotePolicy)]
impl<U: NoteUser, S: RecordStore<U>> halogen::StoreHooks for StoredNoteResource<U, S> {
    fn form(form: Form<Note>) -> Form<Note> {
        form
    }

    fn table(table: Table<Note>) -> Table<Note> {
        table
    }
}

fn main() {}
