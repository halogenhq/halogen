mod support;

use halogen::form::{Form, Select, TextInput, ToggleButtons};

support::model!(Post { id: i64, user_id: i64, access: String, token: String });
support::model!(User { id: i64, name: String });

fn main() {
    let _ = Form::<Post>::new().components((
        TextInput::new(Post::token).copyable(),
        TextInput::new(Post::token).password().revealable().current_password(),
        TextInput::new(Post::token).password().copyable(),
        TextInput::new(Post::token).revealable(),
        TextInput::new(Post::token).current_password(),
        ToggleButtons::new(Post::access).tooltips([("open", "Anyone may come")]).hidden_button_labels(),
        ToggleButtons::new(Post::access).hidden_button_labels(),
        // A relationship select's options are its related records. Only a relationship to the form's own model, such as
        // a category's parent, holds the record being edited among them.
        Select::relationship(Post::user_id, User::name).options([(1, "One")]),
        Select::relationship(Post::user_id, User::name).ignore_record(),
    ));
}
