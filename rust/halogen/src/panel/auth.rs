use std::any::TypeId;
use std::sync::Arc;
use std::time::Duration;

use laravel::auth::{MustVerifyEmail, RequestGuard};
use laravel::config::Config;
use laravel::mail::Address;
use laravel::rate_limit::Limit;
use laravel::time::ExactDuration;

use super::{AnyPanel, LOGIN_PAGE, Panel};
use crate::PanelUser;
use crate::accounts::account_deletion::AccountDeletion;
use crate::accounts::email_change::EmailChangeRoutes;
use crate::accounts::guard::Guard;
use crate::accounts::idle;
use crate::accounts::impersonation::ImpersonationRoutes;
use crate::accounts::social::{Provider, SocialLogin};
use crate::accounts::{
    AuthRoutes, EMAIL, HasAccountDeletion, HasEmailChangeVerification, HasImpersonation, HasSocialLogin, Login,
    MultiFactorAuthentication, MultiFactorAuthenticationProvider, PanelLogin, PanelRequestPasswordReset,
    PanelResetPassword, Registration, RequestPasswordReset, ResetPassword, confirmation, login_form, registration_form,
    request_password_reset_form, reset_password_form, timebox,
};
use crate::form::{FormSpec, Operation, save_buttons_problem};
use crate::http::routes::{self, Verification, VerifyPage};
use crate::panel_id::{Admin, PanelId};
use crate::resource::{BoxAbility, Resource};
use crate::schema::Icon;

const LOGIN_RATE_LIMIT: Limit = Limit::per_minute(5);

pub(crate) struct Auth<U> {
    pub(crate) guard: Option<Guard>,
    pub(crate) login: Option<AuthRoutes>,
    pub(crate) password_login: bool,
    pub(crate) password_reset: Option<AuthRoutes>,
    pub(crate) registration: Option<AuthRoutes>,
    // Of the pages of the host's own, which can leave out what the panel reads.
    login_form: Option<PageForm<U>>,
    password_reset_forms: Option<[PageForm<U>; 2]>,
    registration_form: Option<PageForm<U>>,
    pub(crate) email_change: Option<EmailChangeRoutes>,
    pub(crate) social_login: Option<SocialLogin>,
    pub(crate) passkey_login: Option<AuthRoutes>,
    pub(crate) impersonation: Option<ImpersonationRoutes<U>>,
    pub(crate) devices: bool,
    pub(crate) account_deletion: Option<AccountDeletion<U>>,
    pub(crate) guest_access: bool,
    pub(crate) idle_timeout: Option<i64>,
    pub(crate) login_lifetime: Option<i64>,
    pub(crate) password_confirmation_timeout: i64,
    pub(crate) timebox: Duration,
    pub(crate) revealable_passwords: bool,
    pub(crate) verification: Option<Verification<U>>,
    pub(crate) verify_page: Option<VerifyPage>,
    pub(crate) profile: Option<Profile>,
    pub(crate) multi_factor_authentication: Option<Arc<MultiFactorAuthentication<U>>>,
    pub(crate) login_rate_limit: Limit,
    pub(crate) encrypt_history: bool,
}

type PageForm<U> = fn(&AnyPanel<U>) -> FormSpec;

#[derive(Clone, Copy)]
pub(crate) struct Profile {
    pub(crate) page: TypeId,
    pub(crate) label: fn() -> crate::i18n::Label,
    pub(crate) icon: Icon,
}

impl<U: PanelUser> Default for Auth<U> {
    fn default() -> Self {
        Self {
            guard: None,
            login: Some(routes::login::<PanelLogin<U>, Admin>),
            password_login: true,
            password_reset: None,
            registration: None,
            login_form: None,
            password_reset_forms: None,
            registration_form: None,
            email_change: None,
            social_login: None,
            passkey_login: None,
            impersonation: None,
            devices: true,
            account_deletion: None,
            guest_access: false,
            idle_timeout: None,
            login_lifetime: None,
            password_confirmation_timeout: confirmation::DEFAULT_TIMEOUT_SECONDS,
            timebox: timebox::DEFAULT_BUDGET,
            revealable_passwords: true,
            verification: None,
            verify_page: None,
            profile: None,
            multi_factor_authentication: None,
            login_rate_limit: LOGIN_RATE_LIMIT,
            encrypt_history: true,
        }
    }
}

