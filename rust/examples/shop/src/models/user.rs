use halogen::accounts::{
    HasAccountDeletion, HasAppAuthentication, HasAppAuthenticationRecovery,
    HasEmailAuthentication, HasEmailChangeVerification, HasImpersonation, HasPasskeys,
    HasSocialLogin, Passkey,
};
use laravel::auth::social;
use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::crypt::Encrypted;
use laravel::db::Json;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// What a member of the shop's team does, which decides what the panel lets them do.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Runs the shop: the catalog, the customers and every order.
    Admin,
    /// Packs and ships the orders and looks after the customers, and reads the catalog.
    Staff,
}

/// A member of the shop's team, who logs in to the panel with their email and password,
/// and with a second factor once they turn one on: a code from their authenticator app,
/// with recovery codes for a lost phone, a code by email, or a passkey.
#[model]
#[derive(
    Authenticatable,
    MustVerifyEmail,
    HasAppAuthentication,
    HasAppAuthenticationRecovery,
    HasEmailAuthentication,
    HasPasskeys,
)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub role: Role,
    /// The language the panel speaks to them, a BCP 47 tag such as `es`, or none for the
    /// panel's.
    pub locale: Option<String>,
    /// The IANA time zone they work in, such as `Europe/Madrid`, or none for the panel's.
    pub timezone: Option<String>,
    /// The secret of the authenticator app, encrypted, while app authentication is on.
    #[serde(skip)]
    pub app_authentication_secret: Option<Encrypted<String>>,
    /// The last time step whose code passed, so that a code passes once.
    #[serde(skip)]
    pub app_authentication_last_step: Option<i64>,
    /// The hashes of the unused recovery codes, encrypted.
    #[serde(skip)]
    pub app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>,
    /// Whether the panel mails a code at each login.
    #[default]
    pub has_email_authentication: bool,
    /// The passkeys registered on the profile.
    #[serde(skip)]
    pub passkeys: Option<Json<Vec<Passkey>>>,
    /// The number on the key fob that they log in with, if they carry one.
    #[serde(skip)]
    pub key_fob_serial: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }
}

/// Where password resets, verification links and email codes go.
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

/// A new address replaces the old one only once its owner opens the link mailed to it.
impl HasEmailChangeVerification for User {
    async fn change_email(&mut self, email: &str) -> laravel::Result<()> {
        self.update()
            .email(email)
            .email_verified_at(laravel::now())
            .await
    }

    async fn find_for_email_change(id: i64) -> laravel::Result<Option<Self>> {
        User::find(id).await
    }
}

/// A provider logs in the member of the team whose address it verified, and never creates
/// an account.
impl HasSocialLogin for User {
    async fn find_for_social_login(
        profile: &social::User,
    ) -> laravel::Result<Option<Self>> {
        match profile.verified_email() {
            Some(email) => User::query().filter(User::email.eq(email)).first().await,
            None => Ok(None),
        }
    }
}

/// Admins see the panel as one of the staff sees it, and nobody acts as an admin.
impl HasImpersonation for User {
    fn can_impersonate(&self) -> bool {
        self.is_admin()
    }

    async fn find_for_impersonation(id: i64) -> laravel::Result<Option<Self>> {
        User::find(id).await
    }
}

//#region users-and-access/profile/delete-account
/// A member of the team who leaves deletes their account from the profile. The orders that
/// they took by phone stay, and the taker's foreign key empties with the user's row.
impl HasAccountDeletion for User {
    async fn delete_account(self) -> laravel::Result<()> {
        self.delete().await
    }
}
//#endregion users-and-access/profile/delete-account

#[factory(User)]
pub struct UserFactory;

/// An admin, unless a state says otherwise.
impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role: Role::Admin,
        })
    }

    pub fn staff(self) -> Self {
        self.state(|user, _| user.role(Role::Staff))
    }
}
