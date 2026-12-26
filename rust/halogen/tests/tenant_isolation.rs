//! The tenant isolation kit, over a record store that keeps each publication's pitches to the
//! request's tenant: `assert_tenant_isolation` passes for a pitch of The Anvil under The Forge, and
//! fails, naming the request, once the store forgets the tenant, a hostile configuration that the
//! reference app has no place for. The store reads the tenant's key as a plugin does, without its model.

use std::sync::atomic::Ordering;

use halogen::testing::assert_tenant_isolation;
use halogen::testing::prelude::*;
use halogen::{Panel, any_user};
use laravel::testing::prelude::*;
use serde_json::Value;

#[path = "support/pitches.rs"]
mod pitches;
pub mod support;
use pitches::{PitchResource, Pitches, anvil_pitch};
use support::renderer::Fixture;
use support::tenants::{ANVIL, FORGE, Publication};
use support::{EDITOR, User};

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .tenant::<Publication>()
        .resource::<PitchResource>()
}

fn create() -> Application {
    support::configure(panel())
        .with_services(|app| {
            app.instance(Pitches::default());
        })
        .create()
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

#[laravel::test(app = create)]
async fn code_that_names_no_tenant_model_reads_the_tenants_key(app: Application) -> laravel::Result<()> {
    assert_eq!(
        halogen::tenancy::key_as::<i64>(),
        None,
        "no tenant outside a request of one"
    );
    app.halogen::<User>()
        .tenant(&FORGE)
        .scope(async || {
            assert_eq!(halogen::tenancy::key_as::<i64>(), Some(FORGE.id));
            assert_eq!(halogen::tenancy::key_as::<Value>(), Some(Value::from(FORGE.id)));
            assert_eq!(halogen::tenancy::key_as::<String>(), None, "a key that isn't a `K`");
            Ok(())
        })
        .await
}

#[laravel::test(app = create)]
async fn a_command_enters_one_tenant_after_the_other(_app: Application) -> laravel::Result<()> {
    let panel = halogen::panel::<User>().await?;
    let key = halogen::tenancy::key_as::<i64>;
    for tenant in [FORGE, ANVIL] {
        let (entered, url) = panel
            .in_tenant(&tenant, async || Ok((key(), halogen::tenancy::url(&tenant)?)))
            .await?;
        assert_eq!(entered, Some(tenant.id));
        assert!(url.ends_with(&format!("/admin/{}", tenant.slug)), "{url}");
        assert_eq!(key(), None);
    }

    let nested = panel
        .in_tenant(&FORGE, async || {
            let inner = panel.in_tenant(&ANVIL, async || Ok(key())).await?;
            Ok((inner, key()))
        })
        .await?;
    assert_eq!(nested, (Some(ANVIL.id), Some(FORGE.id)));

    let failed = panel
        .in_tenant(&FORGE, async || Err::<(), _>(laravel::Error::msg("no paper")))
        .await;
    assert_eq!(failed.unwrap_err().to_string(), "no paper");
    assert_eq!(key(), None);
    Ok(())
}

#[laravel::test(app = create)]
async fn tenants_entered_at_once_fail(_app: Application) -> laravel::Result<()> {
    let panel = halogen::panel::<User>().await?;
    let work = async |tenant: Publication| {
        panel
            .in_tenant(&tenant, async || {
                tokio::task::yield_now().await;
                Ok(())
            })
            .await
    };
    let (forge, anvil) = tokio::join!(work(FORGE), work(ANVIL));
    assert!(forge.is_err() || anvil.is_err());
    Ok(())
}

fn without_tenants() -> Application {
    support::configure(Panel::new(any_user::<User>).renderer::<Fixture>()).create()
}

#[laravel::test(app = without_tenants)]
async fn a_panel_without_tenants_enters_none(_app: Application) -> laravel::Result<()> {
    let panel = halogen::panel::<User>().await?;
    let error = panel.in_tenant(&FORGE, async || Ok(())).await.unwrap_err();
    assert!(
        error.to_string().contains("the panel `admin` has no tenants"),
        "{error}"
    );
    Ok(())
}
