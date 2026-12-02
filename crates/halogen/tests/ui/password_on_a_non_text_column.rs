mod support;

use halogen::form::{Form, Password};

support::model!(User { id: i64, name: String, admin: bool });

fn main() {
    let _ = Form::<User>::new().components([Password::new(User::admin)]);
    let _ = Form::<User>::new().components([Password::new(User::name)]);
}