impl<U> Clone for Auth<U> {
    fn clone(&self) -> Self {
        Self {
            guard: self.guard,
            login: self.login,
            password_login: self.password_login,
            password_reset: self.password_reset,
            registration: self.registration,
            login_form: self.login_form,
            password_reset_forms: self.password_reset_forms,
            registration_form: self.registration_form,
            email_change: self.email_change,
            social_login: self.social_login.clone(),
            passkey_login: self.passkey_login,
            impersonation: self.impersonation,
            devices: self.devices,
            account_deletion: self.account_deletion.clone(),
            guest_access: self.guest_access,
            idle_timeout: self.idle_timeout,
            login_lifetime: self.login_lifetime,
            password_confirmation_timeout: self.password_confirmation_timeout,
            timebox: self.timebox,
            revealable_passwords: self.revealable_passwords,
            verification: self.verification,
            verify_page: self.verify_page,
            profile: self.profile,
            multi_factor_authentication: self.multi_factor_authentication.clone(),
            login_rate_limit: self.login_rate_limit,
            encrypt_history: self.encrypt_history,
        }
    }
}

impl<U> Auth<U> {
    // A remembered login would outlast the panel's limits.
    pub(crate) fn remembers(&self, asked: bool) -> bool {
        asked && self.idle_timeout.is_none() && self.login_lifetime.is_none()
    }

    // Laravel's session guard alone changes a password and ends the other sessions that it opened.
    pub(crate) fn changes_password(&self) -> bool {
        self.password_login && self.guard.is_none()
    }

