//! A panel's accounts, on users in memory who log in with a username and get their email elsewhere,
//! which The Forge's staff don't: the limits that a login's other spellings and answers sent at once
//! can't outrun, the password reset by email, Laravel's own events beside the panel's, the logins of
//! a remember cookie, the end of an idle login, the login that confirms it's a member without a
//! password, the callback that each panel names for a social login, and the code that Laravel's own
//! second factor asks for.

use std::borrow::Cow;
use std::sync::{LazyLock, Mutex, PoisonError};

use halogen::accounts::social::Provider;
use halogen::accounts::{HasSocialLogin, NewAccount, Registration};
use halogen::action::{PageAction, PageActions, PanelAction};
use halogen::events::{
    AuthorizationDenied, Lockout, LoggedIn, LoggedOutForInactivity, LoginExpired, LoginFailed, LoginFailure,
    PasswordConfirmationFailed, PasswordConfirmed, PasswordResetRequested,
};
use halogen::form::{Form, TextInput, field};
use halogen::i18n::Label;
use halogen::testing::prelude::*;
use halogen::testing::{assert_panel_boots, assert_security_event};
use halogen::{Action, ActionDefinition, ActionResult, Input, MenuItem, Page, Panel, PanelId, PanelPage};
use laravel::auth::{
    Access, Auth, Authenticatable, ResetPasswordEmail, TwoFactor, TwoFactorAuthenticatable, TwoFactorCredentials,
    TwoFactorUpdate, UserProvider, events as laravel_events, social,
};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::{Password, PasswordHash};
use laravel::http::{Download, Request};
use laravel::mail::Address;
use laravel::prelude::{Json, Redirect, Router};
use laravel::rate_limit::Limit;
use laravel::session::Session;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::{cache, event, mail, stream, task};
use serde::{Deserialize, Serialize};

pub mod support;

use support::renderer::Fixture;

/// "password", with the fewest rounds.
const PASSWORD: &str = "$2y$04$/rGE.HeQ77SzipRofmaSX.SlJfeUVEcgQZUQwsXq2Ocp0PsNHQ.Gm";

#[derive(Clone, Debug, Serialize)]
pub struct Member {
    id: i64,
    username: Cow<'static, str>,
    email: String,
    is_staff: bool,
    #[serde(skip)]
    password: Option<PasswordHash>,
    #[serde(skip)]
    remember_token: Option<String>,
    #[serde(skip)]
    two_factor: Option<TwoFactorCredentials>,
}

impl Member {
    fn new(id: i64, username: &'static str) -> Self {
        Self {
            id,
            username: Cow::Borrowed(username),
            email: format!("{username}@example.com"),
            is_staff: true,
            password: Some(PasswordHash::from(PASSWORD)),
            remember_token: None,
            two_factor: None,
        }
    }

    pub fn is_staff(&self) -> bool {
        self.is_staff
    }

    pub fn anyone(&self) -> bool {
        true
    }
}

/// A member whom the admin panel keeps out, and the website's lets in.
fn eve() -> Member {
    Member {
        is_staff: false,
        ..Member::new(2, "eve")
    }
}

/// A member who only logs in with a social provider or the application's single sign-on.
fn sam() -> Member {
    Member {
        password: None,
        ..Member::new(3, "sam")
    }
}

/// A member who turned on Laravel's own second factor.
fn mia() -> Member {
    static CREDENTIALS: LazyLock<TwoFactorCredentials> =
        LazyLock::new(|| TwoFactorCredentials::generate().expect("random bytes"));
    Member {
        two_factor: Some(CREDENTIALS.clone()),
        ..Member::new(4, "mia")
    }
}

impl Authenticatable for Member {
    type Id = i64;

    const LOGIN_FIELD: &'static str = "username";
    const TWO_FACTOR_FIELD: Option<&'static str> = Some("two_factor");

    fn two_factor(&self) -> Option<&TwoFactorCredentials> {
        self.two_factor.as_ref()
    }

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        self.password.as_ref()
    }

    fn remember_token(&self) -> Option<&str> {
        self.remember_token.as_deref()
    }
}

impl TwoFactorAuthenticatable for Member {
    fn two_factor_account(&self) -> &str {
        &self.username
    }
}

impl From<&Member> for Address {
    fn from(member: &Member) -> Self {
        Self::from(member.email.as_str())
    }
}

impl HasSocialLogin for Member {
    async fn find_for_social_login(profile: &social::User) -> laravel::Result<Option<Self>> {
        Ok(match profile.id.as_str() {
            "1" => Some(Self::new(1, "ada")),
            "2" => Some(eve()),
            "3" => Some(sam()),
            "4" => Some(mia()),
            _ => None,
        })
    }
}

struct Members(Mutex<Vec<Member>>);

impl Members {
    fn find_where(&self, matches: impl Fn(&Member) -> bool) -> Option<Member> {
        let members = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        members.iter().find(|member| matches(member)).cloned()
    }

    fn change(&self, id: i64, change: impl FnOnce(&mut Member)) {
        let mut members = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(member) = members.iter_mut().find(|member| member.id == id) {
            change(member);
        }
    }
}

impl UserProvider for Members {
    type User = Member;

    async fn find(&self, id: &i64) -> laravel::Result<Option<Member>> {
        Ok(self.find_where(|member| member.id == *id))
    }

    async fn find_for_login(&self, login: &str) -> laravel::Result<Option<Member>> {
        Ok(self.find_where(|member| member.username == login))
    }

    async fn find_by_email(&self, email: &str) -> laravel::Result<Option<Member>> {
        Ok(self.find_where(|member| member.email == email))
    }

    async fn update_password(&self, user: &Member, password: &PasswordHash) -> laravel::Result<()> {
        self.change(user.id, |member| member.password = Some(password.clone()));
        Ok(())
    }

    async fn update_remember_token(&self, user: &Member, token: &str) -> laravel::Result<()> {
        self.change(user.id, |member| member.remember_token = Some(token.to_owned()));
        Ok(())
    }

    async fn update_two_factor(&self, user: &Member, update: TwoFactorUpdate<'_>) -> laravel::Result<Option<Member>> {
        self.change(user.id, |member| {
            member.two_factor = match update {
                TwoFactorUpdate::Store(credentials) => Some(credentials.clone()),
                TwoFactorUpdate::Disable(_) => None,
            }
        });
        self.find(&user.id).await
    }
}

/// The website's members' area, a second panel over the same users.
pub struct Site;

