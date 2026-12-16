//! How often the posts' list asks the post's policy: what a user may do to a post, its actions' states and the
//! bulk actions that take it all read one answer about each ability. The panel's `authorize_with` runs before
//! each of its policy checks, so it counts them.

use std::collections::BTreeMap;
use std::sync::Mutex;

use app::admin::resources::PostResource;
use app::models::{Post, Role, User};
use halogen::PolicyAbility;
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

static ASKED: Mutex<BTreeMap<&str, usize>> = Mutex::new(BTreeMap::new());

async fn count(_user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    if ability.policy() == "PostPolicy" && ability.takes_record() {
        *ASKED.lock().unwrap().entry(ability.name()).or_default() += 1;
    }
    Ok(None)
}

fn counting() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().authorize_with(count));
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = counting)]
async fn the_list_asks_the_policy_once_about_each_post_and_ability(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    Post::factory()
        .published()
        .for_(Post::user, &editor)
        .count(3)
        .recycle(&forge)
        .create()
        .await?;

    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .has_count("records.data", 3);
    let asked = std::mem::take(&mut *ASKED.lock().unwrap());
    assert_eq!(asked, BTreeMap::from([("delete", 3), ("update", 3), ("view", 3)]));
    Ok(())
}