    pub(crate) fn has_devices(&self) -> bool {
        self.devices && self.guard.is_none()
    }
}

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Logs the panel's users in with the application's own request guard `G` in place of Laravel's
    /// session guard, such as one that reads a token's cookie. `G` may load another user type than
    /// the session guard's, and is a service, registered such as with `#[singleton]`:
    ///
    /// ```ignore
    /// Panel::new(StaffPolicy::view_panel).guard::<StaffGuard>().without_login()
    /// ```
    ///
    /// The panel runs the guard on each of its requests, once the session has started, and asks its
    /// access rule about the user. A guest goes to the application's login page, marked
    /// `#[laravel::auth::page(login)]`, as [`without_login`](Self::without_login) says. **Log out**
    /// ends the session and leads there too. A credential outside the session still logs the user in
    /// until the application ends it.
    ///
    /// The [`profile`](Self::profile) has no form that changes the password and no devices. The panel
    /// fails to boot with its own login page, [`password_reset`](Self::password_reset),
    /// [`registration`](Self::registration), [`social_login`](Self::social_login), `passkey_login`,
    /// [`impersonation`](Self::impersonation), [`email_verification`](Self::email_verification),
    /// [`idle_timeout`](Self::idle_timeout), [`login_lifetime`](Self::login_lifetime) and
    /// [`without_password_login`](Self::without_password_login), which need the session guard.
    ///
    /// Only the host sets it.
    pub fn guard<G: RequestGuard<User = U>>(mut self) -> Self {
        self.checks.host_only("guard");
        self.auth.guard = Some(Guard::of::<G>());
        self
    }

    /// Sends guests to the application's own login page, marked `#[laravel::auth::page(login)]`,
    /// instead of the panel's. That page calls [`record_login`](crate::accounts::record_login) once it
    /// logged a user in.
    pub fn without_login(mut self) -> Self {
        self.checks.sets("login");
        self.auth.login = None;
        self.auth.login_form = None;
        self
    }

    /// Makes `P` the panel's login page, whose form and checks the host sets (see [`Login`]), such as
    /// a notice above the fields or a captcha.
    pub fn login<P: Login<User = U>>(mut self) -> Self {
        self.checks.sets("login");
        self.auth.login = Some(routes::login::<P, I>);
        self.auth.login_form = Some(login_form::<P>);
        self.bind(LOGIN_PAGE);
        self
    }

    /// Takes no password: the login page shows the buttons of [`social_login`](Self::social_login) and
    /// `passkey_login` alone, and the [`profile`](Self::profile) has no form that changes the password. A
    /// user confirms it's them with their second factor, or else by logging in again.
    ///
    /// Only the host sets it. The panel fails to boot beside [`password_reset`](Self::password_reset),
    /// [`registration`](Self::registration), [`login`](Self::login) and
    /// [`without_login`](Self::without_login), and without a social or a passkey login. A panel shares its
    /// session with the application, so a user whom another login page of the same users lets in is let in
    /// here.
    pub fn without_password_login(mut self) -> Self {
        self.checks.host_only("without_password_login");
        self.auth.password_login = false;
        self
    }

    /// Lets users who forgot their password reset it, from a "Forgot password?" link on the login
    /// page: `{panel}/forgot-password` emails a link to `{panel}/reset-password/{token}` to the user
    /// with the address given, when the panel's access rule lets them in. Every request gets the same
    /// answer, so the page doesn't tell who has an account, and a failure to queue the email is reported
    /// rather than answered.
    ///
    /// Both pages ask for an email address, whatever the users log in with. Laravel finds the user with
    /// `UserProvider::find_by_email`, which a provider of the application's own implements when its
    /// `LOGIN_FIELD` isn't `email`.
    ///
    /// The email is laravel-rust's `ResetPasswordEmail`, which the queue sends, so a worker must run,
    /// and the user type must convert into a mail [`Address`]. A link works once, for 60 minutes. A
    /// reset logs the user out of their other sessions, and ends their access tokens and connected
    /// clients in every panel of their user type, each with its own event. A change of the password on
    /// the profile keeps both.
    pub fn password_reset(self) -> Self
    where
        for<'a> &'a U: Into<Address>,
    {
        self.password_reset_pages::<PanelRequestPasswordReset<U>, PanelResetPassword<U>>()
    }

    /// The [`password_reset`](Self::password_reset) with the host's own pages: `Q` asks for the link
    /// and `R` sets the new password (see [`RequestPasswordReset`] and [`ResetPassword`]).
    pub fn password_reset_pages<Q, R>(mut self) -> Self
    where
        Q: RequestPasswordReset<User = U>,
        R: ResetPassword<User = U>,
        for<'a> &'a U: Into<Address>,
    {
        self.checks.sets("password_reset");
        self.auth.password_reset = Some(routes::password_reset::<Q, R, I>);
        self.auth.password_reset_forms = Some([request_password_reset_form::<Q>, reset_password_form::<R>]);
        self.bind("its password reset");
        self
    }

    /// Lets guests sign up at `{panel}/register` through the page `P` (see [`Registration`]), whose
    /// `register` creates the user, as Filament's `registration()`, with a "Sign up" link on the
    /// login page. The sign-up logs the new user in; with
    /// [`email_verification`](Self::email_verification), it sends them a link and keeps them on the
    /// prompt, so they open the panel only once their address is verified. Two sign-ups a minute from
    /// one network, and two for one login, are allowed, and each dispatches Laravel's own `Registered`
    /// and [`Registered`](crate::events::Registered).
    pub fn registration<P: Registration<User = U>>(mut self) -> Self {
        self.checks.sets("registration");
        self.auth.registration = Some(routes::registration::<P, I>);
        self.auth.registration_form = Some(registration_form::<P>);
        self.bind("its registration");
        self
    }

    /// Changes a user's email address only once the new one is verified, as Filament's
    /// `emailChangeVerification()`: the profile's `submit` calls
    /// [`request_email_change`](crate::accounts::request_email_change) instead of writing the address,
    /// which mails the new address a link that works for an hour, and the old one a notice with a link
    /// that reverts the change for a day, even without a login. The user type implements
    /// [`HasEmailChangeVerification`] and converts into a mail [`Address`]. Each link dispatches its
    /// security event, [`EmailChanged`](crate::events::EmailChanged) or
    /// [`EmailChangeReverted`](crate::events::EmailChangeReverted).
    pub fn email_change_verification(mut self) -> Self
    where
        U: HasEmailChangeVerification,
        for<'a> &'a U: Into<Address>,
    {
        self.auth.email_change = Some(EmailChangeRoutes {
            verify: routes::email_change_verify::<U, I>,
            revert: routes::email_change_revert::<U, I>,
            links: routes::email_change_links::<U, I>,
        });
        self.bind("its email change verification");
        self
    }

    /// Offers the login page's guests to log in through `providers` (see [`Provider`]), on
    /// `laravel::auth::social`, as Filament's social login plugin:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel).social_login([Provider::github()])
    /// ```
    ///
    /// Each provider's button shows once its client ID and secret are configured, and leads to
    /// `{panel}/auth/{provider}/redirect`; the provider sends the user back to the panel's own
    /// `{panel}/auth/{provider}/callback`, which its OAuth app must allow. The user type's
    /// [`HasSocialLogin`] links the provider's profile to a user, then the panel's access rule and the
    /// user's second factor follow, as after a password, throttled as the login is.
    ///
    /// The panel fails to boot without providers, with two of one name, and without its login page.
    pub fn social_login(mut self, providers: impl IntoIterator<Item = Provider>) -> Self
    where
        U: HasSocialLogin,
    {
        self.checks.sets("social_login");
        let providers: Arc<[Provider]> = providers.into_iter().collect();
        if providers.is_empty() {
            self.checks.problem(
                "its social login has no providers: pass at least one, such as `Provider::github()`".to_owned(),
            );
        }
        for (index, provider) in providers.iter().enumerate() {
            if providers[..index].iter().any(|other| other.name() == provider.name()) {
                self.checks.problem(format!(
                    "its social login offers the provider `{}` twice: list each provider once",
                    provider.name()
                ));
            }
        }
        self.auth.social_login = Some(SocialLogin {
            providers,
            routes: routes::social_login::<U, I>,
        });
        self.bind("its social login");
        self
    }

    /// Offers **Log in with a passkey** on the login page, and the browser's passkey autofill in its
    /// login field: a passkey that the user added on their profile signs them in without a password,
    /// past the second factor, since it proves possession of the device and its biometric or PIN.
    ///
    /// `{panel}/{login}/passkey` answers the WebAuthn request options to a `GET`, 60 a minute per
    /// network, and signs the user in from the assertion that a `POST` sends, under the login's
    /// [`timebox`](Self::timebox) and its [`login_rate_limit`](Self::login_rate_limit), as
    /// `HasPasskeys::find_for_passkey_login` finds them and the panel's access rule lets them in.
    /// `/.well-known/passkey-endpoints` points password managers at the profile, where users add
    /// and remove passkeys.
    ///
    /// The panel fails to boot without its login page, and without
    /// [`MultiFactorAuthentication::passkeys`].
    #[cfg(feature = "passkeys")]
    pub fn passkey_login(mut self) -> Self
    where
        U: crate::accounts::HasPasskeys,
    {
        self.checks.sets("passkey_login");
        self.auth.passkey_login = Some(routes::passkey_login::<U, I>);
        self.bind("its passkey login");
        self
    }

    /// Lets the users whom [`HasImpersonation::can_impersonate`] allows act as others through
    /// [`ImpersonateAction`](crate::action::ImpersonateAction), on a resource of the panel's users:
    /// the session keeps the impersonator's key, every page shows a banner with "Return to your account",
    /// and starting and stopping dispatch [`ImpersonationStarted`](crate::events::ImpersonationStarted)
    /// and [`ImpersonationStopped`](crate::events::ImpersonationStopped).
    pub fn impersonation(mut self) -> Self
    where
        U: HasImpersonation,
    {
        self.auth.impersonation = Some(ImpersonationRoutes {
            start: routes::impersonation_start::<U, I>,
            stop: routes::impersonation_stop::<U, I>,
            link: routes::impersonation_link::<U, I>,
            impersonator: routes::impersonator::<U>,
        });
        self.bind("its impersonation");
        self
    }

    /// Leaves the devices that a user is logged in on out of the [`profile`](Self::profile), such as for
    /// an account that several people share: each would see the others' addresses, and could log them out.
    ///
    /// The list reads Laravel's `sessions` table, so it needs the `database` session driver. With another
    /// driver the section has its button alone. Only the host sets it: the panel fails to boot when a
    /// plugin does.
    pub fn without_devices(mut self) -> Self {
        self.checks.host_only("without_devices");
        self.auth.devices = false;
        self
    }

    /// Lets every user delete their own account from the [`profile`](Self::profile), whose section
    /// asks them to confirm it's them, as [`password_confirmation`](Self::password_confirmation) does,
    /// before it deletes anything. [`account_deletion_for`](Self::account_deletion_for) lets a policy
    /// decide who may.
    pub fn account_deletion(self) -> Self
    where
        U: HasAccountDeletion,
    {
        self.deletes_accounts(None)
    }

    /// Lets the users whom `ability` allows delete their own account from the
    /// [`profile`](Self::profile), such as `ability!(AdminPolicy::delete_own_account)`: the section
    /// shows a denial's reason in place of its button, and a `DELETE` that it refuses answers `403`
    /// with that reason. A user who acts as another may not.
    ///
    /// The section's `DELETE {profile}` asks for a recent confirmation, then, in one database
    /// transaction, dispatches [`AccountDeleted`](crate::events::AccountDeleted) and runs
    /// [`HasAccountDeletion::delete_account`]. It then logs the user out, which ends the session, and
    /// leads to the login page. The user's other sessions and remember cookies find no user from then
    /// on. The panel fails to boot without a profile.
    pub fn account_deletion_for<F, M>(self, ability: F) -> Self
    where
        U: HasAccountDeletion,
        F: crate::IntoAbility<U, (), M>,
        M: 'static,
    {
        self.deletes_accounts(Some(BoxAbility::new(ability)))
    }

    fn deletes_accounts(mut self, ability: Option<BoxAbility<U>>) -> Self
    where
        U: HasAccountDeletion,
    {
        self.checks.sets("account_deletion");
        self.auth.account_deletion = Some(AccountDeletion {
            ability,
            routes: routes::account_deletion::<U, I>,
        });
        self
    }

    /// Lets guests, visitors who haven't logged in, open the lists and the View pages of the
    /// resources whose policy lets a guest in: a `view_any` that takes `Option<&User>` for the list,
    /// and a `view` that takes `Option<&User>` for the View page, as Laravel's
    /// policies let guests in with `?User`. A policy method that takes `&User` denies a guest without
    /// running, so the panel's other resources and pages stay for its users.
    ///
    /// A guest sees what a policy method or a `visible_for` that takes `Option<&User>` allows them,
    /// the records of a resource's `query` that takes `Option<&User>` too, and none through one that
    /// takes `&User`, nor through a filter's, a tab's or a lens's `query_with` or a table's `search_with`. A guest's
    /// sidebar lists the resources they may list and the links whose `visible` allows them. Their
    /// list offers no action, selection, saved view, widget or relationship filter's records, and
    /// their View page shows the resource's infolist, which a resource needs for guests to view a
    /// record. A store-backed resource reads its store for a user, so it shows a guest nothing.
    /// Every other page, the dashboard included, sends a guest to the login page. Only the host
    /// sets it: the panel fails to boot when a plugin does.
    pub fn guest_access(mut self) -> Self {
        self.checks.host_only("guest_access");
        self.auth.guest_access = true;
        self
    }

    /// Logs a user out once they have done nothing for `limit`, as in `.idle_timeout(15.minutes())`.
    ///
    /// The panel asks them a minute before whether they are still there, and the login page then says why
    /// they were logged out. A visit, a save and typing count. A poll, and whatever else a page loads by
    /// itself, doesn't. The login page has no "Remember me", and a login that a remember cookie made is
    /// refused. The user stays logged in on their other devices.
    ///
    /// The time counts from the login, which [`record_login`](crate::accounts::record_login) notes on a
    /// login page of the application's own. Work in every panel of the application counts, and each
    /// panel ends the login after its own limit. The panel fails to boot when the session ends before
    /// `limit`, as `SESSION_LIFETIME` sets it. Only the host sets it: the panel fails to boot when a
    /// plugin does.
    ///
    /// # Panics
    ///
    /// When `limit` is shorter than two minutes, so that the panel fails to build.
    #[track_caller]
    pub fn idle_timeout(mut self, limit: impl Into<ExactDuration>) -> Self {
        let limit = *limit.into();
        assert!(
            limit.as_secs() >= idle::SHORTEST_SECONDS,
            "the idle timeout of {limit:?} is under two minutes, and the panel warns the user a minute before"
        );
        self.checks.host_only("idle_timeout");
        self.auth.idle_timeout = Some(i64::try_from(limit.as_secs()).unwrap_or(i64::MAX));
        self
    }

    /// Logs a user out once their login has lasted for `limit`, whatever they do, as in
    /// `.login_lifetime(12.hours())`.
    ///
    /// The panel warns them a minute before, and the login page then says why they were logged out. The
    /// time counts from the login, as [`idle_timeout`](Self::idle_timeout)'s does, and confirming their
    /// password doesn't start it again. The login page has no "Remember me", and a login that a remember
    /// cookie made is refused. Each panel of the application ends the login after its own limit. Only the
    /// host sets it: the panel fails to boot when a plugin does.
    ///
    /// # Panics
    ///
    /// When `limit` is shorter than two minutes, so that the panel fails to build.
    #[track_caller]
    pub fn login_lifetime(mut self, limit: impl Into<ExactDuration>) -> Self {
        let limit = *limit.into();
        assert!(
            limit.as_secs() >= idle::SHORTEST_SECONDS,
            "the login lifetime of {limit:?} is under two minutes, and the panel warns the user a minute before"
        );
        self.checks.host_only("login_lifetime");
        self.auth.login_lifetime = Some(i64::try_from(limit.as_secs()).unwrap_or(i64::MAX));
        self
    }

    /// How long a user's confirmation that it's them lasts, which every change of their second factors
    /// and the actions that [require it](crate::ActionDefinition::requires_password_confirmation) ask
    /// for: three hours unless set, as Laravel's `auth.password_timeout`, as in
    /// `.password_confirmation(15.minutes())`.
    ///
    /// The confirm page, `{panel}/confirm-password`, asks for the user's password, or for a code, a
    /// passkey or a recovery code when they turned a second factor on, and keeps when they answered in
    /// the session, for that user alone. A user with neither, whose
    /// [`auth_password`](laravel::auth::Authenticatable::auth_password) is `None`, confirms by logging
    /// in. It allows 5 wrong answers a minute for a user from a network and
    /// the [`login_rate_limit`](Self::login_rate_limit) for the network, and dispatches
    /// [`PasswordConfirmed`](crate::events::PasswordConfirmed) or
    /// [`PasswordConfirmationFailed`](crate::events::PasswordConfirmationFailed).
    ///
    /// # Panics
    ///
    /// When `timeout` is shorter than a second, so that the panel fails to build.
    #[track_caller]
    pub fn password_confirmation(mut self, timeout: impl Into<ExactDuration>) -> Self {
        let timeout = *timeout.into();
        assert!(
            timeout.as_secs() >= 1,
            "the password confirmation's timeout of {timeout:?} isn't positive"
        );
        self.checks.sets("password_confirmation");
        self.auth.password_confirmation_timeout = i64::try_from(timeout.as_secs()).unwrap_or(i64::MAX);
        self
    }

    /// How long the login's password step and a request for a reset link take at least, from the
    /// request's start, so that an existing account and an unknown login answer after the same time,
    /// as Laravel's `Timebox` does: 500 ms unless set, as in `.timebox(800.milliseconds())`.
    ///
    /// Set it above the slowest path on the panel's hardware, a password check at the application's
    /// bcrypt cost with the user's queries. A request that takes longer answers at once and logs a
    /// warning with its budget and the time it took. A throttled attempt answers at once, since the
    /// throttle counts by network and login whether or not the account exists.
    ///
    /// # Panics
    ///
    /// When `budget` is shorter than a millisecond, so that the panel fails to build.
    #[track_caller]
    pub fn timebox(mut self, budget: impl Into<ExactDuration>) -> Self {
        let budget = *budget.into();
        assert!(
            budget >= Duration::from_millis(1),
            "the timebox of {budget:?} isn't positive"
        );
        self.checks.sets("timebox");
        self.auth.timebox = budget;
        self
    }

    /// Leaves out the button that shows a typed password, which the password inputs of the panel's
    /// own forms have: the login, the new password of a reset and the profile's password update.
    pub fn without_revealable_passwords(mut self) -> Self {
        self.auth.revealable_passwords = false;
        self
    }

    /// Keeps users who haven't verified their email address on `{panel}/verify-email`, which offers
    /// to send them a new link, until they have. A request that expects JSON gets a `403` instead.
    ///
    /// The email is laravel-rust's `VerificationEmail`, and its link opens the panel's own
    /// `{panel}/verify-email/verify`, which brings the user back to the panel page they asked for. The
    /// link works for an hour, for that user alone, while they have the address that it was sent to.
    /// The user type derives `MustVerifyEmail` and converts into a mail [`Address`].
    ///
    /// Laravel needs one page of the application that is marked `#[laravel::auth::page(verify_email)]`,
    /// to save the verification with the application's user provider. An application without one of its
    /// own takes Halogen's:
    ///
    /// ```ignore
    /// .with_auth(|auth, _| {
    ///     auth.session::<model::Users<User>>();
    ///     auth.discover("halogen");
    /// })
    /// ```
    pub fn email_verification(mut self) -> Self
    where
        U: MustVerifyEmail,
        for<'a> &'a U: Into<Address>,
    {
        self.auth.verification = Some(Verification::new::<I>());
        self.auth.verify_page = Some(routes::verify_page::<U, I>);
        self.bind("its email verification");
        self
    }

    /// Asks for a second factor after the password, from the providers that the user turned on, such as
    /// codes from an authenticator app, codes by email or a passkey:
    ///
    /// ```ignore
    /// Panel::new(AdminPolicy::view_panel)
    ///     .profile::<EditProfile>()
    ///     .multi_factor_authentication(
    ///         MultiFactorAuthentication::new()
    ///             .app(AppAuthentication::new().recoverable())
    ///             .email(EmailAuthentication::new())
    ///             .required_for(AdminPolicy::requires_multi_factor_authentication),
    ///     )
    /// ```
    ///
    /// The password step then logs nobody in who has a provider on: it leads to
    /// `{panel}/multi-factor-authentication/challenge`, which logs the user in once a provider accepts
    /// its answer, at most 5 attempts a minute per user. Every logged-in route asks for the challenge
    /// too, of a session that logged in anywhere else in the application, and a user whom
    /// [`required_for`](MultiFactorAuthentication::required_for) covers and who has no provider on
    /// sees `{panel}/multi-factor-authentication/set-up` until they turn one on. Users turn providers
    /// on and off on their [`profile`](Self::profile), which the panel fails to boot without, as it
    /// does with two providers of one ID.
    ///
    /// It replaces the providers that [`multi_factor_authentication_provider`] added before it.
    ///
    /// [`multi_factor_authentication_provider`]: Self::multi_factor_authentication_provider
    pub fn multi_factor_authentication(mut self, multi_factor_authentication: MultiFactorAuthentication<U>) -> Self {
        self.checks.sets("multi_factor_authentication");
        self.auth.multi_factor_authentication = Some(Arc::new(multi_factor_authentication));
        self
    }

    /// Adds `provider` to the panel's [`multi_factor_authentication`], after the host's providers, or
    /// turns it on with `provider` alone, as [`MultiFactorAuthentication::provider`] adds one: a
    /// plugin's second factor, such as codes by text message, beside the host's own.
    ///
    /// [`multi_factor_authentication`]: Self::multi_factor_authentication
    pub fn multi_factor_authentication_provider(mut self, provider: impl MultiFactorAuthenticationProvider<U>) -> Self {
        let current = self
            .auth
            .multi_factor_authentication
            .take()
            .map_or_else(MultiFactorAuthentication::new, Arc::unwrap_or_clone);
        self.auth.multi_factor_authentication = Some(Arc::new(current.provider(provider)));
        self
    }

    /// Keeps the panel's pages unencrypted in the browser's history. By default they are encrypted,
    /// so that the records a page showed can't be restored from the history after logging out. The
    /// browser encrypts only in a secure context, over HTTPS or on `localhost`, so turn encryption
    /// off for a panel served over plain HTTP. Only the host sets it: the panel fails to boot when a
    /// plugin does.
    pub fn without_history_encryption(mut self) -> Self {
        self.checks.host_only("without_history_encryption");
        self.auth.encrypt_history = false;
        self
    }

    /// Throttles the failed logins from one network, an IPv4 address or an IPv6 `/64`, whatever login
    /// they try, to `limit`, rather than five a minute, as in
    /// `login_rate_limit(Limit::per_minute(10))`. Above it, every attempt from the network, a right
    /// password's too, is refused on the login field until the limit lets one through. A success
    /// doesn't count, so staff who share an office's address don't lock each other out. The network
    /// is `request.ip_network()`: behind a load balancer, trust it with
    /// `middleware.trust_proxies([..])`, or every user shares its address.
    pub fn login_rate_limit(mut self, limit: Limit) -> Self {
        self.checks.sets("login_rate_limit");
        self.auth.login_rate_limit = limit;
        self
    }
}