impl PanelId for Site {
    const ID: &'static str = "site";
}

pub struct Register;

impl Registration for Register {
    type User = Member;
    type Data = ();

    async fn register(account: NewAccount<()>, _request: &Request) -> laravel::Result<Member> {
        // As an application does that signs up a member it already knows.
        if account.login == "mia" {
            return Ok(mia());
        }
        Ok(Member {
            username: Cow::Owned(account.login),
            ..Member::new(9, "new")
        })
    }
}

/// Logs the member out of their other devices, once they confirmed it's them.
#[derive(Action)]
struct LogOutOtherDevices;

impl PanelAction<Member> for LogOutOtherDevices {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.requires_password_confirmation()
    }

    async fn authorize(_user: &Member) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &Member, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Logged out."))
    }
}

#[derive(Input, Serialize, Deserialize)]
struct Leaving {
    password: String,
}

/// Asks for the member's password in its modal.
#[derive(Action)]
struct LeaveTeam;

impl PanelAction<Member> for LeaveTeam {
    type Input = Leaving;

    fn definition(definition: ActionDefinition<(), Leaving>) -> ActionDefinition<(), Leaving> {
        definition.schema([TextInput::new(Leaving::password)
            .password()
            .current_password()
            .required()])
    }

    async fn authorize(_user: &Member) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &Member, _input: Leaving) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Left."))
    }
}

struct Payslips;

impl PanelPage for Payslips {
    type User = Member;
    const SLUG: &'static str = "payslips";

    fn title() -> Label {
        "Payslips".into()
    }
}

impl Page for Payslips {
    type Data = ();

    async fn authorize(_member: &Member) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<DownloadPayslip>()
    }
}

/// Asks for the member's password before it links to the file.
#[derive(Action)]
struct DownloadPayslip;

impl PageAction<Payslips> for DownloadPayslip {
    type Input = Leaving;

    fn definition(definition: ActionDefinition<(), Leaving>) -> ActionDefinition<(), Leaving> {
        definition.downloads().schema([TextInput::new(Leaving::password)
            .password()
            .current_password()
            .required()])
    }

    async fn authorize(_member: &Member) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_member: &Member, input: Leaving) -> laravel::Result<ActionResult> {
        Ok(ActionResult::download(Download::stream(
            "payslip.txt",
            stream::iter([format!("June, for [{}]", input.password)]),
        )))
    }
}

/// The application's single sign-on.
async fn single_sign_on(auth: Auth<Member>, session: Session) -> laravel::Result<Redirect> {
    auth.login(&sam()).await?;
    halogen::accounts::record_login(&session, &sam())?;
    Ok(Redirect::to("/admin"))
}

/// The application's page that asks for the code of Laravel's own second factor.
#[laravel::auth::page(two_factor_challenge)]
async fn show_two_factor_challenge(two_factor: TwoFactor<Member>) -> laravel::Result<Json<Option<i64>>> {
    Ok(Json(two_factor.challenged_user().await?.map(|member| member.id)))
}

#[laravel::input]
#[validate(anyone)]
struct Code {
    code: Password,
}

async fn two_factor_challenge(
    two_factor: TwoFactor<Member>,
    session: Session,
    Json(form): Json<Code>,
) -> laravel::Result<Redirect> {
    let member = two_factor.challenge(&form.code).await?;
    halogen::accounts::record_login(&session, &member)?;
    Ok(Redirect::intended(show_two_factor_challenge, ()))
}

/// The application's own login page.
#[laravel::input]
#[validate(anyone)]
struct Credentials {
    username: String,
    password: Password,
}

async fn application_login(auth: Auth<Member>, Json(form): Json<Credentials>) -> laravel::Result<Redirect> {
    auth.attempt(&form.username, &form.password).await?;
    Ok(Redirect::to("/"))
}

fn admin() -> Panel<Member> {
    Panel::new(Member::is_staff)
        .renderer::<Fixture>()
        .timebox(1.millisecond())
        .password_reset()
        .password_confirmation(15.minutes())
        .user_menu_items([
            MenuItem::action::<LogOutOtherDevices>(),
            MenuItem::action::<LeaveTeam>(),
        ])
        .page::<Payslips>()
        .registration::<Register>()
        .social_login([Provider::github()])
}

fn site() -> Panel<Member, Site> {
    Panel::new(Member::anyone)
        .id::<Site>()
        .path("/site")
        .renderer::<Fixture>()
        .timebox(1.millisecond())
        .password_reset()
        .social_login([Provider::github()])
}

fn configure(admin: Panel<Member>) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Members(Mutex::new(vec![Member::new(1, "ada"), eve(), sam(), mia()])));
        })
        .with_auth(|auth, _| {
            auth.discover(env!("CARGO_CRATE_NAME"));
            auth.session::<Members>();
            auth.remember_for(30.days());
        })
        .with_routing(|routing, _| {
            routing.web(|route: &mut Router| {
                route.get("/sso/callback", single_sign_on);
                route.post("/login", application_login);
                route.get("/two-factor-challenge", show_two_factor_challenge);
                route.post("/two-factor-challenge", two_factor_challenge);
            });
        })
        .with_providers(|providers| {
            providers.add(admin);
            providers.add(site());
        })
}

fn create() -> Application {
    configure(admin()).create()
}

/// The admin panel alone, without the website's, which lets every member in.
fn staff_only() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_URL", "https://ann:secret@example.com/shop?theme=dark")
        .with_services(|app| {
            app.instance(Members(Mutex::new(Vec::new())));
        })
        .with_auth(|auth, _| {
            auth.discover(env!("CARGO_CRATE_NAME"));
            auth.session::<Members>();
        })
        .with_routing(|routing, _| {
            routing.web(|route: &mut Router| {
                route.get("/two-factor-challenge", show_two_factor_challenge);
            });
        })
        .with_providers(|providers| {
            providers.add(admin());
        })
        .create()
}

#[laravel::test(app = staff_only)]
async fn a_new_user_can_open_a_panel_whose_access_rule_lets_them_in(_app: Application) -> laravel::Result<()> {
    assert!(halogen::can_open_a_panel(&Member::new(1, "ada")).await?);
    assert!(!halogen::can_open_a_panel(&eve()).await?);
    let url = halogen::panel_url_for(&Member::new(1, "ada")).await?;
    assert_eq!(url.as_deref(), Some("https://example.com/shop/admin"));
    assert_eq!(halogen::panel_url_for(&eve()).await?, None);
    Ok(())
}

