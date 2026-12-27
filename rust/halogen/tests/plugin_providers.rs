//! The provider contracts that a host or a plugin fills, which the reference app places when its
//! plugins land (P66): a second factor of its own, set up and turned off from the profile through the
//! actions that its provider adds, which the panel lists among its abilities, and a global search provider, whose results the palette shows as a
//! group of their own. A plugin's export format, which needs a resource over a database, is tested
//! where the export is written (`halogen::export`).

use std::sync::{LazyLock, Mutex};

use halogen::accounts::{
    Challenge, ChallengeInput, MultiFactorAuthentication, MultiFactorAuthenticationProvider,
    MultiFactorAuthenticationProviderActions, Prepared,
};
use halogen::action::PanelAction;
use halogen::custom::BoxFuture;
use halogen::form::{Form, OneTimeCodeInput};
use halogen::testing::prelude::*;
use halogen::testing::{FakeGlobalSearchProvider, PassesMultiFactorChallenges};
use halogen::{
    AbilitySubject, Action, ActionDefinition, ActionResult, Input, Page, Panel, PanelPage, any_user, schema,
};
use laravel::auth::Access;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

pub mod support;

use support::User;
use support::renderer::Fixture;

/// The users who turned codes by text message on, as a plugin keeps them in its own table.
static ENROLLED: Mutex<Vec<i64>> = Mutex::new(Vec::new());

/// The code that the plugin's text message sends.
const CODE: &str = "246810";

fn is_enrolled(user: &User) -> bool {
    ENROLLED.lock().unwrap().contains(&user.id)
}

/// Codes by text message, a plugin's second factor.
struct SmsAuthentication;

impl MultiFactorAuthenticationProvider<User> for SmsAuthentication {
    fn id(&self) -> &'static str {
        "sms"
    }

    fn label(&self) -> Option<halogen::i18n::Label> {
        Some("Text message".into())
    }

    fn is_enabled(&self, user: &User) -> bool {
        is_enrolled(user)
    }

    fn input(&self) -> ChallengeInput {
        ChallengeInput::Code { length: 6 }
    }

    fn find_user<'a>(&'a self, id: i64) -> BoxFuture<'a, Option<User>> {
        Box::pin(async move { Ok(Some(User::new(id, "Ada"))) })
    }

    fn prepare<'a>(&'a self, _challenge: Challenge<'a, User>) -> BoxFuture<'a, Prepared> {
        Box::pin(async { Ok(Prepared::CodeSent) })
    }

    fn verify<'a>(&'a self, _challenge: Challenge<'a, User>, answer: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(async move { Ok(answer == CODE) })
    }

    fn disable<'a>(&'a self, user: &'a mut User) -> BoxFuture<'a, ()> {
        ENROLLED.lock().unwrap().retain(|id| *id != user.id);
        Box::pin(async { Ok(()) })
    }

    fn actions(
        &self,
        actions: MultiFactorAuthenticationProviderActions<User>,
    ) -> MultiFactorAuthenticationProviderActions<User> {
        actions.add::<SetUpSms>().add::<DisableSms>()
    }
}

#[derive(Input, Serialize, Deserialize)]
struct SmsCode {
    code: String,
}

/// Turns codes by text message on, once the code that the plugin sent is right.
#[derive(Action)]
struct SetUpSms;

impl PanelAction<User> for SetUpSms {
    type Input = SmsCode;

    fn definition(definition: ActionDefinition<(), SmsCode>) -> ActionDefinition<(), SmsCode> {
        definition
            .label("Set up")
            .schema((OneTimeCodeInput::new(SmsCode::code).length(6),))
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(if is_enrolled(user) {
            Access::deny("Codes by text message are on.")
        } else {
            Access::allow()
        })
    }

    async fn handle(user: &User, input: SmsCode) -> laravel::Result<ActionResult> {
        if input.code != CODE {
            return Err(laravel::validation::InvalidInput::new()
                .with("code", "The code is wrong.")
                .into());
        }
        ENROLLED.lock().unwrap().push(user.id);
        Ok(ActionResult::success("Codes by text message are on."))
    }
}

/// Turns codes by text message off.
#[derive(Action)]
struct DisableSms;

impl PanelAction<User> for DisableSms {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Turn off").requires_confirmation()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(if is_enrolled(user) {
            Access::allow()
        } else {
            Access::deny("Codes by text message are off.")
        })
    }

    async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
        SmsAuthentication.disable(&mut user.clone()).await?;
        Ok(ActionResult::success("Codes by text message are off."))
    }
}

/// The user's profile, where the second factors are managed.
struct Profile;

impl PanelPage for Profile {
    type User = User;
    const SLUG: &'static str = "profile";