pub(crate) fn problems<U: PanelUser>(panel: &AnyPanel<U>, config: Option<&Config>) -> Vec<String> {
    let mut problems = multi_factor_authentication_problems(panel);
    problems.extend(idle_timeout_problem(panel, config));
    problems.extend(form_problems(panel));
    if panel.auth.guard.is_some() {
        problems.extend(guard_problems(&panel.auth));
    } else {
        problems.extend(login_problems(panel));
    }
    if panel.auth.account_deletion.is_some() && panel.auth.profile.is_none() {
        problems.push(
            "it has account deletion but no profile, where its section shows: add one with \
             `.profile::<EditProfile>()`"
                .to_owned(),
        );
    }
    for resource in &panel.resources {
        if panel.auth.impersonation.is_none() && impersonates(&**resource) {
            let fix = if panel.auth.guard.is_some() {
                "needs Laravel's session guard: drop it, since the panel has `guard`"
            } else {
                "the panel's impersonation does: add `impersonation()` to the panel"
            };
            problems.push(format!(
                "the `{}` resource's `ImpersonateAction` acts as another user, which {fix}",
                resource.identity().slug(),
            ));
        }
    }
    problems
}

fn idle_timeout_problem<U>(panel: &AnyPanel<U>, config: Option<&Config>) -> Option<String> {
    let limit = u64::try_from(panel.auth.idle_timeout?).unwrap_or(u64::MAX);
    let lifetime = config?.session.lifetime.as_secs();
    (limit > lifetime).then(|| {
        format!(
            "the session ends after {} minutes, before its `idle_timeout`: raise `SESSION_LIFETIME`, or lower the limit",
            lifetime / 60
        )
    })
}