/// The login's own limit and the user's, without the address's in the way.
fn with_a_generous_address() -> Application {
    configure(admin().login_rate_limit(Limit::per_minute(100))).create()
}

fn with_github() -> Application {
    configure(admin())
        .with_envs([
            ("GITHUB_CLIENT_ID", "the-client"),
            ("GITHUB_CLIENT_SECRET", "a-secret"),
            ("GITHUB_REDIRECT_URI", "/login/github/callback"),
        ])
        .create()
}

fn login(app: &Application, username: &str, password: &str) -> TestRequest {
    app.post("/admin/login")
        .json(json!({ "username": username, "password": password }))
}

fn is_throttled(response: &TestResponse, field: &str) -> bool {
    response.status() == 422
        && response.json()["errors"][field][0]
            .as_str()
            .is_some_and(|message| message.starts_with("Too many attempts."))
}

#[laravel::test(app = with_a_generous_address)]
async fn a_logins_other_spellings_share_its_limit(app: Application) {
    for spelling in ["ada", "ADA", " ada ", "áda", "adà"] {
        let failed = login(&app, spelling, "wrong").await;
        failed.assert_unprocessable();
        assert!(!is_throttled(&failed, "username"), "{spelling}");
    }
    let sixth = login(&app, "ada", "password").await;
    assert!(is_throttled(&sixth, "username"), "{}", sixth.text());
    login(&app, "eve", "wrong")
        .await
        .assert_invalid_messages(&[("username", "Your login details are wrong. Check them and try again.")]);
}

#[laravel::test(app = create)]
async fn a_resets_and_a_sign_ups_other_spellings_share_their_limit(app: Application) {
    let throttled = |path: &'static str, field: &'static str, spellings: [&'static str; 3]| {
        let app = &app;
        async move {
            let mut throttled = Vec::new();
            for (ip, spelling) in (1..).zip(spellings) {
                let response = app
                    .post(path)
                    .json(json!({ field: spelling }))
                    .with_ip([10, 0, 6, ip])
                    .await;
                throttled.push(is_throttled(&response, field));
            }
            throttled
        }
    };
    let spellings = ["ada@example.com", "ADA@example.com", "áda@example.com"];
    assert_eq!(
        throttled("/admin/reset-password", "email", spellings).await,
        [false, false, true]
    );
    assert_eq!(
        throttled("/admin/register", "username", ["grace", "Grace", "gràce"]).await,
        [false, false, true]
    );
}

#[laravel::test(app = create)]
async fn sign_ups_in_another_script_have_limits_of_their_own(app: Application) {
    for (ip, username) in (1..).zip(["李伟", "王芳", "ひろ", "さくら"]) {
        let signed_up = app
            .post("/admin/register")
            .json(json!({ "username": username }))
            .with_ip([10, 0, 9, ip])
            .await;
        signed_up.assert_unprocessable();
        assert!(!is_throttled(&signed_up, "username"), "{username}");
    }
}

/// The turn of each comes to nothing while another answer from the address holds it. The renderer says
/// a `423` in a toast on the page that the user is on.
#[laravel::test(app = create)]
async fn an_answer_whose_turn_doesnt_come_is_busy_and_leaves_its_page_open(app: Application) -> laravel::Result<()> {
    let confirmation = app
        .post("/admin/confirm-password")
        .json(json!({ "password": "password" }))
        .acting_as(&Member::new(1, "ada"))
        .submitted_from("/admin/confirm-password");
    let login = login(&app, "ada", "password").submitted_from("/admin/login");
    for (turn, answer) in [
        ("halogen.login.turn", login),
        ("halogen.password_confirmation.turn", confirmation),
    ] {
        let held = cache::lock(&format!("{turn}:10.0.8.1"), 1.minute())?;
        assert!(held.acquire().await?, "{turn}");
        // The wait runs on the runtime's clock, which skips ahead while every task waits.
        tokio::time::pause();
        let answered = answer.with_ip([10, 0, 8, 1]).await;
        tokio::time::resume();
        answered
            .assert_status(423)
            .assert_halogen()
            .component("Halogen/Error")
            .equals("error.status", 423);
    }
    Ok(())
}

/// How many of twelve answers sent at once were verified, each from a session of its own, so that no
/// session lock orders them, as `without_session_lock` leaves one session's.
async fn verified_at_once(app: &Application, member: impl Fn(i64) -> Member) -> laravel::Result<usize> {
    let events = event::fake();
    let answers = (0..12).map(|answer| {
        app.post("/admin/confirm-password")
            .json(json!({ "password": "wrong" }))
            .acting_as(&member(answer))
            .into_future()
    });
    let answers = task::map(answers, 12, async |answer| Ok::<_, laravel::Error>(answer.await)).await?;
    let refused = answers.iter().filter(|answer| is_throttled(answer, "password")).count();
    let verified = events.dispatched::<PasswordConfirmationFailed>().len();
    assert_eq!(refused + verified, 12);
    Ok(verified)
}

#[laravel::test(app = with_a_generous_address)]
async fn confirmations_sent_at_once_dont_outrun_their_users_limit(app: Application) -> laravel::Result<()> {
    assert_eq!(verified_at_once(&app, |_| Member::new(1, "ada")).await?, 5);
    Ok(())
}

