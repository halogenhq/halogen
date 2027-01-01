//! The application of the crate's tests: deliveries, parcels and pallets, whose keys are an integer, a UUID and a ULID,
//! each signed by whoever receives it. It runs on SQLite, or on the database that `DATABASE_URL` names.

mod plugin;
mod records;

use halogen::accounts::HasImpersonation;
use halogen::action::{Actions, DeleteAction, ReplicateAction};
use halogen::ai::{self, Grant, PersonalAccessToken, TokenCredential};
use halogen::api::{Api, ApiAccess};
use halogen::entries::Infolist;
use halogen::form::{Form, TextInput, Toggle};
use halogen::store::AccessTokenStore;
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Input, Panel, PolicyAbility, ability, any_user};
use halogen_react::React;
use halogen_signature::{Signature, SignatureValue, Signatures};
use laravel::Application;
use laravel::auth::{Access, Authenticatable, UserProvider};
use laravel::db::{self, Json};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::model::{create, model};
use laravel::str::{Ulid, Uuid};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

laravel::db::migrations!(fn record_tables = "tests/migrations/records");
laravel::db::migrations!(fn integer_signatures = "tests/migrations/integers");
laravel::db::migrations!(fn uuid_signatures = "tests/migrations/uuids");
laravel::db::migrations!(fn ulid_signatures = "tests/migrations/ulids");

#[model]
pub struct Delivery {
    pub id: i64,
    pub title: String,
}

#[model]
pub struct Parcel {
    pub id: Uuid,
    pub title: String,
    pub deleted_at: Option<Timestamp>,
}

#[model]
pub struct Pallet {
    pub id: Ulid,
    pub title: String,
}

#[model(table = "halogen_access_tokens")]
pub struct AccessToken {
    pub id: Ulid,
    pub user_id: i64,
    pub panel: String,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub scopes: Json<Grant>,
    pub expires_at: Timestamp,
    pub last_used_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

// The derive finds the user in a table, and the members have none.
impl AccessTokenStore<Member> for AccessToken {
    async fn create(member: &Member, row: ai::AccessTokenRow) -> laravel::Result<PersonalAccessToken> {
        let ai::AccessTokenRow {
            panel,
            name,
            token_hash,
            grant,
            expires_at,
            ..
        } = row;
        let (user_id, scopes) = (member.id, Json(grant));
        let created = create!(AccessToken {
            user_id,
            panel,
            name,
            token_hash,
            scopes,
            expires_at
        })
        .await?;
        Ok(personal(created))
    }

    async fn tokens(member: &Member, panel: &str) -> laravel::Result<Vec<PersonalAccessToken>> {
        let tokens = AccessToken::query()
            .filter(AccessToken::user_id.eq(member.id))
            .filter(AccessToken::panel.eq(panel))
            .get()
            .await?;
        Ok(tokens.into_iter().map(personal).collect())
    }

    async fn find(id: &str) -> laravel::Result<Option<TokenCredential<Member>>> {
        let Ok(key) = id.parse::<Ulid>() else {
            return Ok(None);
        };
        let Some(row) = AccessToken::query().filter(AccessToken::id.eq(key)).first().await? else {
            return Ok(None);
        };
        let hash = row.token_hash.clone();
        Ok(Staff
            .find(&row.user_id)
            .await?
            .map(|member| TokenCredential::new(member, personal(row), hash)))
    }

    async fn touch(_id: &str) -> laravel::Result<()> {
        Ok(())
    }

    async fn revoke(_member: &Member, _panel: &str, _id: &str) -> laravel::Result<()> {
        Ok(())
    }

    async fn prune(_before: Timestamp) -> laravel::Result<u64> {
        Ok(0)
    }
}

fn personal(row: AccessToken) -> PersonalAccessToken {
    PersonalAccessToken::new(
        row.id.to_string(),
        row.panel,
        row.name,
        row.scopes.0,
        row.created_at,
        row.expires_at,
    )
}

/// A member of the staff. Ada clears a signature that isn't closed, Bao changes nothing, and Dan hands a delivery over.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub id: i64,
}

const ADA: Member = Member { id: 1 };
const BAO: Member = Member { id: 2 };
const DAN: Member = Member { id: 3 };

impl Authenticatable for Member {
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

impl HasImpersonation for Member {
    fn can_impersonate(&self) -> bool {
        *self == ADA
    }

