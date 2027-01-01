//! The Settings plugin conforms to the panel's plugin contract, and in an application of its own it keeps
//! a group's values typed, its secrets encrypted and out of every read, and each tenant's apart. A page
//! over its store reads the row, whatever the cache keeps, and merges a save that another overtook. The
//! tests run on SQLite, or on the database that `DATABASE_URL` names.

use std::collections::BTreeMap;

use halogen::form::{Form, Secret, TextInput};
use halogen::testing::prelude::*;
use halogen::testing::{FixtureUser, assert_plugin_conforms, plugin_app};
use halogen::{HasTenants, Input, Panel, Tenant, any_user};
use halogen_react::React;
use halogen_settings::{Group, Settings, Store, TenantStore};
use laravel::Application;
use laravel::auth::policy;
use laravel::cache;
use laravel::crypt::{Cipher, Encrypter};
use laravel::db::{self, col, values};
use laravel::model::model;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

laravel::db::migrations!(fn fixtures = "tests/migrations");

const KEY: &str = "sk_live_stored";
const SIGNING_SECRET: &str = "whsec_stored";
const CACHED: &str = "halogen-settings:payments:";

#[derive(Debug, Clone, PartialEq, Input, Serialize, Deserialize)]
pub struct Payments {
    provider: String,
    retries: i64,
    api_key: Secret,
    webhook: Webhook,
}

impl Default for Payments {
    fn default() -> Self {
        Self {
            provider: "stripe".to_owned(),
            retries: 3,
            api_key: Secret::default(),
            webhook: Webhook::default(),
        }
    }
}

impl Group for Payments {
    const NAME: &'static str = "payments";
}

/// Where the provider calls back, which no page field edits.
#[derive(Debug, Clone, PartialEq, Input, Serialize, Deserialize)]
pub struct Webhook {
    url: String,
    signing_secret: Secret,
    timeout: i64,
}

impl Default for Webhook {
    fn default() -> Self {
        Self {
            url: String::new(),
            signing_secret: Secret::default(),
            timeout: 10,
        }
    }
}

/// A group that holds its secrets under an `Option`, in a list of nested groups, in a map and in a plain
/// serde struct.
#[derive(Debug, Clone, Default, PartialEq, Input, Serialize, Deserialize)]
pub struct Vault {
    fallback_key: Option<Secret>,
    endpoints: Vec<Endpoint>,
    signing: BTreeMap<String, Secret>,
    provider: Provider,
}

impl Group for Vault {
    const NAME: &'static str = "vault";
}

