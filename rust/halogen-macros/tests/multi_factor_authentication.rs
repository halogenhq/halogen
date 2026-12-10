//! The derives of the second factors' user traits, on a `#[model]` user: the typed queries they
//! generate compile against the model's columns, and every provider takes the user.

use halogen::auth::{
    AppAuthentication, BoxMultiFactorAuthenticationProvider, ChallengeInput, EmailAuthentication, HasAppAuthentication,
    HasAppAuthenticationRecovery, HasEmailAuthentication, HasPasskeys, Passkey, PasskeyAuthentication,
};
use laravel::auth::{Authenticatable, RememberToken};
use laravel::crypt::Encrypted;
use laravel::db::Json;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "users")]
#[derive(Authenticatable, HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication, HasPasskeys)]
pub struct Staff {
    pub id: i64,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    pub app_authentication_secret: Option<Encrypted<String>>,
    #[serde(skip)]
    pub app_authentication_last_step: Option<i64>,
    #[serde(skip)]
    pub app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>,
    pub has_email_authentication: bool,
    #[serde(skip)]
    pub passkeys: Option<Json<Vec<Passkey>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl From<&Staff> for Address {
    fn from(staff: &Staff) -> Self {
        Address::new(&staff.email)
    }
}

fn providers() -> Vec<BoxMultiFactorAuthenticationProvider<Staff>> {
    vec![
        Box::new(AppAuthentication::new().recoverable().recovery_code_count(10)),
        Box::new(EmailAuthentication::new().code_expiry_minutes(10)),
        Box::new(PasskeyAuthentication::new()),
    ]
}

#[test]
fn each_provider_names_itself_and_what_it_asks_for() {
    let providers = providers();
    let ids: Vec<_> = providers.iter().map(|provider| provider.id()).collect();
    assert_eq!(ids, ["app", "email", "passkey"]);
    let inputs: Vec<_> = providers.iter().map(|provider| provider.input()).collect();
    assert_eq!(
        inputs,
        [
            ChallengeInput::Code { length: 6 },
            ChallengeInput::Code { length: 6 },
            ChallengeInput::Passkey
        ]
    );
}