#[laravel::test(app = create)]
async fn confirmations_sent_at_once_dont_outrun_their_addresss_limit(app: Application) -> laravel::Result<()> {
    assert_eq!(
        verified_at_once(&app, |answer| Member::new(100 + answer, "staff")).await?,
        5
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn a_right_confirmation_counts_against_neither_limit(app: Application) {
    let events = event::fake();
    let confirm = |member: Member| {
        app.post("/admin/confirm-password")
            .json(json!({ "password": "password" }))
            .acting_as(&member)
    };
    for id in 0..6 {
        confirm(Member::new(100 + id, "staff")).await.assert_status(201);
    }
    for _ in 0..6 {
        confirm(Member::new(1, "ada")).await.assert_status(201);
    }
    events.assert_dispatched_times::<PasswordConfirmed>(12);
}

#[laravel::test(app = create)]
async fn a_member_who_logs_in_by_username_resets_their_password_by_email(app: Application) {
    let mail = mail::fake();
    let request = app.get("/admin/forgot-password").await.assert_halogen();
    request
        .equals("form.components.0.name", "email")
        .equals("form.components.0.label", "Email address");
    // The username is no address, so it asks for no link.
    app.post("/admin/forgot-password")
        .json(json!({ "email": "ada" }))
        .await
        .assert_invalid(&["email"]);
    app.post("/admin/forgot-password")
        .json(json!({ "email": "ada@example.com" }))
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    assert_eq!(emails.len(), 1);
    assert!(emails[0].has_to("ada@example.com"));
    let ResetPasswordEmail { url, token } = emails[0].mailable();
    assert!(url.ends_with("?email=ada%40example.com"), "{url}");
    app.get(url)
        .await
        .assert_halogen()
        .component("Halogen/Auth/ResetPassword")
        .equals("email", "ada@example.com")
        .equals("isExpired", false)
        .equals("form.components.0.name", "email")
        .equals("form.components.0.readOnly", true);

    app.post("/admin/reset-password")
        .json(json!({
            "email": "ada@example.com",
            "token": token,
            "password": "a-new-password",
            "password_confirmation": "a-new-password",
        }))
        .await
        .assert_redirect_to("/admin/login");
    login(&app, "ada", "password").await.assert_invalid(&["username"]);
    login(&app, "ada", "a-new-password").await.assert_redirect_to("/admin");
}

#[laravel::test(app = create)]
async fn a_reset_that_the_panel_refuses_leaves_no_trace_of_a_link(app: Application) {
    let mail = mail::fake();
    let events = event::fake();
    app.post("/admin/forgot-password")
        .json(json!({ "email": "eve@example.com" }))
        .await
        .assert_redirect();
    assert_eq!(
        events.dispatched::<PasswordResetRequested>()[0].email,
        "eve@example.com"
    );
    assert!(mail.queued::<ResetPasswordEmail>().is_empty());
    events.assert_not_dispatched::<laravel_events::PasswordResetLinkSent<Member>>();

    // Laravel sends one link a minute, which the refusal hasn't taken from the panel that lets her in.
    app.post("/site/forgot-password")
        .json(json!({ "email": "eve@example.com" }))
        .await
        .assert_redirect();
    assert_eq!(mail.queued::<ResetPasswordEmail>().len(), 1);
    events.assert_dispatched_times::<laravel_events::PasswordResetLinkSent<Member>>(1);
}

#[laravel::test(app = create)]
async fn a_login_dispatches_laravels_events_once_each(app: Application) {
    let events = event::fake();
    login(&app, "ada", "wrong").await.assert_unprocessable();
    let attempts = events.dispatched::<laravel_events::AttemptingLogin>();
    assert_eq!(attempts.len(), 1);
    assert_eq!((attempts[0].login.as_str(), attempts[0].remember), ("ada", false));
    let failed = events.dispatched::<laravel_events::LoginFailed<Member>>();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].login, "ada");
    assert!(failed[0].user.is_none());
    assert_security_event::<LoginFailed>(&events, |event| {
        event.login == "ada" && event.reason == LoginFailure::Credentials
    });

    // A right password that the panel's access rule refuses.
    login(&app, "eve", "password").await.assert_unprocessable();
    let failed = events.dispatched::<laravel_events::LoginFailed<Member>>();
    assert_eq!(failed.len(), 2);
    assert_eq!(failed[1].user.as_ref().map(|user| user.id), Some(2));
    assert_security_event::<LoginFailed>(&events, |event| {
        event.login == "eve" && event.reason == LoginFailure::PanelAccess
    });
    events.assert_not_dispatched::<laravel_events::LoggedIn<Member>>();

    app.post("/admin/login")
        .json(json!({ "username": "ada", "password": "password", "remember": true }))
        .await
        .assert_redirect_to("/admin");
    events.assert_dispatched_times::<laravel_events::AttemptingLogin>(3);
    let logged_in = events.dispatched::<laravel_events::LoggedIn<Member>>();
    assert_eq!(logged_in.len(), 1);
    assert_eq!((logged_in[0].user.id, logged_in[0].remember), (1, true));
    events.assert_not_dispatched::<laravel_events::LoginThrottled>();
}

#[laravel::test(app = create)]
async fn a_throttled_login_dispatches_laravels_event_alone(app: Application) {
    for _ in 0..5 {
        login(&app, "ada", "wrong").with_ip([10, 0, 7, 1]).await;
    }
    let events = event::fake();
    let throttled = login(&app, "ada", "password").with_ip([10, 0, 7, 1]).await;
    assert!(is_throttled(&throttled, "username"));
    let blocked = events.dispatched::<laravel_events::LoginThrottled>();
    assert_eq!(blocked.len(), 1);
    assert_eq!(
        (blocked[0].login.as_str(), blocked[0].ip.to_string()),
        ("ada", "10.0.7.1".to_owned())
    );
    assert!(blocked[0].retry_after.as_secs() <= 12, "{:?}", blocked[0].retry_after);
    events.assert_not_dispatched::<laravel_events::AttemptingLogin>();
    events.assert_not_dispatched::<laravel_events::LoginFailed<Member>>();
}

#[laravel::test(app = create)]
async fn failures_on_the_applications_login_page_lock_the_panels(app: Application) {
    for _ in 0..5 {
        app.post("/login")
            .with_ip([10, 0, 8, 1])
            .json(json!({ "username": "ada", "password": "wrong" }))
            .await;
    }
    let events = event::fake();
    let throttled = login(&app, "ada", "password").with_ip([10, 0, 8, 1]).await;
    throttled.assert_unprocessable();
    assert!(
        throttled.json()["errors"]["username"][0]
            .as_str()
            .is_some_and(|message| message.starts_with("Too many login attempts."))
    );
    events.assert_dispatched_times::<Lockout>(1);
    events.assert_dispatched_times::<laravel_events::LoginThrottled>(1);
    events.assert_not_dispatched::<LoginFailed>();
}

#[laravel::test(app = create)]
async fn a_sign_up_dispatches_laravels_registered_once(app: Application) {
    let events = event::fake();
    app.post("/admin/register")
        .json(json!({
            "name": "Grace",
            "username": "grace",
            "password": "a-new-password",
            "password_confirmation": "a-new-password",
        }))
        .await
        .assert_redirect();
    let registered = events.dispatched::<laravel_events::Registered<Member>>();
    assert_eq!(registered.len(), 1);
    assert_eq!(registered[0].user.username, "grace");
    events.assert_dispatched_times::<laravel_events::LoggedIn<Member>>(1);
    events.assert_dispatched_times::<halogen::events::Registered>(1);
}

