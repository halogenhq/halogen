//! A list's search through a relation that reaches its records through others, which a subquery reads as it reads a
//! has-many's. The Forge searches through no such relation, so fixture models show that the boot takes it.

use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::assert_panel_boots;
use halogen::{Panel, any_user};
use laravel::model::{HasMany, HasManyThrough, model};

pub mod support;

use support::User;
use support::renderer::Fixture;

#[model]
pub struct Project {
    pub id: i64,
    pub name: String,
    #[has_many]
    pub environments: HasMany<Environment>,
    #[has_many_through(Project::environments, Environment::deployments)]
    pub deployments: HasManyThrough<Deployment>,
}

#[model]
pub struct Environment {
    pub id: i64,
    pub project_id: i64,
    #[has_many]
    pub deployments: HasMany<Deployment>,
}

#[model]
pub struct Deployment {
    pub id: i64,
    pub environment_id: i64,
    pub commit_hash: String,
}

pub struct ProjectPolicy;

impl ProjectPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _project: &Project) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _project: &Project) -> bool {
        true
    }

    pub fn delete(_user: &User, _project: &Project) -> bool {
        false
    }
}

#[halogen::resource(model = Project, policy = ProjectPolicy, user = User)]
impl halogen::ResourceHooks for ProjectResource {
    fn form(form: Form<Project>) -> Form<Project> {
        form.components((TextInput::new(Project::name).required(),))
    }

    fn table(table: Table<Project>) -> Table<Project> {
        table
            .columns((TextColumn::new(Project::name),))
            .searchable([(Project::deployments, Deployment::commit_hash)])
    }
}

#[test]
fn a_search_through_a_has_many_through_relation_boots() {
    assert_panel_boots(
        &Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<ProjectResource>(),
    );
}
