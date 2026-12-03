use halogen::Panel;
use laravel::auth::Authenticatable;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use serde::Serialize;

#[derive(Clone, Serialize)]
struct User {
    id: i64,
    email: String,
    #[serde(skip)]
    password: Option<PasswordHash>,
}

impl Authenticatable for User {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        self.password.as_ref()
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email)
    }
}

fn view_panel(_: &User) -> bool {
    true
}

// Verification asks whether the user's email is verified, which only `MustVerifyEmail` answers.
fn main() {
    let _ = Panel::<User>::new(view_panel).email_verification();
}
