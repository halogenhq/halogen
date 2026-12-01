use halogen::form::{Form, Operation, TextInput};
use halogen::table::{DateColumn, Table, TernaryFilter, TextColumn};

use crate::models::{User, UserPolicy};

#[halogen::resource(model = User, policy = UserPolicy, navigation_icon = "users", record_title_attribute = "name")]
impl UserResource {
    fn form(form: Form<User>) -> Form<User> {
        form.schema((
            TextInput::make(User::name).required().max_length(255),
            TextInput::make(User::email).email().required().unique(),
            TextInput::make(User::password)
                .password()
                .required_on(Operation::Create)
                .min_length(8),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table
            .columns((
                TextColumn::make(User::id).label("ID").sortable().toggleable(),
                TextColumn::make(User::name).sortable().searchable(),
                TextColumn::make(User::email).sortable().searchable().toggleable(),
                DateColumn::make(User::created_at).sortable().toggleable(),
            ))
            .filters([TernaryFilter::make(User::email_verified_at)
                .name("verified")
                .label("Email verified")])
    }
}
