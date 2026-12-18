use halogen::i18n::Catalog;
use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Post, Publication, Records, Role, User};

/// A topic that posts are tagged with, through the `post_tag` join table, curated by the editors
/// from a post. Its table leaves `tags` to the meetups' topics, which are Spatie's.
#[model(table = "post_tags")]
pub struct Tag {
    pub id: i64,
    /// The title that the tag belongs to.
    pub publication_id: i64,
    pub name: String,
    /// The hashtag, lowercase and without dashes, that editors paste into social posts.
    pub handle: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub publication: BelongsTo<Publication>,
    #[belongs_to_many]
    pub posts: BelongsToMany<Post>,
}

/// Editors curate the tags; writers tag their posts with the ones that exist. Contributors list
/// none. Its abilities' names, such as `PostTagPolicy::create`, stay apart from the Tags plugin's
/// `TagPolicy`, which decides the meetups' topics.
pub struct PostTagPolicy;

#[policy]
impl PostTagPolicy {
    pub fn view_any(user: &User) -> Access {
        match user.role {
            Role::Contributor => Access::deny(Records::EditorTagsPosts.message()),
            _ => Access::allow(),
        }
    }

    pub fn create(user: &User) -> Access {
        curates(user)
    }

    /// Also attaching a tag to a post, or detaching it, from the post's Tags tab.
    pub fn update(user: &User, _tag: &Tag) -> Access {
        curates(user)
    }

    pub fn delete(user: &User, _tag: &Tag) -> Access {
        curates(user)
    }
}

fn curates(user: &User) -> Access {
    if user.role.can_edit() {
        Access::allow()
    } else {
        Access::deny(Records::EditorsCurateTags.message())
    }
}

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tag> {
        let name = fake.unique().word();
        create!(Tag {
            publication: Publication::factory(),
            handle: name
                .to_lowercase()
                .replace(|char: char| !char.is_ascii_alphanumeric(), ""),
            name,
        })
    }
}
