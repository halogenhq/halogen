use laravel::auth::{Access, Authenticatable, MustVerifyEmail, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Post;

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
    /// The model serializes it, but neither the users table nor the form shows it, so the panel's
    /// pages never receive it.
    pub api_token: Option<String>,
    /// A secret the model never serializes, which the user form sets through a password input.
    #[serde(skip)]
    pub recovery_code: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub posts: HasMany<Post>,
    /// The posts the user reviews, which the user's edit page associates and dissociates.
    #[has_many(foreign_key = "reviewer_id")]
    pub reviewed_posts: HasMany<Post>,
}

halogen::columns!(User);

/// Where password reset and verification emails go.
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

impl User {
    /// Authors, the `@author.test` users, reach only their own posts and their own user in the
    /// panel, through the resources' `query`.
    pub fn is_author(&self) -> bool {
        self.email.ends_with("@author.test")
    }

    /// Admins, the `@admin.test` users, see what posts cost.
    pub fn is_admin(&self) -> bool {
        self.email.ends_with("@admin.test")
    }

    /// Contributors, the `@contributor.test` users, may not feature a post nor choose its reviewer:
    /// the post form hides and locks those fields for them.
    pub fn is_contributor(&self) -> bool {
        self.email.ends_with("@contributor.test")
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    /// `@guest.test` users may not see the user list, nor pick a post's author among users.
    pub fn view_any(user: &User) -> Access {
        if user.email.ends_with("@guest.test") {
            Access::deny("You can't view users.")
        } else {
            Access::allow()
        }
    }

    /// `@readonly.test` and `@locked.test` give the demo concrete denials to test against.
    pub fn create(user: &User) -> Access {
        if user.email.ends_with("@readonly.test") {
            Access::deny("You can't create users.")
        } else {
            Access::allow()
        }
    }

    pub fn update(_user: &User, record: &User) -> Access {
        if record.email.ends_with("@locked.test") {
            Access::deny("This user is locked.")
        } else {
            Access::allow()
        }
    }

    pub fn delete(user: &User, record: &User) -> Access {
        if user.id == record.id {
            Access::deny("You can't delete yourself.")
        } else {
            Access::allow()
        }
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
