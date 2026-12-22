use halogen::accounts::{AppAuthentication, HasAppAuthentication};
use laravel::auth::Authenticatable;
use laravel::hash::PasswordHash;

#[derive(Clone)]
struct User {
    id: i64,
}

impl Authenticatable for User {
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

impl HasAppAuthentication for User {
    fn app_authentication_secret(&self) -> Option<&str> {
        None
    }

    fn app_authentication_holder_name(&self) -> &str {
        "editor@example.com"
    }

    async fn save_app_authentication_secret(&mut self, _: Option<String>) -> laravel::Result<()> {
        Ok(())
    }

    async fn accept_app_authentication_step(&self, _: i64) -> laravel::Result<bool> {
        Ok(false)
    }

    async fn find_for_multi_factor_authentication(_: i64) -> laravel::Result<Option<Self>> {
        Ok(None)
    }
}

// Recovery codes need somewhere to keep them, which only `HasAppAuthenticationRecovery` gives.
fn main() {
    let _ = AppAuthentication::<User>::new().recoverable();
}