fn login_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    if panel.auth.social_login.is_some() && panel.auth.login.is_none() {
        problems
            .push("it has a social login and no login page, where its buttons show: drop `without_login()`".to_owned());
    }
    if panel.auth.passkey_login.is_some() {
        problems.extend(passkey_login_problems(panel));
    }
    if !panel.auth.password_login {
        problems.extend(passwordless_problems(&panel.auth));
    }
    problems
}

// What logs a user in to Laravel's session guard, or reads the login from it.
fn guard_problems<U>(auth: &Auth<U>) -> impl Iterator<Item = String> {
    let login = auth.login.is_some().then(|| {
        "it has `guard` and a login page, which logs users in to Laravel's session guard: add `without_login()`, which \
         sends guests to the application's own"
            .to_owned()
    });
    let others = [
        (auth.password_reset.is_some(), "password_reset"),
        (auth.registration.is_some(), "registration"),
        (auth.social_login.is_some(), "social_login"),
        (auth.passkey_login.is_some(), "passkey_login"),
        (!auth.password_login, "without_password_login"),
        (auth.verification.is_some(), "email_verification"),
        (auth.impersonation.is_some(), "impersonation"),
        (auth.idle_timeout.is_some(), "idle_timeout"),
        (auth.login_lifetime.is_some(), "login_lifetime"),
    ]
    .into_iter()
    .filter(|(conflicts, _)| *conflicts)
    .map(|(_, setter)| {
        format!("it has `guard` and `{setter}`, which needs Laravel's session guard: drop one of the two")
    });
    login.into_iter().chain(others)
}