#[laravel::test(app = create)]
async fn a_social_login_dispatches_laravels_events_once_each(app: Application) {
    let events = event::fake();
    let callback = async |id: &str| {
        let _social = social::fake().with(social::Provider::GITHUB, social::User::fake(id));
        app.get("/admin/auth/github/callback").await
    };
    for (id, user) in [("99", None), ("2", Some(2))] {
        callback(id).await.assert_redirect_to("/admin/login");
        let failed = events.dispatched::<laravel_events::LoginFailed<Member>>();
        let failed = failed.last().expect("a failed login");
        assert_eq!(failed.login, format!("github:{id}"));
        assert_eq!(failed.user.as_ref().map(|user| user.id), user);
    }
    callback("1").await.assert_redirect_to("/admin");
    events.assert_dispatched_times::<laravel_events::LoginFailed<Member>>(2);
    events.assert_dispatched_times::<laravel_events::AttemptingLogin>(3);
    events.assert_dispatched_times::<laravel_events::LoggedIn<Member>>(1);

    for _ in 0..3 {
        callback("99").await;
    }
    callback("1").await.assert_redirect_to("/admin/login");
    let blocked = events.dispatched::<laravel_events::LoginThrottled>();
    assert_eq!(blocked.len(), 1);
    assert_eq!(blocked[0].login, "github:1");
}

#[laravel::test(app = create)]
async fn the_logins_of_one_network_share_its_limit_and_the_trail_keeps_each_address(app: Application) {
    let events = event::fake();
    let ip = |network: u16, host: u16| [0x2001, 0xdb8, 0, network, 0, 0, 0, host];
    let callback = async |id: &str, ip: [u16; 8]| {
        let _social = social::fake().with(social::Provider::GITHUB, social::User::fake(id));
        app.get("/admin/auth/github/callback").with_ip(ip).await
    };
    for host in 1..=5 {
        callback(&format!("9{host}"), ip(1, host))
            .await
            .assert_redirect_to("/admin/login");
    }
    events.assert_not_dispatched::<laravel_events::LoginThrottled>();

    callback("1", ip(1, 6)).await.assert_redirect_to("/admin/login");
    let refused = login(&app, "ada", "password").with_ip(ip(1, 7)).await;
    assert!(is_throttled(&refused, "username"), "{}", refused.text());
    events.assert_dispatched_times::<laravel_events::LoginThrottled>(2);

    callback("1", ip(2, 1)).await.assert_redirect_to("/admin");
    login(&app, "ada", "password")
        .with_ip(ip(2, 2))
        .await
        .assert_redirect_to("/admin");
    let addresses: Vec<_> = events
        .dispatched::<LoggedIn>()
        .into_iter()
        .map(|login| login.ip.clone())
        .collect();
    assert_eq!(addresses, ["2001:db8:0:2::1", "2001:db8:0:2::2"]);
}

async fn log_out_other_devices(app: &Application, login: &TestResponse) -> TestResponse {
    app.post("/admin/user-menu/actions/log-out-other-devices")
        .with_cookies_from(login)
        .json(json!({}))
        .await
}

#[laravel::test(app = create)]
async fn a_recent_login_confirms_its_a_member_without_a_password_alone(app: Application) {
    app.freeze_time();
    let by_password = login(&app, "ada", "password").await;
    log_out_other_devices(&app, &by_password).await.assert_status(423);

    let _social = social::fake().with(social::Provider::GITHUB, social::User::fake("3"));
    for path in ["/admin/auth/github/callback", "/sso/callback"] {
        let logged_in = app.get(path).await;
        logged_in.assert_redirect_to("/admin");
        log_out_other_devices(&app, &logged_in).await.assert_redirect();

        // The confirm page then has nothing to ask, so it offers to log in again.
        app.travel(15.minutes());
        log_out_other_devices(&app, &logged_in).await.assert_status(423);
        app.get("/admin/confirm-password")
            .with_cookies_from(&logged_in)
            .await
            .assert_halogen()
            .equals("providers", json!([]))
            .equals("hasPassword", false);
        app.post("/admin/confirm-password")
            .with_cookies_from(&logged_in)
            .json(json!({ "password": "" }))
            .await
            .assert_invalid(&["password"]);
    }
}

#[laravel::test(app = create)]
async fn an_action_takes_the_current_password_alone(app: Application) {
    app.freeze_time();
    let ada = login(&app, "ada", "password").await;
    let leave = |password: &str| {
        app.post("/admin/user-menu/actions/leave-team")
            .with_cookies_from(&ada)
            .json(json!({ "password": password }))
    };

    leave("password").await.assert_redirect();
    for _ in 0..4 {
        leave("wrong").await.assert_invalid(&["password"]);
    }
    leave("password").await.assert_status(429);
    app.travel(1.minutes());
    leave("password").await.assert_redirect();
}

#[laravel::test(app = create)]
async fn a_downloads_link_neither_asks_for_the_current_password_again_nor_holds_it(app: Application) {
    app.freeze_time();
    let ada = login(&app, "ada", "password").await;
    let download = |password: &str| {
        app.post("/admin/payslips/actions/download-payslip")
            .with_cookies_from(&ada)
            .json(json!({ "password": password }))
    };

    for _ in 0..4 {
        download("wrong").await.assert_invalid(&["password"]);
    }
    let linked = download("password").await;
    linked.assert_redirect();
    let link = linked.header("location").expect("the file's link").to_owned();
    let file = app.get(&link).with_cookies_from(&ada).await;
    file.assert_ok();
    assert_eq!(file.text(), "June, for []");
}

#[laravel::test(app = create)]
async fn a_reload_keeps_its_page_once_the_password_changed_elsewhere(app: Application) -> laravel::Result<()> {
    let logged_in = login(&app, "ada", "password").await;
    app.get("/admin").with_cookies_from(&logged_in).await.assert_ok();
    laravel::resolve::<Members>().await?.change(1, |member| {
        member.password = Some(PasswordHash::from(PASSWORD.replace("2y", "2b")))
    });
    app.get("/admin/profile")
        .header("x-inertia", "true")
        .header("x-inertia-partial-component", "Halogen/Account/Profile")
        .header("x-inertia-partial-data", "user")
        .with_cookies_from(&logged_in)
        .await
        .assert_unauthorized()
        .assert_exact_json(json!({ "message": "Unauthenticated." }));
    app.get("/admin/profile")
        .with_cookies_from(&logged_in)
        .await
        .assert_redirect_to("/admin/login");
    Ok(())
}

