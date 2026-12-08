mod support;

use halogen::Tenant;
use halogen::form::Form;
use halogen::table::Table;
use laravel::auth::policy;
use laravel::model::model;
use support::User;

#[model(route_key = "slug")]
pub struct Publication {
    pub id: i64,
    pub name: String,
    pub slug: String,
}

impl Tenant for Publication {
    fn name(&self) -> String {
        self.name.clone()
    }
}

#[model]
pub struct Pitch {
    pub id: i64,
    pub publication_id: Option<i64>,
    pub title: String,
}

halogen::columns!(Publication, Pitch);

pub struct PitchPolicy;

#[policy]
impl PitchPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _pitch: &Pitch) -> bool {
        true
    }

    pub fn delete(_user: &User, _pitch: &Pitch) -> bool {
        true
    }
}

// Every record has an owner, so the ownership column is the tenant's key, never an `Option`.
#[halogen::resource(
    model = Pitch,
    policy = PitchPolicy,
    user = User,
    tenant = Publication,
    tenant_ownership_relationship = Pitch::publication_id
)]
impl PitchResource {
    fn form(form: Form<Pitch>) -> Form<Pitch> {
        form
    }

    fn table(table: Table<Pitch>) -> Table<Pitch> {
        table
    }
}

fn main() {}
