use halogen::Icon;
use halogen::action::{BulkActionGroup, BulkActions, DeleteBulkAction};
use halogen::entries::TextEntry;
use halogen::form::{Form, Operation, Tab, Tabs, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TernaryFilter, TextColumn};
use laravel::db::Builder;

use crate::admin::relation_managers::{PostsRelationManager, ReviewedPostsRelationManager};
use crate::models::{User, UserPolicy};

#[halogen::resource(model = User, policy = UserPolicy, navigation_icon = Icon::Users, record_title_attribute = "name")]
impl UserResource {
    /// Authors see only themselves, among the users and as the options of a post's author.
    fn query(query: Builder<User>, user: &User) -> Builder<User> {
        query.when(user.is_author(), |query| query.filter(User::id.eq(user.id)))
    }

    /// The recovery code, which few users change, waits in its own tab.
    fn form(form: Form<User>) -> Form<User> {
        form.components((Tabs::new()
            .tab(
                Tab::new("Profile").icon(Icon::User).schema((
                    TextInput::new(User::name).required().max_length(255),
                    TextInput::new(User::email).email().required().unique(),
                    TextInput::new(User::password)
                        .password()
                        .revealable()
                        .required_on(Operation::Create)
                        .min_length(8),
                    // Checked only when filled, so that a save without it keeps working.
                    TextInput::virtual_field("password_confirmation")
                        .label("Confirm password")
                        .password()
                        .same(User::password),
                    // Only the View page tells when the email was verified.
                    TextEntry::new(User::email_verified_at)
                        .label("Email verified")
                        .placeholder("Not verified")
                        .visible_on(Operation::View),
                )),
            )
            .tab(
                Tab::new("Recovery")
                    .icon(Icon::KeyRound)
                    .schema((TextInput::new(User::recovery_code).password().max_length(64),)),
            ),))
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

    /// The user's posts and reviews, in tabs under the form.
    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers
            .add::<PostsRelationManager>()
            .add::<ReviewedPostsRelationManager>()
    }
}