fn passwordless_problems<U>(auth: &Auth<U>) -> impl Iterator<Item = String> {
    [
        (
            auth.login.is_none(),
            "has no login page of its own: drop `without_password_login()` or `without_login()`",
        ),
        (
            auth.login_form.is_some(),
            "never shows the form of its login page: drop `.login::<P>()`",
        ),
        (
            auth.password_reset.is_some(),
            "resets a password that it never asks for: drop `password_reset()`",
        ),
        (
            auth.registration.is_some(),
            "asks for a password at the sign-up: drop `.registration::<P>()`",
        ),
        (
            auth.social_login.is_none() && auth.passkey_login.is_none(),
            "has no way to log in: add `social_login([..])` or `passkey_login()`",
        ),
    ]
    .into_iter()
    .filter(|(conflicts, _)| *conflicts)
    .map(|(_, problem)| format!("it has `without_password_login()` and {problem}"))
}

fn form_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut pages: Vec<(&str, PageForm<U>, &[&str])> = Vec::new();
    let login = [U::LOGIN_FIELD, "password"];
    if let Some(form) = panel.auth.login_form {
        pages.push(("login page", form, &login));
    }
    if let Some([request, reset]) = panel.auth.password_reset_forms {
        pages.push(("page that asks for a reset link", request, &[EMAIL]));
        pages.push((
            "page that sets a new password",
            reset,
            &["password", "password_confirmation"],
        ));
    }
    let registration = [U::LOGIN_FIELD, "password", "password_confirmation"];
    if let Some(form) = panel.auth.registration_form {
        pages.push(("registration page", form, &registration));
    }
    let mut problems = Vec::new();
    for (page, form, required) in pages {
        let form = form(panel);
        problems.extend(save_buttons_problem(&form, &format!("its {page}'s form")));
        for name in required {
            if !form
                .fields()
                .any(|field| field.name() == *name && field.is_writable_on(Operation::Create))
            {
                problems.push(format!(
                    "its {page}'s form doesn't submit the panel's `{name}` field, which the page can't do without: \
                     add it to what `form` returns"
                ));
            }
        }
    }
    problems
}

