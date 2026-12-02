mod support;

use halogen::form::{Form, TextInput};
use laravel::hash::PasswordHash;

support::model!(User { password: PasswordHash });

fn main() {
    let _ = Form::<User>::new().components((
        TextInput::new(User::password).password().revealable(),
        TextInput::new(User::password).revealable(),
    ));
}
