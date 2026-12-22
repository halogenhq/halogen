use halogen::accounts::{HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication};
use serde::Serialize;

// The secret's column is missing.
#[derive(HasAppAuthentication)]
struct WithoutSecret {
    id: i64,
    email: String,
}

// The secret would reach the pages' props.
#[derive(Serialize, HasAppAuthentication)]
struct WithShownSecret {
    id: i64,
    email: String,
    app_authentication_secret: Option<String>,
    #[serde(skip)]
    app_authentication_last_step: Option<i64>,
}

// The recovery codes would reach the pages' props.
#[derive(HasAppAuthenticationRecovery)]
struct WithShownRecoveryCodes {
    id: i64,
    app_authentication_recovery_codes: Option<Vec<String>>,
}

// The switch is missing.
#[derive(HasEmailAuthentication)]
struct WithoutSwitch {
    id: i64,
}

fn main() {}
