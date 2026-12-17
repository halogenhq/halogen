//! The Settings plugin conforms to the panel's plugin contract, and in an application of its own it keeps
//! a group's values typed, its secrets encrypted and out of every read, and each tenant's apart. A page
//! over its store merges a save that another overtook. The tests run on SQLite, or on the database that
//! `DATABASE_URL` names.

use halogen::form::{Form, Secret, TextInput};
use halogen::testing::prelude::*;
use halogen::testing::{FixtureUser, assert_plugin_conforms, plugin_app};
use halogen::{Input, Panel, any_user};
use halogen_react::React;
use halogen_settings::{Settings, SettingsPlugin, Store};
use laravel::Application;
use laravel::auth::policy;
use laravel::cache;
use laravel::db::{self, col, values};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const KEY: &str = "sk_live_stored";

#[derive(Debug, Clone, PartialEq, Input, Serialize, Deserialize)]
pub struct Payments {
    provider: String,
    retries: i64,
    api_key: Secret,
}

impl Default for Payments {
    fn default() -> Self {
        Self {
            provider: "stripe".to_owned(),
            retries: 3,
            api_key: Secret::default(),
        }
    }
}

impl Settings for Payments {
    const GROUP: &'static str = "payments";
}

pub struct PaymentsPolicy;

#[policy]
impl PaymentsPolicy {
    pub fn view(_user: &FixtureUser) -> bool {
        true
    }
}

#[halogen::page(policy = PaymentsPolicy::view, user = FixtureUser, store = Store<Payments>)]
impl halogen::Page for PaymentsPage {
    fn components(form: Form<Payments>) -> Form<Payments> {
        form.components((
            TextInput::new(Payments::provider).required(),
            TextInput::new(Payments::retries),
            TextInput::new(Payments::api_key),
        ))
    }
}

fn create() -> Application {
    let panel = Panel::new(any_user::<FixtureUser>)
        .renderer::<React>()
        .plugin::<SettingsPlugin>()
        .page::<PaymentsPage>();
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel);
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
    let payload: Option<String> = db::table("halogen_settings")
        .filter(col("name").eq("payments"))
        .filter(col("tenant").eq(tenant))
        .value("payload")
        .await?;
    Ok(payload.unwrap_or_default())
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<FixtureUser, React>(SettingsPlugin);
}

#[laravel::test(app = create)]
async fn a_group_is_typed_and_its_secret_is_encrypted_in_the_table_and_the_cache(
    _app: Application,
) -> laravel::Result<()> {
    assert_eq!(Payments::load().await?, Payments::default());

    let saved = Payments {
        provider: "adyen".to_owned(),
        retries: 5,
        api_key: Secret::new(KEY),
    };
    saved.save().await?;
    assert_eq!(Payments::load().await?, saved);

    let stored = payload("").await?;
    assert!(stored.contains("adyen") && !stored.contains(KEY), "{stored}");
    let cached: Value = cache::get("halogen-settings:payments:")
        .await?
        .expect("the cached group");
    assert!(!cached.to_string().contains(KEY), "{cached}");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_field_that_the_row_lacks_takes_its_default_and_an_undeclared_value_stays(
    _app: Application,
) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    db::table("halogen_settings")
        .insert(values! {
            name: "payments",
            tenant: "",
            payload: r#"{"provider":"adyen","webhook":"https://example.com/hook"}"#,
            revision: 1,
            created_at: now,
            updated_at: now,
        })
        .await?;

    let loaded = Payments::load().await?;
    assert_eq!((loaded.provider.as_str(), loaded.retries), ("adyen", 3));
    loaded.save().await?;
    assert!(payload("").await?.contains("https://example.com/hook"));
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
        .prop("record.version")
        .cloned()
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
