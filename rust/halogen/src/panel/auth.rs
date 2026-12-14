//! The panel's authentication: its login and the guest pages beside it, registration, password
//! resets, email verification and changes, social login, impersonation, password confirmation,
//! multi-factor authentication and the pages' history encryption.

use std::any::TypeId;
use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;

use laravel::auth::{Authenticatable, MustVerifyEmail};
use laravel::mail::Address;
use laravel::rate_limit::Limit;
use laravel::time::{Span, SpanTotal, Unit};
use serde::Serialize;

use super::{AnyPanel, LOGIN_PAGE, Panel};
use crate::auth::email_change::EmailChangeRoutes;
use crate::auth::impersonation::ImpersonationRoutes;
use crate::auth::social::{Provider, SocialLogin};
use crate::auth::{
    AuthRoutes, AuthSlugs, HasEmailChangeVerification, HasImpersonation, HasSocialLogin, Login,
    MultiFactorAuthentication, MultiFactorAuthenticationProvider, PanelLogin, PanelRequestPasswordReset,
    PanelResetPassword, Registration, RequestPasswordReset, ResetPassword, confirmation, timebox,
};
use crate::http::PanelUser;
use crate::http::handlers::verification::Verification;
use crate::http::handlers::{
    auth as login, email_changes, impersonations, password_resets, registrations, social_logins,
};
use crate::panel_id::{Admin, PanelId};
use crate::resource::Resource;
use crate::schema::Icon;

/// Failed logins from one IP address, whatever the login. Filament throttles every attempt from an
/// address to five a minute (`Login::authenticate`); a success doesn't count here.
const LOGIN_RATE_LIMIT: Limit = Limit::per_minute(5);

/// How guests log in, sign up and reset their password, and how users prove who they are.
pub(crate) struct Auth<U> {
    /// The guest routes of the login page, the panel's own unless [`login`](Panel::login) sets another,
    /// or none with [`without_login`](Panel::without_login).
    pub(crate) login: Option<AuthRoutes>,
    pub(crate) password_reset: Option<AuthRoutes>,
    pub(crate) registration: Option<AuthRoutes>,
    pub(crate) email_change: Option<EmailChangeRoutes>,
    pub(crate) social_login: Option<SocialLogin>,
    pub(crate) impersonation: Option<ImpersonationRoutes>,
    /// Whether guests open the resources' lists and View pages.
    pub(crate) guest_access: bool,
    /// How many seconds a user's confirmation that it's them lasts.
    pub(crate) password_confirmation_timeout: i64,
    /// How long a guest's login or reset request takes at least.
    pub(crate) timebox: Duration,
    /// The path segments of the login pages.
    pub(crate) slugs: AuthSlugs,
    /// Whether the password inputs of the panel's own forms show what was typed on demand.
    pub(crate) revealable_passwords: bool,
    pub(crate) verification: Option<Verification<U>>,
    pub(crate) profile: Option<Profile>,
    pub(crate) multi_factor_authentication: Option<Arc<MultiFactorAuthentication<U>>>,
    /// Failed logins from one IP address, whatever the login.
    pub(crate) login_rate_limit: Limit,
    pub(crate) encrypt_history: bool,
}

/// The page that [`Panel::profile`] made the user's profile, with its item in the user menu.
#[derive(Clone, Copy)]
pub(crate) struct Profile {
    pub(crate) page: TypeId,
    pub(crate) label: fn() -> crate::i18n::Label,
    pub(crate) icon: Icon,
}