// Without a `profile`, a user has nowhere to turn a provider on, and the challenge can't tell two providers of one ID
// apart.
fn multi_factor_authentication_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let Some(multi_factor_authentication) = &panel.auth.multi_factor_authentication else {
        return Vec::new();
    };
    let mut problems: Vec<String> = multi_factor_authentication
        .duplicate_ids()
        .into_iter()
        .map(|id| {
            format!(
                "its multi-factor authentication has two providers with the ID `{id}`, which the challenge \
                 can't tell apart: give each its own"
            )
        })
        .collect();
    if panel.auth.profile.is_none() {
        problems.push(
            "it has multi-factor authentication but no profile, where users turn it on and off: add one with \
             `.profile::<EditProfile>()`"
                .to_owned(),
        );
    }
    problems
}

fn passkey_login_problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = Vec::new();
    if panel.auth.login.is_none() {
        problems.push(
            "it has a passkey login and no login page, where its button shows: drop `without_login()`".to_owned(),
        );
    }
    #[cfg(feature = "passkeys")]
    let has_passkeys = panel
        .auth
        .multi_factor_authentication
        .as_ref()
        .is_some_and(|mfa| mfa.passkeys.is_some());
    #[cfg(not(feature = "passkeys"))]
    let has_passkeys = false;
    if !has_passkeys {
        problems.push(
            "it has a passkey login but no passkeys, which users add on their profile: add \
             `MultiFactorAuthentication::new().passkeys(PasskeyAuthentication::new())`"
                .to_owned(),
        );
    }
    problems
}

// Found by its type, so a host's own action of its name passes.
fn impersonates<U: 'static>(resource: &dyn Resource<U>) -> bool {
    resource.identity().model() == std::any::TypeId::of::<U>() && resource.schema().offers_impersonation()
}
