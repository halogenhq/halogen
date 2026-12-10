//! The tenant isolation kit, over a record store that keeps each publication's pitches to the
//! request's tenant: `assert_tenant_isolation` passes for a pitch of The Anvil under The Forge, and
//! fails, naming the request, once the store forgets the tenant, a hostile configuration that the
//! reference app has no place for.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use halogen::form::{Form, TextInput};
use halogen::macro_support::{BoxFuture, HasKey, StoredRecords};
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::assert_tenant_isolation;
use halogen::{HasTenants, Panel, Renderer, Row, Tenant, any_user, schema};
use laravel::auth::{Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::hash::PasswordHash;
use laravel::routing::RouteModel;
use laravel::testing::prelude::*;
use laravel::url::RouteParam;
use serde::Serialize;
use serde_json::Value;

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Clone, Serialize)]
pub struct User {
    id: i64,
}

impl Authenticatable for User {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

/// The session guard's provider, which finds no user: each request is sent `acting_as` its user.
struct Users;

impl UserProvider for Users {
    type User = User;

    async fn find(&self, _id: &i64) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn find_for_login(&self, _login: &str) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn update_password(&self, _user: &User, _password: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _user: &User, _token: &str) -> laravel::Result<()> {
        Ok(())
    }
}

/// An editor of The Forge alone.
const EDITOR: User = User { id: 1 };

/// A publication, found by its slug, its route key.
#[derive(Debug, Clone, Serialize)]
pub struct Publication {
    id: i64,
    slug: &'static str,
    name: &'static str,
}

const FORGE: Publication = Publication {
    id: 1,
    slug: "forge",
    name: "The Forge",
};
const ANVIL: Publication = Publication {
    id: 2,
    slug: "anvil",
    name: "The Anvil",
};

impl RouteModel for Publication {
    const PARAMETER: &'static str = "tenant";
    type Key = String;

    async fn find(slug: String) -> laravel::Result<Option<Self>> {
        Ok([FORGE, ANVIL].into_iter().find(|publication| publication.slug == slug))
    }
}

impl RouteParam for Publication {
    fn to_route_param(&self) -> String {
        self.slug.to_owned()
    }
}

impl HasKey for Publication {
    type Key = i64;

    const KEY_COLUMN: &'static str = "id";
}

impl Tenant for Publication {
    fn name(&self) -> String {
        self.name.to_owned()
    }
}

impl HasTenants<Publication> for User {
    async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
        Ok(vec![FORGE])
    }

    async fn can_access_tenant(&self, publication: &Publication) -> laravel::Result<bool> {
        Ok(publication.id == FORGE.id)
    }
}

/// A pitch for a publication, whose title is its key.
#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Pitch {
    #[row(key)]
    title: String,
    publication_id: i64,
}

/// Every publication's pitches, in memory, which the panel reads under the request's tenant unless
/// the store is told to forget it.
pub struct Pitches {
    pitches: Mutex<Vec<Pitch>>,
    forgets_the_tenant: AtomicBool,
}

impl Default for Pitches {
    fn default() -> Self {
        Self {
            pitches: Mutex::new(vec![
                Pitch {
                    title: "forge-pitch".to_owned(),
                    publication_id: FORGE.id,
                },
                Pitch {
                    title: "anvil-pitch".to_owned(),
                    publication_id: ANVIL.id,
                },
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
        let tenant = halogen::tenancy::key::<Publication>()?;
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
impl PitchResource {
    fn form(form: Form<Pitch>) -> Form<Pitch> {
        form.components((TextInput::new(Pitch::title).required(),))
    }

    fn table(table: Table<Pitch>) -> Table<Pitch> {
        table.columns((TextColumn::new(Pitch::title),))
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .tenant::<Publication>()
        .resource::<PitchResource>()
}

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
            app.instance(Pitches::default());
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_providers(|providers| {
            providers.add(panel());
        })
        .create()
}

/// The Anvil's pitch, as the store holds it.
fn anvil_pitch() -> Pitch {
    Pitch {
        title: "anvil-pitch".to_owned(),
        publication_id: ANVIL.id,
    }
}

#[laravel::test(app = create)]
async fn a_tenant_reaches_nothing_of_another(app: Application) -> laravel::Result<()> {
    assert_tenant_isolation::<PitchResource, _>(&app, &EDITOR, &FORGE, &anvil_pitch()).await
}

#[laravel::test(app = create)]
#[should_panic(expected = "expected the table not to show the record `anvil-pitch`")]
async fn a_store_that_forgets_the_tenant_fails_the_kit(app: Application) {
    app.resolve::<Pitches>()
        .await
        .forgets_the_tenant
        .store(true, Ordering::SeqCst);
    assert_tenant_isolation::<PitchResource, _>(&app, &EDITOR, &FORGE, &anvil_pitch())
        .await
        .unwrap();
}