impl<U: Authenticatable + Serialize> Default for Auth<U> {
    fn default() -> Self {
        Self {
            login: Some(login::routes::<PanelLogin<U>, Admin>),
            password_reset: None,
            registration: None,
            email_change: None,
            social_login: None,
            impersonation: None,
            guest_access: false,
            password_confirmation_timeout: confirmation::DEFAULT_TIMEOUT_SECONDS,
            timebox: timebox::DEFAULT_BUDGET,
            slugs: AuthSlugs::default(),
            revealable_passwords: true,
            verification: None,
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
            login: self.login,
            password_reset: self.password_reset,
            registration: self.registration,
            email_change: self.email_change,
            social_login: self.social_login.clone(),
            impersonation: self.impersonation,
            guest_access: self.guest_access,
            password_confirmation_timeout: self.password_confirmation_timeout,
            timebox: self.timebox,
            slugs: self.slugs.clone(),
            revealable_passwords: self.revealable_passwords,
            verification: self.verification,
            profile: self.profile,
            multi_factor_authentication: self.multi_factor_authentication.clone(),
            login_rate_limit: self.login_rate_limit,
            encrypt_history: self.encrypt_history,
        }
    }
}

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Sends guests to the application's own login page, marked `#[laravel::auth::page(login)]`,
    /// instead of the panel's.
    pub fn without_login(mut self) -> Self {
        self.checks.sets("login");
        self.auth.login = None;
        self
    }

    /// Makes `P` the panel's login page, whose form and checks the host sets (see [`Login`]), such as
    /// a notice above the fields or a captcha.
    pub fn login<P: Login<User = U>>(mut self) -> Self {
        self.checks.sets("login");
        self.auth.login = Some(login::routes::<P, I>);
        self.bind(LOGIN_PAGE);
        self
    }

    /// The login page's path segment, `login` unless set, as in `login_route_slug("sign-in")` for
    /// `{panel}/sign-in`.
    pub fn login_route_slug(mut self, slug: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("login_route_slug");
        self.auth.slugs.login = self.auth_slug(slug.into());
        self
    }

    /// Lets users who forgot their password reset it, from a "Forgot password?" link on the login
    /// page: `{panel}/forgot-password` emails a link to `{panel}/reset-password/{token}` to the user
    /// who logs in as the address given, when the panel's access rule lets them in. Every request
    /// gets the same answer, so the page doesn't tell who has an account, and a failure to queue the
    /// email is reported rather than answered.
    ///
    /// The email is laravel-rust's `ResetPasswordEmail`, which the queue sends, so a worker must run,
    /// and the user type must convert into a mail [`Address`]. A link works once, for 60 minutes, and
    /// a reset logs the user out of their other sessions.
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
        self.auth.password_reset = Some(password_resets::routes::<Q, R, I>);
        self.bind("its password reset");
        self
    }

    /// The path segment of the page that asks for a reset link, `forgot-password` unless set.
    pub fn request_password_reset_route_slug(mut self, slug: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("request_password_reset_route_slug");
        self.auth.slugs.request_password_reset = self.auth_slug(slug.into());
        self
    }

    /// The path segment of the page that sets a new password, `reset-password` unless set: the link
    /// opens `{panel}/{slug}/{token}`.
    pub fn reset_password_route_slug(mut self, slug: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("reset_password_route_slug");
        self.auth.slugs.reset_password = self.auth_slug(slug.into());
        self
    }

    /// Lets guests sign up at `{panel}/register` through the page `P` (see [`Registration`]), whose
    /// `register` creates the user, as Filament's `registration()`, with a "Sign up" link on the
    /// login page. The sign-up logs the new user in; with
    /// [`email_verification`](Self::email_verification), it sends them a link and keeps them on the
    /// prompt, so they open the panel only once their address is verified. Two sign-ups a minute from
    /// one address, and two for one login, are allowed, and each dispatches
    /// [`Registered`](crate::events::Registered).
    pub fn registration<P: Registration<User = U>>(mut self) -> Self {
        self.checks.sets("registration");
        self.auth.registration = Some(registrations::routes::<P, I>);
        self.bind("its registration");
        self
    }

    /// The path segment of the sign-up page, `register` unless set.
    pub fn registration_route_slug(mut self, slug: impl Into<Cow<'static, str>>) -> Self {
        self.checks.sets("registration_route_slug");
        self.auth.slugs.registration = self.auth_slug(slug.into());
        self
    }

    /// Changes a user's email address only once the new one is verified, as Filament's
    /// `emailChangeVerification()`: the profile's `submit` calls
    /// [`request_email_change`](crate::auth::request_email_change) instead of writing the address,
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
            verify: email_changes::verify_routes::<U, I>,
            revert: email_changes::revert_routes::<U, I>,
            links: crate::auth::email_change::links::<U, I>,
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
    /// `{panel}/auth/{provider}/redirect`; the provider sends the user back to
    /// `{panel}/auth/{provider}/callback`, which its `*_REDIRECT_URI` names. The user type's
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
            routes: social_logins::routes::<U, I>,
        });
        self.bind("its social login");
        self
    }

    /// Lets the users whom [`HasImpersonation::can_impersonate`] allows act as others through
    /// [`ImpersonateAction`](crate::action::ImpersonateAction), on a resource of the panel's users:
    /// the session keeps the impersonator's key, every page shows a banner with "Stop impersonating",
    /// and starting and stopping dispatch [`ImpersonationStarted`](crate::events::ImpersonationStarted)
    /// and [`ImpersonationStopped`](crate::events::ImpersonationStopped).
    pub fn impersonation(mut self) -> Self
    where
        U: HasImpersonation,
    {
        self.auth.impersonation = Some(ImpersonationRoutes {
            start: impersonations::start_routes::<U, I>,
            stop: impersonations::stop_routes::<U, I>,
            link: crate::action::impersonate::link::<U, I>,
        });
        self.bind("its impersonation");
        self
    }

    /// Lets guests, visitors who haven't logged in, open the lists and the View pages of the
    /// resources whose policy lets a guest in: a `view_any` that takes `Option<&User>` for the list,
    /// and with `view = true`, a `view` that takes `Option<&User>` for the View page, as Laravel's
    /// policies let guests in with `?User`. A policy method that takes `&User` denies a guest without
    /// running, so the panel's other resources and pages stay for its users.
    ///
    /// A guest sees what a policy method or a `visible_for` that takes `Option<&User>` allows them,
    /// the records of a resource's `query` or `#[filter]`, `#[search]`, `#[tab]` or `#[ternary]`
    /// method that takes `Option<&User>` too, and none through one that takes `&User`. A guest's
    /// sidebar lists the resources they may list and the links whose `visible` allows them. Their
    /// list offers no action, selection, saved view, widget or relationship filter's records, and
    /// their View page shows the resource's infolist, which a resource needs for guests to view a
    /// record. A store-backed resource reads its store for a user, so it shows a guest nothing.
    /// Every other page, the dashboard included, sends a guest to the login page.
    pub fn guest_access(mut self) -> Self {
        self.auth.guest_access = true;
        self
    }

    /// How long a user's confirmation that it's them lasts, which the actions that
    /// [require it](crate::ActionDefinition::requires_password_confirmation) ask for: three hours unless
    /// set, as Laravel's `auth.password_timeout`, as in `.password_confirmation(15.minutes())`.
    ///
    /// The confirm page, `{panel}/confirm-password`, asks for the user's password, or for a code or a
    /// passkey of their second factor when they turned one on, and keeps when they answered in the
    /// session, for that user alone. It allows 5 wrong answers a minute for a user from an address and
    /// the [`login_rate_limit`](Self::login_rate_limit) for the address, and dispatches
    /// [`PasswordConfirmed`](crate::events::PasswordConfirmed) or
    /// [`PasswordConfirmationFailed`](crate::events::PasswordConfirmationFailed).
    ///
    /// # Panics
    ///
    /// When `timeout` isn't positive, or counts months or years, whose length varies, so that the
    /// panel fails to build.
    #[track_caller]
    pub fn password_confirmation(mut self, timeout: Span) -> Self {
        let seconds = timeout
            .total(SpanTotal::from(Unit::Second).days_are_24_hours())
            .unwrap_or_else(|error| {
                panic!("the password confirmation's timeout `{timeout}` has no fixed length: {error}")
            });
        assert!(
            seconds >= 1.0,
            "the password confirmation's timeout `{timeout}` isn't positive"
        );
        self.checks.sets("password_confirmation");
        self.auth.password_confirmation_timeout = seconds as i64;
        self
    }

    /// How long the login's password step and a request for a reset link take at least, from the
    /// request's start, so that an existing account and an unknown login answer after the same time,
    /// as Laravel's `Timebox` does: 500 ms unless set, as in `.timebox(800.milliseconds())`.
    ///
    /// Set it above the slowest path on the panel's hardware, a password check at the application's
    /// bcrypt cost with the user's queries. A request that takes longer answers at once and logs a
    /// warning with its budget and the time it took. A throttled attempt answers at once, since the
    /// throttle counts by address and login whether or not the account exists.
    ///
    /// # Panics
    ///
    /// When `budget` isn't positive, or counts months or years, whose length varies, so that the
    /// panel fails to build.
    #[track_caller]
    pub fn timebox(mut self, budget: Span) -> Self {
        let milliseconds = budget
            .total(SpanTotal::from(Unit::Millisecond).days_are_24_hours())
            .unwrap_or_else(|error| panic!("the timebox `{budget}` has no fixed length: {error}"));
        assert!(milliseconds >= 1.0, "the timebox `{budget}` isn't positive");
        self.checks.sets("timebox");
        self.auth.timebox = Duration::from_millis(milliseconds as u64);
        self
    }

    /// Leaves out the button that shows a typed password, which the password inputs of the panel's
    /// own forms have: the login, the new password of a reset and the profile's password update.
    pub fn without_revealable_passwords(mut self) -> Self {
        self.auth.revealable_passwords = false;
        self
    }

    /// `slug` as a login page's path segment, which the panel fails to boot without: one segment of
    /// letters, digits, `-` and `_`.
    fn auth_slug(&mut self, slug: Cow<'static, str>) -> Cow<'static, str> {
        let is_segment = !slug.is_empty() && slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !is_segment {
            self.checks.problem(format!(
                "the login page's slug `{slug}` isn't one path segment of letters, digits, `-` and `_`"
            ));
        }
        slug
    }

    /// Keeps users who haven't verified their email address on `{panel}/verify-email`, which offers
    /// to send them a new link, until they have. A request that expects JSON gets a `403` instead.
    ///
    /// The link is laravel-rust's `VerificationEmail`, which opens the application's page marked
    /// `#[laravel::auth::page(verify_email)]`. That page's `Redirect::intended` brings the user back
    /// to the panel page they asked for. The user type derives `MustVerifyEmail` and converts into a
    /// mail [`Address`].
    pub fn email_verification(mut self) -> Self
    where
        U: MustVerifyEmail,
        for<'a> &'a U: Into<Address>,
    {
        self.auth.verification = Some(Verification::new::<I>());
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
    /// off for a panel served over plain HTTP.
    pub fn without_history_encryption(mut self) -> Self {
        self.auth.encrypt_history = false;
        self
    }

    /// Throttles the failed logins from one IP address, whatever login they try, to `limit`, rather
    /// than five a minute, as in `login_rate_limit(Limit::per_minute(10))`. Above it, every attempt
    /// from the address, a right password's too, is a `429` until the limit lets one through. A
    /// success doesn't count, so staff who share an office's address don't lock each other out.
    /// The address is `request.ip()`: behind a load balancer, trust it with
    /// `middleware.trust_proxies([..])`, or every user shares its address.
    pub fn login_rate_limit(mut self, limit: Limit) -> Self {
        self.checks.sets("login_rate_limit");
        self.auth.login_rate_limit = limit;
        self
    }
}

/// What keeps the panel's logins from working: a multi-factor authentication without a profile or
/// with two providers of one ID, a social login without a login page, and a resource that
/// impersonates without the panel's impersonation.
pub(crate) fn problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    let mut problems = multi_factor_authentication_problems(panel);
    if panel.auth.social_login.is_some() && panel.auth.login.is_none() {
        problems
            .push("it has a social login and no login page, where its buttons show: drop `without_login()`".to_owned());
    }
    for resource in &panel.resources {
        if panel.auth.impersonation.is_none() && impersonates(&**resource) {
            problems.push(format!(
                "the `{}` resource's `ImpersonateAction` acts as another user, which the panel's impersonation \
                     does: add `impersonation()` to the panel",
                resource.identity().slug(),
            ));
        }
    }
    problems
}

/// What keeps the panel's multi-factor authentication from working: a panel without a
/// [`profile`](Panel::profile) has nowhere to turn a provider on, and the challenge can't tell two
/// providers of one ID apart, the host's and a plugin's among them.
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

/// Whether `resource`, a resource of the panel's users `U`, offers
/// [`ImpersonateAction`](crate::action::ImpersonateAction) in its rows or its record pages' headers,
/// whose run needs the panel's impersonation. The action runs on the users' records alone, so no other
/// resource can offer it, and it is found by its type, so a host's own action of its name passes.
fn impersonates<U: 'static>(resource: &dyn Resource<U>) -> bool {
    resource.identity().model() == std::any::TypeId::of::<U>() && resource.schema().offers_impersonation()
}
