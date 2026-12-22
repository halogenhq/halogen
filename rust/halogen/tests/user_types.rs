//! Two panels of two user types behind one session, as a browser that stays logged in to both holds it: a staff member
//! and a customer who have one key pass their second factor and confirm their password each for themselves.

use halogen::action::PanelAction;
use halogen::auth::MultiFactorAuthentication;
use halogen::form::Form;
use halogen::testing::{ConfirmsPasswords, FakeMultiFactorAuthenticationProvider, PassesMultiFactorChallenges};
use halogen::{Action, ActionDefinition, ActionResult, MenuItem, Page, Panel, PanelId, PanelPage, any_user};
use laravel::auth::{Access, Authenticatable};
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::json;

pub mod support;

use support::User;
use support::renderer::Fixture;

const STAFF: User = User::new(7, "Ann");
const CUSTOMER: Customer = Customer { id: 7 };

#[derive(Clone, Debug, Serialize)]
struct Customer {
    id: i64,
}

impl Authenticatable for Customer {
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

struct Portal;

impl PanelId for Portal {
    const ID: &'static str = "portal";
}

struct Profile<U>(std::marker::PhantomData<U>);

impl<U: halogen::PanelUser> PanelPage for Profile<U> {
    type User = U;
    const SLUG: &'static str = "profile";

    fn title() -> halogen::i18n::Label {
        "Profile".into()
    }
}

impl<U: halogen::PanelUser> Page for Profile<U> {
    type Data = ();

    async fn authorize(_user: &U) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

#[derive(Action)]
struct CloseAccount;

impl PanelAction<Customer> for CloseAccount {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.requires_password_confirmation()
    }

    async fn authorize(_user: &Customer) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &Customer, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Closed."))
    }
}

fn factor<U: halogen::PanelUser>(user: &U) -> MultiFactorAuthentication<U> {
    let sms = FakeMultiFactorAuthenticationProvider::new("sms");
    sms.enable(user);
    MultiFactorAuthentication::new().provider(sms)
}

fn create() -> Application {
    support::configure(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .profile::<Profile<User>>()
            .multi_factor_authentication(factor(&STAFF)),
    )
    .with_providers(|providers| {
        providers.add(
            Panel::new(any_user::<Customer>)
                .id::<Portal>()
                .path("/portal")
                .renderer::<Fixture>()
                .profile::<Profile<Customer>>()
                .multi_factor_authentication(factor(&CUSTOMER))
                .user_menu_items([MenuItem::action::<CloseAccount>()]),
        );
    })
    .create()
}

const CHALLENGE: &str = "/multi-factor-authentication/challenge";

#[laravel::test(app = create)]
async fn a_second_factor_passed_by_one_user_type_counts_for_no_other(app: Application) {
    let passed = app
        .post(format!("/admin{CHALLENGE}"))
        .json(json!({ "provider": "sms", "code": "123456" }))
        .acting_as(&STAFF)
        .await;
    passed.assert_redirect();
    app.get("/admin/profile")
        .with_cookies_from(&passed)
        .acting_as(&STAFF)
        .await
        .assert_ok();
    app.get("/portal/profile")
        .with_cookies_from(&passed)
        .acting_as(&CUSTOMER)
        .await
        .assert_redirect_to(format!("/portal{CHALLENGE}"));

    // The test kit's own mark names the type too.
    app.get("/portal/profile")
        .acting_as_past_challenge(&CUSTOMER)
        .await
        .assert_ok();
}

#[laravel::test(app = create)]
async fn a_confirmation_by_one_user_type_counts_for_no_other(app: Application) {
    let confirmed = app
        .post("/admin/confirm-password")
        .json(json!({ "provider": "sms", "code": "123456" }))
        .acting_as_past_challenge(&STAFF)
        .await;
    confirmed.assert_redirect();
    let close = || {
        app.post("/portal/user-menu/actions/close-account")
            .header("accept", "application/json")
            .json(json!({}))
    };
    close()
        .acting_as_past_challenge(&CUSTOMER)
        .with_password_confirmed(&STAFF)
        .await
        .assert_status(423);
    // The staff member's whole session, whose challenge stops the customer first.
    close()
        .with_cookies_from(&confirmed)
        .acting_as(&CUSTOMER)
        .await
        .assert_forbidden();
    let closed = close()
        .acting_as_past_challenge(&CUSTOMER)
        .with_password_confirmed(&CUSTOMER)
        .await;
    assert_ne!(closed.status(), 423, "{}", closed.text());
}