#[derive(Debug, Clone, PartialEq, Input, Serialize, Deserialize)]
pub struct Endpoint {
    url: String,
    secret: Secret,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Provider {
    name: String,
    token: Secret,
}

/// A group that holds its secrets in enums, in a tuple, in a map by number and in a type that holds itself.
#[derive(Debug, Clone, Default, PartialEq, Input, Serialize, Deserialize)]
pub struct Gateways {
    primary: Gateway,
    fallback: Option<Alternative>,
    pair: Option<(String, Secret)>,
    regions: BTreeMap<i64, Secret>,
    chain: Option<Link>,
}

impl Group for Gateways {
    const NAME: &'static str = "gateways";
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub enum Gateway {
    #[default]
    Off,
    Stripe {
        key: Secret,
    },
    Token(Secret),
}

/// Two of its kinds name a member alike, and one keeps no secret there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Alternative {
    Adyen { key: Secret },
    Braintree { key: Secret, merchant: String },
    Manual { key: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Link {
    token: Secret,
    next: Option<Box<Link>>,
}

fn gateways() -> Gateways {
    Gateways {
        primary: Gateway::Stripe {
            key: Secret::new("sk_live_stripe"),
        },
        fallback: Some(Alternative::Braintree {
            key: Secret::new("sk_live_braintree"),
            merchant: "forge".to_owned(),
        }),
        pair: Some(("eu".to_owned(), Secret::new("sk_live_pair"))),
        regions: BTreeMap::from([(49, Secret::new("sk_live_region"))]),
        chain: Some(Link {
            token: Secret::new("sk_live_first"),
            next: Some(Box::new(Link {
                token: Secret::new("sk_live_second"),
                next: None,
            })),
        }),
    }
}

const GATEWAY_SECRETS: [&str; 6] = [
    "sk_live_stripe",
    "sk_live_braintree",
    "sk_live_pair",
    "sk_live_region",
    "sk_live_first",
    "sk_live_second",
];

/// The tenant of the panel with teams.
#[model(route_key = "slug")]
pub struct Team {
    pub id: i64,
    pub name: String,
    pub slug: String,
}

impl Tenant for Team {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl HasTenants<Team> for FixtureUser {
    async fn tenants(&self) -> laravel::Result<Vec<Team>> {
        Team::query().order_by(Team::id.asc()).get().await
    }

    async fn can_access_tenant(&self, _team: &Team) -> laravel::Result<bool> {
        Ok(true)
    }
}

pub struct PaymentsPolicy;

#[policy]
impl PaymentsPolicy {
    pub fn view(_user: &FixtureUser) -> bool {
        true
    }
}

fn form(form: Form<Payments>) -> Form<Payments> {
    form.components((
        TextInput::new(Payments::provider).required(),
        TextInput::new(Payments::retries),
        TextInput::new(Payments::api_key),
    ))
}

#[halogen::page(policy = PaymentsPolicy::view, user = FixtureUser, store = Store<Payments>)]
impl halogen::Page for PaymentsPage {
    fn components(form: Form<Payments>) -> Form<Payments> {
        self::form(form)
    }
}

#[halogen::page(policy = PaymentsPolicy::view, user = FixtureUser, store = TenantStore<Payments, Team>)]
impl halogen::Page for TeamPaymentsPage {
    fn components(form: Form<Payments>) -> Form<Payments> {
        self::form(form)
    }
}

/// A panel without tenants, where the tenant's page has none to read its group under.
fn create() -> Application {
    application(
        Panel::new(any_user::<FixtureUser>)
            .renderer::<React>()
            .plugin::<Settings>()
            .page::<PaymentsPage>()
            .page::<TeamPaymentsPage>(),
    )
}

fn create_with_teams() -> Application {
    application(
        Panel::new(any_user::<FixtureUser>)
            .renderer::<React>()
            .tenant::<Team>()
            .plugin::<Settings>()
            .page::<TeamPaymentsPage>(),
    )
}

fn application(panel: Panel<FixtureUser>) -> Application {
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel).with_migrations(fixtures());
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

fn ada() -> FixtureUser {
    FixtureUser::new(1, "Ada")
}

fn payments(provider: &str, api_key: &str) -> FormData<Payments> {
    FormData::new()
        .set(Payments::provider, provider)
        .set(Payments::retries, 3)
        .set(Payments::api_key, Secret::new(api_key))
}

async fn payload(tenant: &str) -> laravel::Result<String> {
    stored(Payments::NAME, tenant).await
}

async fn stored(name: &str, tenant: &str) -> laravel::Result<String> {
    let payload: Option<String> = db::table("halogen_settings")
        .filter(col("name").eq(name))
        .filter(col("tenant").eq(tenant))
        .value("payload")
        .await?;
    Ok(payload.unwrap_or_default())
}

async fn teams() -> laravel::Result<(Team, Team)> {
    for (id, name, slug) in [(1, "The Forge", "forge"), (2, "The Anvil", "anvil")] {
        db::table("teams")
            .insert(values! { id: id, name: name, slug: slug })
            .await?;
    }
    let mut teams = Team::query().order_by(Team::id.asc()).get().await?.into_iter();
    Ok((teams.next().expect("The Forge"), teams.next().expect("The Anvil")))
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<FixtureUser, React>(Settings);
}

#[laravel::test(app = create)]
async fn a_group_is_typed_and_its_secrets_are_encrypted_in_the_table_and_the_cache(
    _app: Application,
) -> laravel::Result<()> {
    assert_eq!(Payments::load().await?, Payments::default());

    let saved = Payments {
        provider: "adyen".to_owned(),
        retries: 5,
        api_key: Secret::new(KEY),
        webhook: Webhook {
            url: "https://example.com/hook".to_owned(),
            signing_secret: Secret::new(SIGNING_SECRET),
            timeout: 30,
        },
    };
    saved.save().await?;
    assert_eq!(Payments::load().await?, saved);

    let stored = payload("").await?;
    assert!(stored.contains("adyen"), "{stored}");
    assert!(!stored.contains(KEY) && !stored.contains(SIGNING_SECRET), "{stored}");
    let cached: Value = cache::get(CACHED).await?.expect("the cached group");
    assert!(
        !cached.to_string().contains(KEY) && !cached.to_string().contains(SIGNING_SECRET),
        "{cached}"
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn a_secret_at_any_depth_of_the_group_is_encrypted_too(_app: Application) -> laravel::Result<()> {
    let vault = Vault {
        fallback_key: Some(Secret::new("sk_live_fallback")),
        endpoints: vec![Endpoint {
            url: "https://example.com/hook".to_owned(),
            secret: Secret::new("whsec_endpoint"),
        }],
        signing: BTreeMap::from([("stripe".to_owned(), Secret::new("whsec_signing"))]),
        provider: Provider {
            name: "adyen".to_owned(),
            token: Secret::new("sk_live_provider"),
        },
    };
    vault.save().await?;
    assert_eq!(Vault::load().await?, vault);

    let row = stored(Vault::NAME, "").await?;
    assert!(
        row.contains("https://example.com/hook") && row.contains("adyen"),
        "{row}"
    );
    for secret in [
        "sk_live_fallback",
        "whsec_endpoint",
        "whsec_signing",
        "sk_live_provider",
    ] {
        assert!(!row.contains(secret), "{secret} in the clear: {row}");
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn a_secret_in_an_enum_a_tuple_a_numbered_map_or_a_recursive_type_is_encrypted_too(
    _app: Application,
) -> laravel::Result<()> {
    gateways().save().await?;
    assert_eq!(Gateways::load().await?, gateways());
    let row = stored(Gateways::NAME, "").await?;
    let cached: Value = cache::get("halogen-settings:gateways:")
        .await?
        .expect("the cached group");
    for secret in GATEWAY_SECRETS {
        assert!(!row.contains(secret), "{secret} in the clear: {row}");
        assert!(!cached.to_string().contains(secret), "{secret} in the clear: {cached}");
    }

    let manual = Gateways {
        primary: Gateway::Token(Secret::new("sk_live_token")),
        fallback: Some(Alternative::Manual {
            key: "by invoice".to_owned(),
        }),
        ..Gateways::default()
    };
    manual.save().await?;
    assert_eq!(Gateways::load().await?, manual);
    let row = stored(Gateways::NAME, "").await?;
    assert!(row.contains("by invoice") && !row.contains("sk_live_token"), "{row}");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_secret_stored_as_plain_text_reads_and_the_next_save_encrypts_it(_app: Application) -> laravel::Result<()> {
    // Only the first token of the type that holds itself is encrypted.
    let mut row = serde_json::to_value(gateways())?;
    let first = &mut row["chain"]["token"];
    *first = laravel::crypt::encrypt_string(first.as_str().unwrap_or_default())?.into();
    insert(Gateways::NAME, &row.to_string()).await?;

    let loaded = Gateways::load().await?;
    assert_eq!(loaded, gateways());
    loaded.save().await?;
    let row = stored(Gateways::NAME, "").await?;
    for secret in GATEWAY_SECRETS {
        assert!(!row.contains(secret), "{secret} in the clear: {row}");
    }
    assert_eq!(Gateways::load().await?, gateways());
    Ok(())
}

#[laravel::test(app = create)]
async fn a_secret_that_another_key_encrypted_fails_the_read(_app: Application) -> laravel::Result<()> {
    let foreign = Encrypter::new([7; 32], Cipher::Aes256Cbc)?.encrypt_string("sk_live_foreign")?;
    insert(Gateways::NAME, &json!({ "primary": { "Token": foreign } }).to_string()).await?;
    assert!(Gateways::load().await.is_err());

    // A group's own field is always stored encrypted, so plain text there isn't a save's.
    insert(Payments::NAME, &json!({ "api_key": KEY }).to_string()).await?;
    assert!(Payments::load().await.is_err());
    Ok(())
}

async fn insert(name: &str, payload: &str) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    db::table("halogen_settings")
        .insert(values! {
            name: name.to_owned(),
            tenant: "",
            payload: payload.to_owned(),
            revision: 1,
            created_at: now,
            updated_at: now,
        })
        .await?;
    Ok(())
}

#[laravel::test(app = create)]
async fn a_field_that_the_row_lacks_takes_its_default_at_any_depth_and_an_undeclared_value_stays(
    _app: Application,
) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    db::table("halogen_settings")
        .insert(values! {
            name: "payments",
            tenant: "",
            payload: r#"{"provider":"adyen","webhook":{"url":"https://example.com/hook"},"region":"eu"}"#,
            revision: 1,
            created_at: now,
            updated_at: now,
        })
        .await?;

    let loaded = Payments::load().await?;
    assert_eq!(
        loaded,
        Payments {
            provider: "adyen".to_owned(),
            webhook: Webhook {
                url: "https://example.com/hook".to_owned(),
                ..Webhook::default()
            },
            ..Payments::default()
        }
    );
    loaded.save().await?;
    assert!(payload("").await?.contains(r#""region":"eu""#));
    Ok(())
}

#[laravel::test(app = create)]
async fn each_tenant_has_a_group_of_its_own(_app: Application) -> laravel::Result<()> {
    let forge = Payments {
        provider: "adyen".to_owned(),
        ..Payments::default()
    };
    forge.save_tenant(1).await?;
    assert_eq!(Payments::load_tenant(1).await?, forge);
    assert_eq!(Payments::load_tenant(2).await?, Payments::default());
    assert_eq!(Payments::load().await?, Payments::default());
    Ok(())
}

#[laravel::test(app = create)]
async fn a_save_that_rolls_back_leaves_the_row_and_the_cache_alone(_app: Application) -> laravel::Result<()> {
    let kept = Payments {
        provider: "adyen".to_owned(),
        ..Payments::default()
    };
    kept.save().await?;
    let rolled_back = db::transaction(async |_| {
        Payments {
            provider: "braintree".to_owned(),
            ..Payments::default()
        }
        .save()
        .await?;
        Err::<(), _>(laravel::Error::msg("the request failed after the save"))
    })
    .await;

    assert!(rolled_back.is_err());
    assert_eq!(Payments::load().await?, kept, "the cache");
    cache::forget(CACHED).await?;
    assert_eq!(Payments::load().await?, kept, "the row");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_page_keeps_the_secret_out_and_merges_a_save_that_another_overtook(
    app: Application,
) -> laravel::Result<()> {
    Payments {
        api_key: Secret::new(KEY),
        ..Payments::default()
    }
    .save()
    .await?;
    let url = app.halogen().page_url::<PaymentsPage>();
    let opened = app.halogen().page::<PaymentsPage>().acting_as(&ada()).await;
    opened.assert_ok().assert_dont_see(KEY);
    let version = opened
        .assert_halogen()
        .prop("record.$version")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .expect("the page's record has a version");

    // A blank key keeps the stored one.
    app.halogen()
        .submit::<PaymentsPage>(payments("adyen", "").version(version.clone()))
        .acting_as(&ada())
        .from(&url)
        .await
        .assert_redirect_to(&url);
    let saved = Payments::load().await?;
    assert_eq!((saved.provider.as_str(), saved.api_key.expose()), ("adyen", KEY));

    let late = app
        .halogen()
        .submit::<PaymentsPage>(payments("braintree", "").version(version))
        .acting_as(&ada())
        .from(&url)
        .follow_redirects()
        .await
        .assert_halogen();
    late.flash("conflict.theirs.provider", "adyen");
    assert_eq!(Payments::load().await?.provider, "adyen");
    assert_eq!(
        json!(late.page().flash["conflict"]["theirs"].get("api_key")),
        json!(null)
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn the_page_reads_the_row_whatever_the_cache_keeps(app: Application) -> laravel::Result<()> {
    let old = Payments {
        api_key: Secret::new("sk_live_old"),
        ..Payments::default()
    };
    old.save().await?;
    Payments::load().await?;
    // A write that the cache missed, as a failed put after the commit, or two saves' puts out of order, leave
    // the cache behind the row.
    let rotated = json!({
        "provider": "adyen",
        "retries": 3,
        "api_key": laravel::crypt::encrypt_string(KEY)?,
        "webhook": { "url": "https://example.com/hook" },
    });
    db::table("halogen_settings")
        .filter(col("name").eq("payments"))
        .update(values! { payload: rotated.to_string(), revision: 2 })
        .await?;
    assert_eq!(Payments::load().await?, old);

    let url = app.halogen().page_url::<PaymentsPage>();
    let opened = app.halogen().page::<PaymentsPage>().acting_as(&ada()).await;
    opened.assert_ok();
    let page = opened.assert_halogen();
    page.equals("record.provider", "adyen");
    let version = page
        .prop("record.$version")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .expect("the page's record has a version");
    app.halogen()
        .submit::<PaymentsPage>(payments("adyen", "").version(version))
        .acting_as(&ada())
        .from(&url)
        .await
        .assert_redirect_to(&url);

    cache::forget(CACHED).await?;
    assert_eq!(
        Payments::load().await?,
        Payments {
            provider: "adyen".to_owned(),
            api_key: Secret::new(KEY),
            webhook: Webhook {
                url: "https://example.com/hook".to_owned(),
                ..Webhook::default()
            },
            ..Payments::default()
        }
    );
    Ok(())
}

#[laravel::test(app = create_with_teams)]
async fn the_tenants_page_edits_the_group_of_its_tenant_alone(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = teams().await?;
    let url = app.halogen().tenant(&forge).page_url::<TeamPaymentsPage>();
    let opened = app
        .halogen()
        .tenant(&forge)
        .page::<TeamPaymentsPage>()
        .acting_as(&ada())
        .await;
    opened.assert_ok();
    let page = opened.assert_halogen();
    page.equals("record.provider", "stripe");
    let version = page
        .prop("record.$version")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .expect("the page's record has a version");
    app.halogen()
        .tenant(&forge)
        .submit::<TeamPaymentsPage>(payments("adyen", KEY).version(version))
        .acting_as(&ada())
        .from(&url)
        .await
        .assert_redirect_to(&url);

    let saved = Payments::load_tenant(forge.id).await?;
    assert_eq!((saved.provider.as_str(), saved.api_key.expose()), ("adyen", KEY));
    let other = app
        .halogen()
        .tenant(&anvil)
        .page::<TeamPaymentsPage>()
        .acting_as(&ada())
        .await;
    other.assert_ok();
    other.assert_halogen().equals("record.provider", "stripe");
    assert_eq!(Payments::load_tenant(anvil.id).await?, Payments::default());
    assert_eq!(Payments::load().await?, Payments::default());
    Ok(())
}

#[laravel::test(app = create)]
async fn the_tenants_page_without_a_tenant_reads_and_writes_no_group(app: Application) -> laravel::Result<()> {
    let url = app.halogen().page_url::<TeamPaymentsPage>();
    app.halogen()
        .page::<TeamPaymentsPage>()
        .acting_as(&ada())
        .await
        .assert_internal_server_error();
    app.halogen()
        .submit::<TeamPaymentsPage>(payments("adyen", KEY))
        .acting_as(&ada())
        .from(&url)
        .await
        .assert_redirect_to(&url);
    assert_eq!(db::table("halogen_settings").count().await?, 0);
    Ok(())
}