    async fn find_for_impersonation(id: i64) -> laravel::Result<Option<Member>> {
        Staff.find(&id).await
    }
}

// The API finds the user of a token.
struct Staff;

impl UserProvider for Staff {
    type User = Member;

    async fn find(&self, id: &i64) -> laravel::Result<Option<Member>> {
        Ok([ADA, BAO, DAN].into_iter().find(|member| member.id == *id))
    }

    async fn find_for_login(&self, _login: &str) -> laravel::Result<Option<Member>> {
        Ok(None)
    }

    async fn update_password(&self, _member: &Member, _password: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _member: &Member, _token: &str) -> laravel::Result<()> {
        Ok(())
    }
}

pub struct DeliveryPolicy;

impl DeliveryPolicy {
    pub fn view_any(_member: &Member) -> bool {
        true
    }

    pub fn view(_member: &Member, _delivery: &Delivery) -> bool {
        true
    }

    pub fn create(member: &Member) -> bool {
        *member != BAO
    }

    pub fn update(member: &Member, _delivery: &Delivery) -> bool {
        *member != BAO
    }

    pub fn delete(member: &Member, _delivery: &Delivery) -> bool {
        *member == ADA
    }

    pub fn clear_signature(member: &Member, delivery: &Delivery) -> bool {
        *member == ADA && delivery.title != "Closed"
    }
}

pub struct ParcelPolicy;

impl ParcelPolicy {
    pub fn view_any(_member: &Member) -> bool {
        true
    }

    pub fn view(_member: &Member, _parcel: &Parcel) -> bool {
        true
    }

    pub fn create(_member: &Member) -> bool {
        true
    }

    pub fn update(_member: &Member, _parcel: &Parcel) -> bool {
        true
    }

    pub fn delete(_member: &Member, _parcel: &Parcel) -> bool {
        true
    }

    pub fn restore(_member: &Member, _parcel: &Parcel) -> bool {
        true
    }

    pub fn force_delete(_member: &Member, _parcel: &Parcel) -> bool {
        true
    }
}

pub struct PalletPolicy;

impl PalletPolicy {
    pub fn view_any(_member: &Member) -> bool {
        true
    }

    pub fn view(_member: &Member, _pallet: &Pallet) -> bool {
        true
    }

    pub fn create(_member: &Member) -> bool {
        true
    }

    pub fn update(_member: &Member, _pallet: &Pallet) -> bool {
        true
    }

    pub fn delete(_member: &Member, _pallet: &Pallet) -> bool {
        true
    }
}

const STATEMENT: &str = "I received the parcels in good order.";

fn receipt() -> Signature<Delivery> {
    Signature::new("receipt")
        .label("Received by")
        .statement(STATEMENT)
        .clearable_for(ability!(DeliveryPolicy::clear_signature))
}

/// Signs a delivery, in a transaction that a late one rolls back, once it wrote the delivery's title.
#[derive(Action)]
struct HandOver;

#[derive(Input, Serialize, Deserialize)]
struct HandOverInput {
    receipt: SignatureValue,
    late: bool,
}

impl Action for HandOver {
    type Model = Delivery;
    type User = Member;
    type Input = HandOverInput;

    fn definition(definition: ActionDefinition<Delivery, HandOverInput>) -> ActionDefinition<Delivery, HandOverInput> {
        definition.schema((
            receipt().input(HandOverInput::receipt),
            Toggle::new(HandOverInput::late),
        ))
    }

    async fn authorize(member: &Member, _delivery: &Delivery) -> laravel::Result<Access> {
        Ok((*member == DAN).into())
    }

    async fn handle(delivery: &mut Delivery, _member: &Member, input: HandOverInput) -> laravel::Result<ActionResult> {
        delivery.update().title("At the door").await?;
        db::transaction(async |_| {
            receipt().sign(delivery, input.receipt).await?;
            if input.late {
                laravel::abort!(409, "The round is over.");
            }
            Ok(())
        })
        .await?;
        Ok(ActionResult::success("Handed over."))
    }
}

/// The title of a delivery whose save fails once it is signed.
const DOOMED: &str = "Doomed";

#[halogen::resource(model = Delivery, policy = DeliveryPolicy, user = Member, record_title_attribute = Delivery::title)]
impl halogen::ResourceHooks for DeliveryResource {
    fn form(form: Form<Delivery>) -> Form<Delivery> {
        form.components((TextInput::new(Delivery::title).required(), receipt().field()))
    }

