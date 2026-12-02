use halogen::Icon;
use halogen::form::{Form, Operation, Password, TextInput};
use halogen::table::{Table, TernaryFilter, TextColumn};

use crate::models::{User, UserPolicy};

#[halogen::resource(model = User, policy = UserPolicy, navigation_icon = Icon::Users, record_title_attribute = "name")]
impl UserResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required().max_length(255),
            TextInput::new(User::email).email().required().unique(),
            Password::new(User::password)
                .revealable()
                .required_on(Operation::Create)
                .min_length(8)
                .visible_on(Operation::Edit),
            TextInput::new(User::recovery_code).password().max_length(64),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table
            .columns((
                TextColumn::new(User::id).label("ID").sortable().toggleable(),
                TextColumn::new(User::name).sortable().searchable(),
                TextColumn::new(User::email).sortable().searchable().toggleable(),
                TextColumn::new(User::created_at).date_time().sortable().toggleable(),
            ))
            .filters([TernaryFilter::new(User::email_verified_at)
                .name("verified")
                .label("Email verified")])
    }
}
