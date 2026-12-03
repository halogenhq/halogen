use halogen::form::{Form, Operation, Select, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};
use halogen::{HasOptions, Icon};
use laravel::db::Builder;

use crate::admin::relation_managers::{PostsRelationManager, ReviewsRelationManager};
use crate::models::{Role, User, UserPolicy};

/// The magazine's staff, the users of the panel. Writers reach only their own record.
#[halogen::resource(
    model = User,
    policy = UserPolicy,
    slug = "staff",
    model_label = "staff member",
    plural_model_label = "staff",
    navigation_label = "Staff",
    view = true,
    navigation_icon = Icon::Users,
    navigation_group = "Administration",
    record_title_attribute = "name"
)]
impl StaffResource {
    fn query(query: Builder<User>, user: &User) -> Builder<User> {
        query.when(user.role.is_writer(), |query| query.filter(User::id.eq(user.id)))
    }

    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required().max_length(255),
            TextInput::new(User::email).email().required().unique(),
            Select::new(User::role).enum_options().required(),
            TextInput::new(User::password)
                .password()
                .revealable()
                .required_on(Operation::Create)
                .min_length(8),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((
            TextColumn::new(User::name).sortable().searchable(),
            TextColumn::new(User::email).sortable().searchable(),
            TextColumn::new(User::role).badge().labels(Role::options()),
        ))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<PostsRelationManager>().add::<ReviewsRelationManager>()
    }
}
