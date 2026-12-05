use laravel::auth::{Access, Authenticatable, MustVerifyEmail, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Category, Post};

/// What a staff member does at the magazine, which decides what the panel lets them do.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// The editor-in-chief and the publisher: everything, and the only ones who see writers' fees
    /// and manage other staff.
    Admin,
    /// Section editors: every post, the taxonomy, issues and settings.
    Editor,
    /// Staff writers, who reach only their own posts.
    Author,
    /// Freelance writers: as authors, but an editor publishes their posts and their licensed covers
    /// stay private.
    Contributor,
    /// Community managers: comments, meetups, venues and subscribers.
    Moderator,
    /// Board members and analysts, who read everything but subscribers and write nothing.
    Viewer,
}

impl Role {
    /// Runs the magazine's content: posts, the taxonomy, issues, settings and the events' programme.
    pub fn can_edit(self) -> bool {
        matches!(self, Role::Admin | Role::Editor)
    }

    /// Runs the community: comments, meetups, venues and subscribers.
    pub fn can_moderate(self) -> bool {
        matches!(self, Role::Admin | Role::Editor | Role::Moderator)
    }

    /// Writes posts of their own and reaches no one else's.
    pub fn is_writer(self) -> bool {
        matches!(self, Role::Author | Role::Contributor)
    }
}

/// A member of the magazine's staff, who logs in to the panel.
#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub role: Role,
    /// The few lines the website prints under the staff member's articles.
    pub bio: Option<String>,
    /// The path of the staff member's portrait on the `public` disk, which the website shows too.
    pub avatar: Option<String>,
    /// The language the panel speaks to them, `en` or `vi`.
    #[default]
    pub locale: String,
    /// The IANA time zone that the panel shows them times in, for staff who work away from the
    /// newsroom, or none for the newsroom's own, Hanoi's.
    pub timezone: Option<String>,
    /// The token of the host's own API, which the model serializes but the panel never shows.
    pub api_token: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub posts: HasMany<Post>,
    /// The posts the staff member reviews.
    #[has_many(foreign_key = "reviewer_id")]
    pub reviewed_posts: HasMany<Post>,
    /// The sections the staff member covers, their beats.
    #[belongs_to_many]
    pub categories: BelongsToMany<Category>,
}

halogen::columns!(User);

/// Where password reset and verification emails go.
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

impl User {
    /// The staff member that the panel request in progress acts for, whom the panel's `Authenticate`
    /// names in the request's context: none outside the panel, such as in the seeder or a console
    /// command.
    pub async fn acting() -> laravel::Result<Option<User>> {
        match laravel::context::get_hidden::<i64>(halogen::events::ACTOR) {
            Some(id) => User::find(id).await,
            None => Ok(None),
        }
    }

    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }

    /// The URL of the staff member's portrait, which the `public` disk serves under `/storage`.
    pub fn avatar_url(&self) -> Option<String> {
        self.avatar.as_ref().map(|path| format!("/storage/{path}"))
    }
}

/// The staff list. Moderators have none, and writers reach only their own record through the
/// resource's `query`. Nobody deletes themselves, and only admins manage other admins.
pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> Access {
        match user.role {
            Role::Moderator => Access::deny("Moderators have no staff list."),
            _ => Access::allow(),
        }
    }

    pub fn view(user: &User, _record: &User) -> bool {
        user.role != Role::Moderator
    }

    /// Only admins invite staff.
    pub fn create(user: &User) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only admins invite staff."),
        }
    }

    /// Admins edit anyone, editors anyone but an admin, and every other writer their own record.
    pub fn update(user: &User, record: &User) -> Access {
        match user.role {
            Role::Admin => Access::allow(),
            Role::Editor if record.role != Role::Admin => Access::allow(),
            Role::Editor => Access::deny("Only admins edit another admin."),
            Role::Author | Role::Contributor if record.id == user.id => Access::allow(),
            _ => Access::deny("You can't edit staff."),
        }
    }

    pub fn delete(user: &User, record: &User) -> Access {
        if user.id == record.id {
            Access::deny("You can't delete yourself.")
        } else if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only admins delete staff.")
        }
    }

    /// Decides what a staff member does at the magazine, which only admins do.
    pub fn assign_role(user: &User) -> bool {
        user.is_admin()
    }

    /// Rotates a staff member's API token, such as a departing writer's.
    pub fn regenerate_api_token(user: &User, _record: &User) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only admins regenerate API tokens."),
        }
    }
}

#[factory(User)]
pub struct UserFactory;

/// A verified editor, unless a state says otherwise.
impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role: Role::Editor,
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn role(self, role: Role) -> Self {
        self.state(move |user, _| user.role(role))
    }

    pub fn admin(self) -> Self {
        self.role(Role::Admin)
    }

    pub fn editor(self) -> Self {
        self.role(Role::Editor)
    }

    pub fn author(self) -> Self {
        self.role(Role::Author)
    }

    pub fn contributor(self) -> Self {
        self.role(Role::Contributor)
    }

    pub fn moderator(self) -> Self {
        self.role(Role::Moderator)
    }

    pub fn viewer(self) -> Self {
        self.role(Role::Viewer)
    }
}