    fn infolist(infolist: Infolist<Delivery>) -> Infolist<Delivery> {
        infolist.components((receipt().entry(),))
    }

    fn table(table: Table<Delivery>) -> Table<Delivery> {
        table
            .columns((TextColumn::new(Delivery::title), receipt().column()))
            .filters([receipt().filter::<Member>()])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<HandOver>().add::<ReplicateAction>().add::<DeleteAction>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().create().update()
    }

    async fn after_create(delivery: &Delivery, _input: &(), _member: &Member) -> laravel::Result<()> {
        fail_if_doomed(delivery)
    }

    async fn after_save(delivery: &Delivery, _input: &(), _member: &Member) -> laravel::Result<()> {
        fail_if_doomed(delivery)
    }
}

fn fail_if_doomed(delivery: &Delivery) -> laravel::Result<()> {
    if delivery.title == DOOMED {
        laravel::abort!(409, "The save fails late.");
    }
    Ok(())
}

#[halogen::resource(model = Parcel, policy = ParcelPolicy, user = Member, soft_deletes = Parcel::deleted_at)]
impl halogen::ResourceHooks for ParcelResource {
    fn form(form: Form<Parcel>) -> Form<Parcel> {
        form.components((
            TextInput::new(Parcel::title).required(),
            Signature::new("receipt").field(),
        ))
    }

    fn table(table: Table<Parcel>) -> Table<Parcel> {
        let receipt = Signature::new("receipt");
        table
            .columns((TextColumn::new(Parcel::title), receipt.column()))
            .filters([receipt.filter::<Member>()])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DeleteAction>()
    }
}

#[halogen::resource(model = Pallet, policy = PalletPolicy, user = Member)]
impl halogen::ResourceHooks for PalletResource {
    fn form(form: Form<Pallet>) -> Form<Pallet> {
        form.components((
            TextInput::new(Pallet::title).required(),
            Signature::new("receipt").field(),
        ))
    }

    fn table(table: Table<Pallet>) -> Table<Pallet> {
        let receipt = Signature::new("receipt");
        table
            .columns((TextColumn::new(Pallet::title), receipt.column()))
            .filters([receipt.filter::<Member>()])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DeleteAction>()
    }
}

fn signatures() -> Signatures {
    Signatures::new()
        .disk("local")
        .owner::<Delivery>()
        .owner::<Parcel>()
        .owner::<Pallet>()
}

fn panel(plugin: Signatures) -> Panel<Member> {
    Panel::new(any_user::<Member>)
        .renderer::<React>()
        .timezone("Asia/Ho_Chi_Minh")
        .impersonation()
        .access_tokens::<AccessToken>()
        .api(Api::new())
        .plugin_with(plugin)
        .resource::<DeliveryResource>()
        .resource::<ParcelResource>()
        .resource::<PalletResource>()
}

/// The application of `panel`, whose table of signatures `signatures` makes for one kind of key.
fn configure(panel: Panel<Member>, signatures: db::Migrations) -> ApplicationBuilder {
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", "sqlite::memory:")
        .refresh_database()
        .with_migrations(record_tables())
        .with_migrations(signatures)
        .with_services(|app| {
            app.instance(Staff);
        })
        .with_auth(|auth, _| {
            auth.session::<Staff>();
        })
        .with_providers(|providers| {
            providers.add(panel);
        });
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
}

fn application(panel: Panel<Member>, signatures: db::Migrations) -> Application {
    configure(panel, signatures).create()
}

fn create() -> Application {
    application(panel(signatures()), integer_signatures())
}

/// Answers as a roles plugin does: Dan's role holds the ability to clear, which the policy refuses, and nobody
/// else's does.
async fn grants_dan_the_clear(member: &Member, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    let clears = PolicyAbility::of_record("DeliveryPolicy", "clear_signature");
    Ok((ability == clears).then(|| *member == DAN))
}

fn create_with_roles() -> Application {
    application(
        panel(signatures()).authorize_with(grants_dan_the_clear),
        integer_signatures(),
    )
}

fn create_with_uuids() -> Application {
    application(panel(signatures()), uuid_signatures())
}

fn create_with_ulids() -> Application {
    application(panel(signatures()), ulid_signatures())
}
