use halogen::Panel;
use laravel::auth::Authenticatable;
use laravel::hash::PasswordHash;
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

fn view_panel(_: &User) -> bool {
    true
}

// The reset link is an email, so the user must convert into a mail address.
fn main() {
    let _ = Panel::<User>::new(view_panel).password_reset();
}
