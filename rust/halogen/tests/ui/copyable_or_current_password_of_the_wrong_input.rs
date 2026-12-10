mod support;

use halogen::form::{Form, TextInput};

support::model!(Profile { api_token: String, current_password: String });

fn main() {
    let _ = Form::<Profile>::new().components((
        TextInput::new(Profile::api_token).copyable(),
        TextInput::new(Profile::current_password).password().current_password(),
        TextInput::new(Profile::api_token).password().copyable(),
        TextInput::new(Profile::current_password).current_password(),
    ));
}