/// The value of the cookie that remembers ada on the site, for a browser whose session ended.
async fn remember(app: &Application, username: &str) -> (TestResponse, String) {
    let logged_in = app
        .post("/site/login")
        .json(json!({ "username": username, "password": "password", "remember": true }))
        .await;
    logged_in.assert_redirect_to("/site");
    let cookie = logged_in.cookie("remember_web").expect("a remember cookie");
    (logged_in, cookie)
}

#[laravel::test(app = create)]
async fn a_remember_cookies_login_is_on_the_trail_once(app: Application) {
    let events = event::fake();
    let (_, cookie) = remember(&app, "ada").await;
    events.assert_dispatched_times::<LoggedIn>(1);

    let back = app.get("/admin").cookie("remember_web", &cookie).await;
    back.assert_ok();
    let logged_in = events.dispatched::<LoggedIn>();
    assert_eq!(logged_in.len(), 2);
    assert_eq!((logged_in[0].panel.as_str(), logged_in[0].remembered), ("/site", false));
    assert_eq!(
        (logged_in[1].panel.as_str(), &logged_in[1].actor),
        ("/admin", &json!(1))
    );
    assert!(logged_in[1].remembered);
    app.get("/admin").with_cookies_from(&back).await.assert_ok();
    events.assert_dispatched_times::<LoggedIn>(2);
}

#[laravel::test(app = create)]
async fn a_remember_cookies_login_is_on_the_trail_when_inertia_answers_the_request(app: Application) {
    let (_, cookie) = remember(&app, "ada").await;
    let events = event::fake();
    let stale = app
        .get("/admin")
        .cookie("remember_web", &cookie)
        .header("x-inertia", "true")
        .header("x-inertia-version", "an-older-build")
        .await;
    stale.assert_status(409);
    events.assert_dispatched_times::<LoggedIn>(1);
}

#[laravel::test(app = create)]
async fn a_login_on_the_applications_page_is_on_the_trail_of_the_panel_it_opens_once(app: Application) {
    let events = event::fake();
    let sam = app.get("/sso/callback").await;
    events.assert_not_dispatched::<LoggedIn>();
    for path in ["/admin", "/admin", "/site"] {
        app.get(path).with_cookies_from(&sam).await.assert_ok();
    }
    let logged_in = events.dispatched::<LoggedIn>();
    assert_eq!(logged_in.len(), 1);
    assert_eq!(
        (logged_in[0].panel.as_str(), &logged_in[0].actor),
        ("/admin", &json!(3))
    );
    assert!(!logged_in[0].remembered);

    // The application notes another login over the same session.
    let again = app.get("/sso/callback").with_cookies_from(&sam).await;
    app.get("/admin").with_cookies_from(&again).await.assert_ok();
    events.assert_dispatched_times::<LoggedIn>(2);
}

#[laravel::test(app = create)]
async fn a_login_on_the_applications_page_is_no_login_to_a_panel_that_denies_the_member(app: Application) {
    let events = event::fake();
    let eve = app
        .post("/login")
        .json(json!({ "username": "eve", "password": "password" }))
        .await;
    app.get("/admin").with_cookies_from(&eve).await.assert_forbidden();
    events.assert_not_dispatched::<LoggedIn>();

    app.get("/site").with_cookies_from(&eve).await.assert_ok();
    let logged_in = events.dispatched::<LoggedIn>();
    assert_eq!(logged_in.len(), 1);
    assert_eq!(logged_in[0].panel, "/site");
}

#[laravel::test(app = create)]
async fn a_member_whom_a_test_acts_as_logs_in_nowhere(app: Application) {
    let events = event::fake();
    app.get("/admin").acting_as(&Member::new(1, "ada")).await.assert_ok();
    events.assert_not_dispatched::<LoggedIn>();
}

#[laravel::test(app = create)]
async fn a_remember_cookie_of_a_member_whom_the_panel_denies_is_no_login_to_it(app: Application) {
    let (_, cookie) = remember(&app, "eve").await;
    let events = event::fake();
    app.get("/admin")
        .cookie("remember_web", &cookie)
        .await
        .assert_forbidden();
    events.assert_not_dispatched::<LoggedIn>();
    events.assert_dispatched_times::<AuthorizationDenied>(1);
}

#[laravel::test(app = create)]
async fn the_panels_remember_cookie_lasts_as_long_as_the_application_says(app: Application) {
    let (logged_in, _) = remember(&app, "ada").await;
    let cookie = logged_in
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|cookie| cookie.to_str().ok())
        .find(|cookie| cookie.starts_with("remember_web="))
        .expect("a remember cookie");
    assert!(cookie.contains("Max-Age=2592000"), "{cookie}");
}

fn with_an_idle_timeout() -> Application {
    configure(admin().idle_timeout(15.minutes())).create()
}

