//! A `Secret` reaches nobody: not the browser, the activity log, a client of MCP nor a debug line. A row can't hold
//! one, so the API and MCP read none in a resource's records.

use std::sync::Mutex;

use halogen::action::Actions;
use halogen::ai::{AiAccess, Mcp, Scope, Tool};
use halogen::events::PageSaved;
use halogen::form::{Form, FormData, Secret, TextInput};
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::assert_write_event;
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, Input, PageStore, Panel, Row, any_user};
use laravel::auth::{Access, policy};
use laravel::event;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

pub mod support;

use support::access_tokens::AccessTokens;
use support::renderer::Fixture;
use support::{EDITOR, User};

const STORED: &str = "sk_live_stored";
const TYPED: &str = "sk_live_typed";

pub struct GatewayPolicy;

#[policy]
impl GatewayPolicy {
    pub fn view(_user: &User) -> bool {
        true
    }
}

/// The payment gateway's settings.
#[derive(Debug, Input, Serialize, Deserialize)]
pub struct Gateway {
    name: String,
    key: Secret,
}

/// The gateway's settings as the store holds them: its name and its key.
static GATEWAY: Mutex<(String, String)> = Mutex::new((String::new(), String::new()));

pub struct GatewayStore;

impl PageStore<User> for GatewayStore {
    type Data = Gateway;

    async fn mount(_user: &User) -> laravel::Result<Option<Gateway>> {
        let (name, key) = GATEWAY.lock().unwrap().clone();
        Ok(Some(Gateway {
            name,
            key: Secret::new(key),
        }))
    }

    async fn save(_user: &User, gateway: Gateway) -> laravel::Result<()> {
        *GATEWAY.lock().unwrap() = (gateway.name, gateway.key.expose().to_owned());
        Ok(())
    }
}

#[halogen::page(policy = GatewayPolicy::view, user = User, store = GatewayStore)]
impl halogen::Page for GatewayPage {
    fn components(form: Form<Gateway>) -> Form<Gateway> {
        form.components((TextInput::new(Gateway::name), TextInput::new(Gateway::key)))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Merchant {
    #[row(key)]
    name: String,
}

/// A merchant under every name, whose key the gateway keeps.
pub struct Merchants;

impl TableSource<User> for Merchants {
    type Row = Merchant;

    const SORTABLE: &'static [&'static str] = &["name"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Merchant>> {
        Ok(SourcePage {
            rows: vec![Merchant {
                name: "forge".to_owned(),
            }],
            total: Some(1),
        })
    }
}

impl RecordStore<User> for Merchants {
    const CAPABILITIES: &'static [Capability] = &[
        Capability::Find,
        Capability::Create,
        Capability::Update,
        Capability::Delete,
    ];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Merchant>> {
        Ok(Some(Merchant { name: key.to_owned() }))
    }

    async fn create(&self, _data: FormData<Merchant>, _user: &User) -> laravel::Result<Merchant> {
        unreachable!("no test creates a merchant")
    }

    async fn update(
        &self,
        _key: &str,
        _version: Option<&str>,
        _data: FormData<Merchant>,
        _user: &User,
    ) -> laravel::Result<Stored<Merchant>> {
        unreachable!("no test saves a merchant")
    }

    async fn delete(&self, _key: &str, _user: &User) -> laravel::Result<()> {
        unreachable!("no test deletes a merchant")
    }
}

pub struct MerchantPolicy;

impl MerchantPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _merchant: &Merchant) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _merchant: &Merchant) -> bool {
        true
    }

    pub fn delete(_user: &User, _merchant: &Merchant) -> bool {
        true
    }
}

#[derive(Debug, Input, Serialize, Deserialize)]
pub struct RotateKeyInput {
    key: Secret,
}

/// Replaces a merchant's key, from a modal that the current key fills.
#[derive(Action)]
pub struct RotateKey;

impl Action for RotateKey {
    type Model = Merchant;
    type User = User;
    type Input = RotateKeyInput;

    fn definition(
        definition: ActionDefinition<Merchant, RotateKeyInput>,
    ) -> ActionDefinition<Merchant, RotateKeyInput> {
        definition
            .label("Rotate the key")
            .schema((TextInput::new(RotateKeyInput::key),))
            .fill_with(|_merchant, _: &User| RotateKeyInput {
                key: Secret::new(STORED),
            })
    }

    async fn authorize(_user: &User, _merchant: &Merchant) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_merchant: &mut Merchant, _user: &User, _input: RotateKeyInput) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[halogen::resource(store = Merchants, policy = MerchantPolicy, user = User, slug = "merchants", without_version_check)]
