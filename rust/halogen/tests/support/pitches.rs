use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use halogen::Row;
use halogen::form::{Form, TextInput};
use halogen::macro_support::{BoxFuture, HasKey, StoredRecords};
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use serde::Serialize;
use serde_json::Value;

use crate::support::User;
use crate::support::tenants::{ANVIL, FORGE};

/// A pitch for a publication, whose title is its key.
#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Pitch {
    #[row(key)]
    title: String,
    publication_id: i64,
}

/// The Anvil's pitch, as the store holds it.
pub(super) fn anvil_pitch() -> Pitch {
    Pitch {
        title: "anvil-pitch".to_owned(),
        publication_id: ANVIL.id,
    }
}

/// Every publication's pitches, in memory, which the panel reads under the request's tenant unless
/// the store is told to forget it.
pub struct Pitches {
    pitches: Mutex<Vec<Pitch>>,
    pub(super) forgets_the_tenant: AtomicBool,
}

impl Default for Pitches {
    fn default() -> Self {
        Self {
            pitches: Mutex::new(vec![
                Pitch {
                    title: "forge-pitch".to_owned(),
                    publication_id: FORGE.id,
                },
                anvil_pitch(),
            ]),
            forgets_the_tenant: AtomicBool::new(false),
        }
    }
}

impl Pitches {
    /// The pitches of the request's tenant, or every pitch once the store forgets the tenant.
    fn scoped(&self) -> laravel::Result<Vec<Pitch>> {
        let pitches = self.pitches.lock().unwrap().clone();
        if self.forgets_the_tenant.load(Ordering::SeqCst) {
            return Ok(pitches);
        }
        let tenant = halogen::tenancy::key_as::<i64>().ok_or_else(|| laravel::Error::msg("no tenant"))?;
        Ok(pitches
            .into_iter()
            .filter(|pitch| pitch.publication_id == tenant)
            .collect())
    }
}

impl TableSource<User> for Pitches {
    type Row = Pitch;

    const SORTABLE: &'static [&'static str] = &["title"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Pitch>> {
        let rows = self.scoped()?;
        let total = rows.len() as u64;
        Ok(SourcePage {
            rows,
            total: Some(total),
        })
    }
}

impl RecordStore<User> for Pitches {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Update, Capability::Delete];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Pitch>> {
        Ok(self.scoped()?.into_iter().find(|pitch| pitch.title == key))
    }

    async fn update(
        &self,
        key: &str,
        _version: Option<&str>,
        data: halogen::form::FormData<Pitch>,
        _user: &User,
    ) -> laravel::Result<Stored<Pitch>> {
        if !self.scoped()?.iter().any(|pitch| pitch.title == key) {
            return Err(laravel::abort(404));
        }
        let mut pitches = self.pitches.lock().unwrap();
        let pitch = pitches
            .iter_mut()
            .find(|pitch| pitch.title == key)
            .ok_or_else(|| laravel::abort(404))?;
        if let Some(title) = data.get(Pitch::title) {
            pitch.title = title;
        }
        Ok(Stored::Saved(pitch.clone()))
    }

    async fn delete(&self, key: &str, _user: &User) -> laravel::Result<()> {
        self.pitches.lock().unwrap().retain(|pitch| pitch.title != key);
        Ok(())
    }
}

impl HasKey for Pitch {
    type Key = String;

    const KEY_COLUMN: &'static str = "title";
}

impl StoredRecords for Pitch {
    fn stored(key: Value) -> BoxFuture<'static, Option<Value>> {
        Box::pin(async move {
            let pitches = laravel::resolve::<Pitches>().await?;
            let pitch = pitches
                .pitches
                .lock()
                .unwrap()
                .iter()
                .find(|pitch| Value::String(pitch.title.clone()) == key)
                .cloned();
            Ok(pitch.map(serde_json::to_value).transpose()?)
        })
    }

    fn stored_count() -> BoxFuture<'static, u64> {
        Box::pin(async move {
            let pitches = laravel::resolve::<Pitches>().await?;
            let count = pitches.pitches.lock().unwrap().len() as u64;
            Ok(count)
        })
    }
}

/// Everyone writes pitches.
pub struct PitchPolicy;

impl PitchPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _pitch: &Pitch) -> bool {
        true
    }

    pub fn delete(_user: &User, _pitch: &Pitch) -> bool {
        true
    }
}

#[halogen::resource(store = Pitches, policy = PitchPolicy, user = User, slug = "pitches", without_create_page)]
impl halogen::StoreHooks for PitchResource {
    fn form(form: Form<Pitch>) -> Form<Pitch> {
        form.components((TextInput::new(Pitch::title).required(),))
    }

    fn table(table: Table<Pitch>) -> Table<Pitch> {
        table.columns((TextColumn::new(Pitch::title),))
    }
}
