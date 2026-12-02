use halogen::Icon;
use halogen::action::{BulkActionGroup, BulkActions, DeleteBulkAction};
use halogen::form::{Form, Operation, TextInput};
use halogen::table::{Table, TernaryFilter, TextColumn};
use laravel::db::Builder;

use crate::models::{User, UserPolicy};

#[halogen::resource(model = User, policy = UserPolicy, navigation_icon = Icon::Users, record_title_attribute = "name")]
impl UserResource {
    /// Authors see only themselves, among the users and as the options of a post's author.
    fn query(query: Builder<User>, user: &User) -> Builder<User> {
        query.when(user.is_author(), |query| query.filter(User::id.eq(user.id)))
    }

    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required().max_length(255),
            TextInput::new(User::email).email().required().unique(),
            TextInput::new(User::password)
                .password()
                .revealable()
                .required_on(Operation::Create)
                .min_length(8),
            TextInput::new(User::recovery_code).password().max_length(64),
            // Checked only when filled, so that a save without it keeps working.
            TextInput::virtual_field("password_confirmation")
                .label("Confirm password")
                .password()
                .same(User::password),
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

    /// The selection's actions in one "Bulk actions" menu.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.group(BulkActionGroup::new().add::<DeleteBulkAction>())
    }
}