impl halogen::StoreHooks for MerchantResource {
    fn form(form: Form<Merchant>) -> Form<Merchant> {
        form.components((TextInput::new(Merchant::name).required(),))
    }

    fn table(table: Table<Merchant>) -> Table<Merchant> {
        table.columns((TextColumn::new(Merchant::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<RotateKey>()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().action::<RotateKey>()
    }
}

fn create() -> Application {
    support::configure(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .page::<GatewayPage>()
            .resource::<MerchantResource>()
            .access_tokens::<AccessTokens>()
            .mcp(Mcp::new()),
    )
    .with_services(|app| {
        app.instance(Merchants);
    })
    .create()
}

#[laravel::test(app = create)]
async fn the_page_and_its_log_never_see_the_key(app: Application) {
    *GATEWAY.lock().unwrap() = ("The Forge".to_owned(), STORED.to_owned());
    let events = event::fake();

    app.get("/admin/gateway")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_dont_see(STORED);

    // A blank key keeps the stored one.
    app.patch("/admin/gateway")
        .json(json!({ "name": "The Anvil", "key": "" }))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    assert_eq!(*GATEWAY.lock().unwrap(), ("The Anvil".to_owned(), STORED.to_owned()));

    app.patch("/admin/gateway")
        .json(json!({ "name": "The Anvil", "key": TYPED }))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    assert_eq!(GATEWAY.lock().unwrap().1, TYPED);
    assert_write_event::<PageSaved>(&events, |saved| {
        let written = format!("{saved:?}");
        saved.change("key").is_some_and(|change| change.new == "[redacted]")
            && !written.contains(STORED)
            && !written.contains(TYPED)
    });

    let gateway = Gateway {
        name: "The Forge".to_owned(),
        key: Secret::new(STORED),
    };
    assert!(!format!("{gateway:?}").contains(STORED));
}

#[laravel::test(app = create)]
async fn a_modal_and_mcp_never_see_the_key(app: Application) {
    app.get("/admin/merchants/forge/action-modal?action=rotate-key")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_dont_see(STORED);

    let described = app
        .halogen()
        .mcp(&EDITOR)
        .scopes([Scope::Read, Scope::Actions])
        .tool(Tool::DescribeResources, json!({ "resource": "merchants" }))
        .await;
    described.assert_ok();
    let text = described.structured().to_string();
    assert!(!text.contains(STORED), "{text}");
    assert!(text.contains(r#""writeOnly":true"#), "{text}");
}

/// A gateway's webhook, signed with a key of its own.
#[derive(Debug, Input, Serialize, Deserialize)]
pub struct Webhook {
    url: String,
    signing_key: Secret,
}

/// Where old payouts are archived, a plain value that no form field writes.
#[derive(Debug, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Archive {
    bucket: String,
    access_key: Secret,
}

/// A shop's payments, with a secret at each depth that an input's member can hold one.
#[derive(Debug, Input, Serialize, Deserialize)]
pub struct Payments {
    gateway: Gateway,
    fallback_key: Option<Secret>,
    webhooks: laravel::db::Json<Vec<Webhook>>,
    keys_by_region: std::collections::BTreeMap<String, Secret>,
    archive: Archive,
}

// The paths whose schema is `writeOnly`, as a store walks them to find the secrets it encrypts.
fn write_only(schema: &serde_json::Value, path: &str, found: &mut Vec<String>) {
    if schema["writeOnly"] == json!(true) {
        found.push(path.to_owned());
    }
    for (name, property) in schema["properties"].as_object().into_iter().flatten() {
        write_only(property, &format!("{path}.{name}"), found);
    }
    for branch in schema["anyOf"].as_array().into_iter().flatten() {
        write_only(branch, path, found);
    }
    if schema["items"].is_object() {
        write_only(&schema["items"], &format!("{path}[]"), found);
    }
    if schema["additionalProperties"].is_object() {
        write_only(&schema["additionalProperties"], &format!("{path}{{}}"), found);
    }
}

#[test]
fn a_secret_is_write_only_at_any_depth_of_an_input() {
    let schema = <Payments as halogen::action::Input>::json_schema();
    let mut found = Vec::new();
    write_only(schema.as_value(), "", &mut found);
    found.sort();
    found.dedup();
    assert_eq!(
        found,
        [
            ".archive.access_key",
            ".fallback_key",
            ".gateway.key",
            ".keys_by_region{}",
            ".webhooks[].signing_key",
        ],
        "{schema:?}"
    );
    let text = schema.as_value().to_string();
    assert!(!text.contains("$ref") && !text.contains("$schema"), "{text}");
}