#[laravel::test(app = with_an_idle_timeout)]
async fn an_idle_login_ends_once_and_the_login_page_says_why(app: Application) {
    app.freeze_time();
    let events = event::fake();
    let logged_in = login(&app, "ada", "password").await;
    logged_in.assert_redirect_to("/admin");
    app.travel(15.minutes());

    // What the page sends by itself, and a link that the pointer passes, leave the end to a visit.
    let asked = app
        .get("/admin/idle")
        .with_cookies_from(&logged_in)
        .header("accept", "application/json")
        .await;
    let prefetched = app
        .get("/admin")
        .with_cookies_from(&logged_in)
        .header("purpose", "prefetch")
        .await;
    for response in [&asked, &prefetched] {
        response
            .assert_status(401)
            .assert_exact_json(json!({ "message": "Unauthenticated.", "reason": "idle" }));
    }
    events.assert_not_dispatched::<LoggedOutForInactivity>();

    let left = app.get("/admin").with_cookies_from(&logged_in).await;
    left.assert_redirect_to("/admin/login").assert_guest();
    app.get("/admin")
        .with_cookies_from(&left)
        .await
        .assert_redirect_to("/admin/login");
    let ended = events.dispatched::<LoggedOutForInactivity>();
    assert_eq!(ended.len(), 1);
    assert_eq!((ended[0].panel.as_str(), &ended[0].actor), ("/admin", &json!(1)));

    let page = app.get("/admin/login").with_cookies_from(&left).await;
    page.assert_see_html("for 15 minutes.</p>")
        .assert_dont_see_html(r#"name="remember""#)
        .assert_halogen()
        .equals("idleTimeout", 900);
}

#[laravel::test(app = with_an_idle_timeout)]
async fn a_panel_with_an_idle_timeout_remembers_no_login_and_refuses_a_remembered_one(app: Application) {
    let logged_in = app
        .post("/admin/login")
        .json(json!({ "username": "ada", "password": "password", "remember": true }))
        .await;
    logged_in.assert_redirect_to("/admin");
    assert_eq!(logged_in.cookie("remember_web"), None);

    let (_, cookie) = remember(&app, "ada").await;
    let refused = app.get("/admin").cookie("remember_web", &cookie).await;
    refused.assert_redirect_to("/admin/login").assert_guest();
    app.get("/admin/login")
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .missing("idleTimeout");
    app.get("/site/login")
        .await
        .assert_see_html(r#"<input name="remember" type="checkbox" value="1">"#);
}

#[laravel::test(app = with_an_idle_timeout)]
async fn an_idle_timeout_counts_from_a_login_that_the_application_records(app: Application) {
    app.freeze_time();
    let unrecorded = app
        .post("/login")
        .json(json!({ "username": "ada", "password": "password" }))
        .await;
    app.get("/admin")
        .with_cookies_from(&unrecorded)
        .await
        .assert_redirect_to("/admin/login");

    let recorded = app.get("/sso/callback").await;
    for _ in 0..2 {
        app.travel(14.minutes());
        app.get("/admin").with_cookies_from(&recorded).await.assert_ok();
    }
    app.travel(15.minutes());
    app.get("/admin")
        .with_cookies_from(&recorded)
        .await
        .assert_redirect_to("/admin/login");
}

#[laravel::test(app = with_an_idle_timeout)]
async fn a_member_whom_a_test_acts_as_is_never_idle(app: Application) {
    let ada = Member::new(1, "ada");
    let page = app.get("/admin").acting_as(&ada).await;
    app.travel(20.minutes());
    app.get("/admin")
        .acting_as(&ada)
        .with_cookies_from(&page)
        .await
        .assert_ok();

    // Nor over the session of another, whose time stays their own.
    let sam = app.get("/sso/callback").await;
    app.travel(10.minutes());
    app.get("/admin")
        .acting_as(&ada)
        .with_cookies_from(&sam)
        .await
        .assert_ok();
    app.get("/admin").with_cookies_from(&sam).await.assert_ok();
}

fn with_a_login_lifetime() -> Application {
    configure(admin().login_lifetime(60.minutes())).create()
}

#[laravel::test(app = with_a_login_lifetime)]
async fn a_login_ends_after_its_lifetime_however_active_the_user_is(app: Application) {
    app.freeze_time();
    let events = event::fake();
    let logged_in = login(&app, "ada", "password").await;
    for _ in 0..59 {
        app.travel(1.minute());
        app.get("/admin").with_cookies_from(&logged_in).await.assert_ok();
    }
    let ask = async || {
        app.get("/admin/idle")
            .with_cookies_from(&logged_in)
            .header("accept", "application/json")
            .await
    };
    ask()
        .await
        .assert_ok()
        .assert_exact_json(json!({ "loginSecondsLeft": 60 }));
    app.get("/admin")
        .with_cookies_from(&logged_in)
        .await
        .assert_halogen()
        .equals("panel.loginSecondsLeft", 60)
        .missing("panel.reportsActivity");

    app.travel(1.minute());
    ask()
        .await
        .assert_status(401)
        .assert_exact_json(json!({ "message": "Unauthenticated.", "reason": "idle" }));
    events.assert_not_dispatched::<LoginExpired>();

    let left = app.get("/admin").with_cookies_from(&logged_in).await;
    left.assert_redirect_to("/admin/login").assert_guest();
    let ended = events.dispatched::<LoginExpired>();
    assert_eq!(ended.len(), 1);
    assert_eq!((ended[0].panel.as_str(), &ended[0].actor), ("/admin", &json!(1)));
    events.assert_not_dispatched::<LoggedOutForInactivity>();

    app.get("/admin/login")
        .with_cookies_from(&left)
        .await
        .assert_see_html("your login reached its time limit.</p>")
        .assert_dont_see_html(r#"name="remember""#)
        .assert_halogen()
        .equals("hasExpired", true)
        .missing("idleTimeout");
}

#[laravel::test(app = with_a_login_lifetime)]
async fn a_login_lifetime_refuses_a_remembered_login_and_leaves_a_test_alone(app: Application) {
    let (_, cookie) = remember(&app, "ada").await;
    app.get("/admin")
        .cookie("remember_web", &cookie)
        .await
        .assert_redirect_to("/admin/login")
        .assert_guest();

    let ada = Member::new(1, "ada");
    app.get("/admin").acting_as(&ada).await.assert_ok();
    app.travel(90.minutes());
    app.get("/admin").acting_as(&ada).await.assert_ok();
}

#[laravel::test(app = create)]
#[should_panic(expected = "the session ends after 120 minutes, before its `idle_timeout`")]
async fn an_idle_timeout_past_the_end_of_the_session_fails_the_boot(_app: Application) {
    assert_panel_boots(&admin().idle_timeout(3.hours()));
}

#[laravel::test(app = with_github)]
async fn each_panel_names_its_own_callback_for_a_provider_they_share(app: Application) {
    for panel in ["admin", "site"] {
        let redirect = app.get(format!("/{panel}/auth/github/redirect")).await;
        let location = redirect.header("location").unwrap_or_default();
        let callback = format!("redirect_uri=http%3A%2F%2Flocalhost%2F{panel}%2Fauth%2Fgithub%2Fcallback");
        assert!(location.contains(&callback), "{location}");
        assert!(location.contains("client_id=the-client"), "{location}");
    }
}

#[laravel::test(app = create)]
async fn a_member_with_laravels_second_factor_logs_in_once_the_application_has_their_code(app: Application) {
    let events = event::fake();
    let social = async || {
        let _social = social::fake().with(social::Provider::GITHUB, social::User::fake("4"));
        app.get("/admin/auth/github/callback").await
    };
    let sign_up = json!({
        "name": "Mia",
        "username": "mia",
        "password": "a-new-password",
        "password_confirmation": "a-new-password",
    });
    for response in [
        app.post("/admin/login")
            .form(json!({ "username": "mia", "password": "password" }))
            .await,
        social().await,
        app.post("/admin/register").form(sign_up).await,
    ] {
        response.assert_redirect_to("/two-factor-challenge");
        events.assert_not_dispatched::<laravel_events::LoggedIn<Member>>();
        events.assert_not_dispatched::<LoggedIn>();
        app.get("/admin")
            .with_cookies_from(&response)
            .await
            .assert_redirect_to("/admin/login");
    }

    let asked = app
        .post("/admin/login")
        .form(json!({ "username": "mia", "password": "password" }))
        .await;
    let code = mia().two_factor.expect("credentials").current_code();
    let passed = app
        .post("/two-factor-challenge")
        .with_cookies_from(&asked)
        .json(json!({ "code": code }))
        .await;
    passed.assert_redirect_to("/admin");
    app.get("/admin").with_cookies_from(&passed).await.assert_ok();
}

#[laravel::test(app = create)]
async fn an_inertia_login_loads_the_applications_challenge_page_whole(app: Application) {
    let response = app
        .post("/admin/login")
        .header("x-inertia", "true")
        .form(json!({ "username": "mia", "password": "password" }))
        .await;
    assert_eq!(response.status(), 409);
    assert!(
        response
            .header("x-inertia-location")
            .is_some_and(|url| url.ends_with("/two-factor-challenge"))
    );
}

/// Those who log in with GitHub alone, and a profile.
fn passwordless() -> Application {
    configure(
        Panel::new(Member::is_staff)
            .renderer::<Fixture>()
            .timebox(1.millisecond())
            .password_confirmation(15.minutes())
            .user_menu_items([MenuItem::action::<LogOutOtherDevices>()])
            .profile::<Account>()
            .social_login([Provider::github()])
            .without_password_login(),
    )
    .with_envs([("GITHUB_CLIENT_ID", "the-client"), ("GITHUB_CLIENT_SECRET", "a-secret")])
    .create()
}

#[derive(Input, Serialize, Deserialize)]
struct Contact {
    email: String,
    #[serde(default, skip_serializing)]
    current_password: Option<String>,
}

struct Account;

impl PanelPage for Account {
    type User = Member;
    const SLUG: &'static str = "profile";

    fn title() -> Label {
        "Profile".into()
    }
}

impl Page for Account {
    type Data = Contact;

    const HAS_SUBMIT: bool = true;

    async fn authorize(_member: &Member) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<Contact>) -> Form<Contact> {
        form.components((
            TextInput::new(Contact::email).required(),
            TextInput::new(Contact::current_password)
                .password()
                .current_password()
                .required_when(field(Contact::email).eq("ada@example.com").not()),
        ))
    }

    async fn mount(member: &Member) -> laravel::Result<Option<Contact>> {
        Ok(Some(Contact {
            email: member.email.clone(),
            current_password: None,
        }))
    }

    async fn submit(_member: &Member, contact: Contact) -> laravel::Result<ActionResult> {
        assert_eq!(contact.current_password, None);
        Ok(ActionResult::none())
    }
}

async fn by_github(app: &Application, id: &str) -> TestResponse {
    let _social = social::fake().with(social::Provider::GITHUB, social::User::fake(id));
    app.get("/admin/auth/github/callback").await
}

#[laravel::test(app = passwordless)]
async fn a_panel_without_a_password_login_takes_no_password(app: Application) {
    app.get("/admin/login")
        .await
        .assert_halogen()
        .missing("form")
        .missing("url")
        .equals("socialProviders.0.name", "github");
    // A guest's JSON gets the `401` of a page whose session ended at each address that guests have no route for.
    let refused = login(&app, "ada", "password").await;
    refused.assert_status(401);
    let nowhere = app.post("/admin/nowhere").json(json!({})).await;
    assert_eq!((nowhere.status(), nowhere.text()), (refused.status(), refused.text()));
    app.get("/admin")
        .with_cookies_from(&refused)
        .await
        .assert_redirect_to("/admin/login");

    let logged_in = by_github(&app, "1").await;
    logged_in.assert_redirect_to("/admin");
    app.get("/admin/profile")
        .with_cookies_from(&logged_in)
        .await
        .assert_halogen()
        .equals("withoutPasswordLogin", true)
        .missing("devices");
    let unrouted = login(&app, "ada", "password").with_cookies_from(&logged_in).await;
    assert!(
        [404, 405].contains(&unrouted.status().as_u16()),
        "{}",
        unrouted.status()
    );
    let changed = app
        .put("/admin/password")
        .with_cookies_from(&logged_in)
        .json(json!({
            "current_password": "password",
            "password": "another-password",
            "password_confirmation": "another-password",
        }))
        .await;
    assert!([404, 405].contains(&changed.status().as_u16()), "{}", changed.status());
}

#[laravel::test(app = passwordless)]
async fn a_panel_without_a_password_login_confirms_what_a_form_asks_the_password_for(app: Application) {
    app.freeze_time();
    let logged_in = by_github(&app, "1").await;
    let page = app.get("/admin/profile").with_cookies_from(&logged_in).await;
    assert!(!page.text().contains("current_password"));
    let save = |input: serde_json::Value| app.patch("/admin/profile").with_cookies_from(&logged_in).json(input);
    save(json!({ "email": "new@example.com" })).await.assert_redirect();

    app.travel(15.minutes());
    for input in [
        json!({ "email": "new@example.com" }),
        json!({ "email": "new@example.com", "current_password": "" }),
        json!({ "email": "new@example.com", "current_password": "password" }),
    ] {
        save(input).await.assert_status(423);
    }
    save(json!({ "email": "ada@example.com" })).await.assert_redirect();
    save(json!({ "email": "new@example.com" }))
        .header("precognition", "true")
        .await
        .assert_status(204);
    save(json!({ "email": "new@example.com" }))
        .header("x-inertia", "true")
        .await
        .assert_redirect_to("/admin/confirm-password");
}

#[laravel::test(app = passwordless)]
async fn a_panel_without_a_password_login_confirms_by_another(app: Application) {
    app.freeze_time();
    // ada has a password, which the panel ignores.
    let logged_in = by_github(&app, "1").await;
    log_out_other_devices(&app, &logged_in).await.assert_redirect();
    app.travel(15.minutes());
    log_out_other_devices(&app, &logged_in).await.assert_status(423);
    app.get("/admin/confirm-password")
        .with_cookies_from(&logged_in)
        .await
        .assert_halogen()
        .equals("hasPassword", false);
    for password in ["password", ""] {
        app.post("/admin/confirm-password")
            .with_cookies_from(&logged_in)
            .json(json!({ "password": password }))
            .await
            .assert_invalid(&["password"]);
    }
    log_out_other_devices(&app, &logged_in).await.assert_status(423);
}
