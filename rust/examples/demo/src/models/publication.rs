use halogen::i18n::Catalog;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::str::Str;
use laravel::time::Timestamp;

use crate::admin::newsroom::Newsroom;
use crate::models::User;

/// A title of the publisher: The Forge, and its sister title The Anvil. Its staff belong to it through the
/// `publication_user` table, and the panels find it by its slug, as `/write/forge`.
#[model(route_key = "slug")]
pub struct Publication {
    pub id: i64,
    pub name: String,
    pub slug: String,
    /// The line under the title on the website's masthead.
    pub tagline: Option<String>,
    /// The path of the title's logo on the `public` disk, which the tenant menu shows.
    pub logo: Option<String>,
    /// The title's accent, as `#1447e6`.
    pub color: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub users: BelongsToMany<User>,
}

impl Publication {
    /// The URL of the title's logo, which the `public` disk serves under `/storage`.
    pub fn logo_url(&self) -> Option<String> {
        self.logo.as_ref().map(|path| format!("/storage/{path}"))
    }
}

impl halogen::Tenant for Publication {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn avatar_url(&self) -> Option<String> {
        self.logo_url()
    }

    // The panel's brand is the magazine's name too, so the line tells the title from the brand above it.
    fn current_tenant_label(&self) -> Option<String> {
        Some(Newsroom::CurrentPublication.message())
    }
}

#[factory(Publication)]
pub struct PublicationFactory;

/// A title with a name of its own and the slug it gives.
impl PublicationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Publication> {
        let name = fake.unique().company();
        create!(Publication {
            slug: name.slug(),
            name,
        })
    }
}