    fn title() -> halogen::i18n::Label {
        "Profile".into()
    }
}

impl Page for Profile {
    type Data = ();

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

/// A plugin's help center, which the palette searches beside the panel's resources.
static HELP_CENTER: LazyLock<FakeGlobalSearchProvider> = LazyLock::new(|| {
    FakeGlobalSearchProvider::new("help-center", "Help center")
        .result("Writing a post", "/help/writing-a-post")
        .result("Inviting a writer", "/help/inviting-a-writer")
});

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .profile::<Profile>()
        .multi_factor_authentication(MultiFactorAuthentication::new().provider(SmsAuthentication))
        .global_search_provider(HELP_CENTER.clone())
}

fn create() -> Application {
    support::create(panel())
}

#[laravel::test(app = create)]
async fn a_hosts_second_factor_is_set_up_and_turned_off_from_the_profile(app: Application) {
    let user = User::new(7, "Ada");
    let profile = app
        .halogen()
        .page::<Profile>()
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_halogen();
    profile
        .component("Halogen/Pages/Show")
        .equals("multiFactorAuthentication.providers.0.id", "sms")
        .equals("multiFactorAuthentication.providers.0.label", "Text message")
        .equals("multiFactorAuthentication.providers.0.isEnabled", false)
        .equals("multiFactorAuthentication.providers.0.actions.0.name", "set-up-sms")
        .missing("multiFactorAuthentication.providers.0.actions.1");

    // As every change of a factor, it waits for the user to confirm it's them.
    let set_up = "/admin/multi-factor-authentication/sms/actions/set-up-sms";
    app.post(set_up)
        .json(json!({ "code": CODE }))
        .acting_as(&user)
        .await
        .assert_status(423);
    app.post(set_up)
        .json(json!({ "code": "000000" }))
        .acting_as(&user)
        .with_password_confirmed(&user)
        .await
        .assert_unprocessable();
    assert!(!is_enrolled(&user), "a wrong code sets nothing up");
    app.post(set_up)
        .json(json!({ "code": CODE }))
        .acting_as(&user)
        .with_password_confirmed(&user)
        .await
        .assert_redirect();
    assert!(is_enrolled(&user));

    let profile = app
        .halogen()
        .page::<Profile>()
        .acting_as_past_challenge(&user)
        .await
        .assert_ok()
        .assert_halogen();
    profile
        .equals("multiFactorAuthentication.providers.0.isEnabled", true)
        .equals("multiFactorAuthentication.providers.0.actions.0.name", "disable-sms");

    app.post(set_up)
        .json(json!({ "code": CODE }))
        .acting_as_past_challenge(&user)
        .await
        .assert_forbidden();
    let disable = "/admin/multi-factor-authentication/sms/actions/disable-sms";
    app.post(disable)
        .json(json!({}))
        .acting_as_past_challenge(&user)
        .await
        .assert_status(423);
    app.post(disable)
        .json(json!({}))
        .acting_as_past_challenge(&user)
        .with_password_confirmed(&user)
        .await
        .assert_redirect();
    assert!(!is_enrolled(&user));
    app.post("/admin/multi-factor-authentication/email/actions/set-up-sms")
        .json(json!({ "code": CODE }))
        .acting_as(&user)
        .await
        .assert_not_found();
}

#[laravel::test(app = create)]
async fn the_panel_lists_its_second_factors_actions(_app: Application) {
    let panel = laravel::resolve::<Panel<User>>().await.unwrap();
    let names: Vec<String> = panel
        .abilities()
        .iter()
        .filter(|listed| listed.subject() == &AbilitySubject::Panel)
        .map(|listed| listed.ability().name())
        .collect();
    assert_eq!(names, ["SetUpSms::authorize", "DisableSms::authorize"]);
}

#[laravel::test(app = create)]
async fn a_global_search_providers_results_show_as_a_group_of_their_own(app: Application) {
    let user = User::new(8, "Bob");
    let search = app
        .get("/admin/global-search?search=%20writ%20")
        .acting_as(&user)
        .await
        .assert_global_search();
    assert_eq!(search.providers(), ["help-center"]);
    assert!(search.resources().is_empty(), "the panel has no searchable resource");
    search.assert_global_search_provider_results("help-center", &["Writing a post", "Inviting a writer"]);
    HELP_CENTER.assert_searched("writ");
    assert_eq!(
        search.groups()[0],
        schema::GlobalSearchResultGroup {
            resource: None,
            provider: Some("help-center".to_owned()),
            label: "Help center".to_owned(),
            all_results_url: None,
            results: search.groups()[0].results.clone(),
        }
    );

    app.halogen()
        .page::<Profile>()
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_halogen()
        .has("panel.globalSearch");
}
