use halogen::Color;
use laravel::auth::{Access, policy};
use laravel::lang;
use laravel::model::{BelongsTo, Faker, HasMany, HasManyThrough, IntoCreate, create, factory, model};
use laravel::str::Str;
use laravel::time::Timestamp;

use crate::models::{Comment, Post, Publication, Role, User};

/// A section of the magazine, such as News or Releases under it, found by its slug in URLs, as in
/// `/admin/categories/news/edit`.
#[model(route_key = "slug")]
pub struct Category {
    pub id: i64,
    /// The title that the section belongs to.
    pub publication_id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub slug: String,
    /// The section's accent on the website, as hex.
    pub color: Option<String>,
    /// The section's icon in the website's menu, by its name.
    pub icon: Option<String>,
    /// Where the section stands in its title's menu, from 1, as the staff order the sections.
    #[default]
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub publication: BelongsTo<Publication>,
    #[belongs_to(foreign_key = "parent_id")]
    pub parent: BelongsTo<Option<Category>>,
    #[has_many]
    pub posts: HasMany<Post>,
    /// The readers' comments on the section's posts, which its editors moderate.
    #[has_many_through(Category::posts, Post::comments)]
    pub comments: HasManyThrough<Comment>,
}

impl Category {
    /// The section's color in the panel: that of its series in the chart of each week's posts, which
    /// takes the theme's chart colors by name.
    pub fn swatch(&self) -> Option<Color> {
        match self.slug.as_str() {
            "news" => Some(Color::Primary),
            "opinion" => Some(Color::custom("teal")),
            "tutorials" => Some(Color::custom("orange")),
            _ => None,
        }
    }
}

/// The taxonomy is the editors'. Contributors list no categories; everyone else reads them.
pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn view_any(user: &User) -> Access {
        match user.role {
            Role::Contributor => Access::deny(lang::get!("An editor files your posts")),
            _ => Access::allow(),
        }
    }

    pub fn view(user: &User, _category: &Category) -> bool {
        user.role != Role::Contributor
    }

    pub fn create(user: &User) -> Access {
        edits_taxonomy(user)
    }

    pub fn update(user: &User, _category: &Category) -> Access {
        edits_taxonomy(user)
    }

    pub fn delete(user: &User, _category: &Category) -> Access {
        edits_taxonomy(user)
    }

    /// The community team hears what the readers look for, and puts the website's menu in that order.
    pub fn reorder(user: &User) -> Access {
        if user.role.can_moderate() {
            Access::allow()
        } else {
            Access::deny(lang::get!("The editors keep the sections"))
        }
    }
}

fn edits_taxonomy(user: &User) -> Access {
    if user.role.can_edit() {
        Access::allow()
    } else {
        Access::deny(lang::get!("The editors keep the sections"))
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        let name = fake.unique().word();
        create!(Category {
            publication: Publication::factory(),
            slug: name.slug(),
            name,
        })
    }
}
