use halogen::HasTenants;
use halogen::accounts::{
    AppAuthentication, HasAccountDeletion, HasAppAuthentication, HasAppAuthenticationRecovery, HasEmailAuthentication,
    HasEmailChangeVerification, HasImpersonation, HasPasskeys, HasSocialLogin, Passkey,
};
use laravel::auth::social;
use laravel::auth::{Access, Authenticatable, MustVerifyEmail, RememberToken, policy};
use laravel::crypt::Encrypted;
use laravel::db::{Builder, Json};
use laravel::hash::PasswordHash;
use laravel::lang;
use laravel::mail::Address;
use laravel::model::{BelongsToMany, Changes, Faker, HasMany, Hooks, IntoCreate, create, factory, join_row, model};
use laravel::time::{Timestamp, civil};
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::admin::auth::shared_account;
use crate::models::{Category, Post, Publication};

/// What a staff member does at the magazine, which decides what the panel lets them do.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// The editor-in-chief and the publisher: everything, and the only ones who see writers' fees
    /// and manage other staff.
    #[label("Admin")]
    Admin,
    /// Section editors: every post, the taxonomy, issues and settings.
    #[label("Editor")]
    Editor,
    /// Staff writers, who reach only their own posts.
    #[label("Author")]
    Author,
    /// Freelance writers: as authors, but an editor publishes their posts and their licensed covers
    /// stay private.
    #[label("Contributor")]
    Contributor,
    /// Community managers: comments, meetups, venues and subscribers.
    #[label("Moderator")]
    Moderator,
    /// Board members and analysts, who read everything but subscribers and write nothing.
    #[label("Viewer")]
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

/// A member of the magazine's staff, who logs in to the panel with their password and a second factor:
/// a code from their authenticator app, with recovery codes for a lost phone, a code by email, or a
/// passkey.
#[model(hooks)]
#[derive(
    Authenticatable,
    MustVerifyEmail,
    HasAppAuthentication,
    HasAppAuthenticationRecovery,
    HasEmailAuthentication,
    HasPasskeys,
)]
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
    /// The language the contributors' portal speaks to them, which they choose in its user menu, or none
    /// for the portal's Vietnamese, whatever they chose for the staff's panel.
    pub portal_locale: Option<String>,
    /// The IANA time zone that the panel shows them times in, for staff who work away from the
    /// newsroom, or none for the newsroom's own, Hanoi's.
    pub timezone: Option<String>,
    /// The token of the magazine's own API, which only admins see and rotate in the panel.
    pub api_token: Option<String>,
    /// The secret of the staff member's authenticator app, encrypted, while app authentication is on.
    #[serde(skip)]
    pub app_authentication_secret: Option<Encrypted<String>>,
    /// The last time step whose code passed, so that a code passes once.
    #[serde(skip)]
    pub app_authentication_last_step: Option<i64>,
    /// The hashes of the unused recovery codes, encrypted.
    #[serde(skip)]
    pub app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>,
    /// Whether the panel mails the staff member a code as they log in.
    #[default]
    pub has_email_authentication: bool,
    /// The passkeys that the staff member registered on their profile.
    #[serde(skip)]
    pub passkeys: Option<Json<Vec<Passkey>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub posts: HasMany<Post>,
    /// Those of their posts that readers got this quarter.
    #[has_many(filter = Post::was_published_this_quarter())]
    pub posts_this_quarter: HasMany<Post>,
    /// The posts the staff member reviews.
    #[has_many(foreign_key = "reviewer_id")]
    pub reviewed_posts: HasMany<Post>,
    /// The sections the staff member covers, their beats.
    #[belongs_to_many]
    pub categories: BelongsToMany<Category, Beat>,
    /// The titles the staff member works for. Admins run every title, whether or not it lists them.
    #[belongs_to_many]
    pub publications: BelongsToMany<Publication>,
}

/// The account that a public deployment's visitors share keeps its login and its role, and stays, whoever edits it and
/// wherever, so that the next visitor gets in.
impl Hooks for User {
    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if !is_shared(changes.old(User::email)) {
            return Ok(());
        }
        let mut errors = InvalidInput::new();
        for (changed, field) in [
            (changes.has(User::email), "email"),
            (changes.has(User::password), "password"),
            (changes.has(User::role), "role"),
        ] {
            if changed {
                errors.add(
                    field,
                    format!("Visitors share this account, so its {field} stays as it is."),
                );
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }

    async fn deleting(&self) -> laravel::Result<()> {
        if is_shared(&self.email) {
            Err(laravel::abort_with(409, "Visitors share this account, so it stays."))
        } else {
            Ok(())
        }
    }
}

fn is_shared(email: &str) -> bool {
    shared_account().is_some_and(|(shared, _)| shared == email)
}

/// A staff member's beat, the row of `category_user` that links them to a section they cover.
#[join_row(table = "category_user")]
pub struct Beat {
    /// Whether they lead the section's editors.
    #[default]
    pub lead_editor: bool,
    /// When they started covering it.
    pub since: Option<civil::Date>,
}

/// Where password reset and verification emails go.
impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

/// A staff member's new address replaces the old one only once they open the link that the panel
/// mails to it, and the old address can take the change back for a day.
impl HasEmailChangeVerification for User {
    async fn change_email(&mut self, email: &str) -> laravel::Result<()> {
        self.update().email(email).email_verified_at(laravel::now()).await
    }

    async fn find_for_email_change(id: i64) -> laravel::Result<Option<Self>> {
        User::find(id).await
    }
}

/// Staff sign in with GitHub when their GitHub account's verified address is their staff address:
/// the panel never creates an account, which only admins do by inviting staff.
impl HasSocialLogin for User {
    async fn find_for_social_login(profile: &social::User) -> laravel::Result<Option<Self>> {
        match profile.verified_email() {
            Some(email) => User::query().filter(User::email.eq(email)).first().await,
            None => Ok(None),
        }
    }
}

/// Admins see the panel as a writer sees it, to answer "I can't find my draft", and nobody acts as an
/// admin.
impl HasImpersonation for User {
    fn can_impersonate(&self) -> bool {
        self.is_admin()
    }

    async fn find_for_impersonation(id: i64) -> laravel::Result<Option<Self>> {
        User::find(id).await
    }
}

/// A freelance writer who deletes their account hands their posts, drafts and published alike, to an editor of the title
/// each was written for, or to the first admin where the title has no editor, so that nothing the magazine commissioned
/// goes with them.
impl HasAccountDeletion for User {
    async fn delete_account(self) -> laravel::Result<()> {
        let mut publications = self.posts().pluck(Post::publication_id).await?;
        publications.sort_unstable();
        publications.dedup();
        for publication in publications {
            let editor = User::query()
                .filter(User::role.eq(Role::Editor))
                .has_where(User::publications, Publication::id.eq(publication))
                .order_by(User::id.asc())
                .first()
                .await?;
            let heir = match editor {
                Some(editor) => editor,
                None => User::query()
                    .filter(User::role.eq(Role::Admin))
                    .order_by(User::id.asc())
                    .first()
                    .await?
                    .ok_or_else(|| laravel::Error::msg("the magazine has no admin to hand the posts to"))?,
            };
            self.posts()
                .filter(Post::publication_id.eq(publication))
                .update()
                .user_id(heir.id)
                .await?;
        }
        self.delete().await
    }
}

/// The titles a staff member switches between: admins run all of them, and everyone else the titles they
/// work for, which a new contributor has none of until an editor adds them to one. The panel and the login
/// open the oldest of them, The Forge for whoever works for it.
impl HasTenants<Publication> for User {
    async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
        self.publications_query().order_by(Publication::name.asc()).get().await
    }

    async fn default_tenant(&self) -> laravel::Result<Option<Publication>> {
        self.publications_query()
            .order_by(Publication::created_at.asc())
            .order_by(Publication::id.asc())
            .first()
            .await
    }

    async fn can_access_tenant(&self, publication: &Publication) -> laravel::Result<bool> {
        if self.is_admin() {
            return Ok(true);
        }
        self.publications()
            .query()
            .filter(Publication::id.eq(publication.id))
            .exists()
            .await
    }
}

impl User {
    /// The titles that the staff member works for: every title for an admin.
    fn publications_query(&self) -> Builder<Publication> {
        if self.is_admin() {
            Publication::query()
        } else {
            Publication::query().has_where(Publication::users, User::id.eq(self.id))
        }
    }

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

    /// Whether the staff member turned a second factor on, which the Staff form's Security tab shows
    /// their colleagues.
    pub fn has_multi_factor_authentication(&self) -> bool {
        self.app_authentication_secret().is_some() || self.has_email_authentication() || !self.passkeys().is_empty()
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
            Role::Moderator => Access::deny(lang::get!("Moderators have no staff list.")),
            _ => Access::allow(),
        }
    }

    pub fn view(user: &User, _record: &User) -> bool {
        user.role != Role::Moderator
    }

    /// Only admins invite staff.
    pub fn create(user: &User) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny(lang::get!("Only admins invite staff."))
        }
    }

    /// Admins edit anyone, editors anyone but an admin, and every other writer their own record.
    pub fn update(user: &User, record: &User) -> Access {
        match user.role {
            Role::Admin => Access::allow(),
            Role::Editor if record.role != Role::Admin => Access::allow(),
            Role::Editor => Access::deny(lang::get!("Only admins edit another admin.")),
            Role::Author | Role::Contributor if record.id == user.id => Access::allow(),
            _ => Access::deny(lang::get!("You can't edit staff.")),
        }
    }

    pub fn delete(user: &User, record: &User) -> Access {
        if user.id == record.id {
            Access::deny(lang::get!("You can't delete yourself."))
        } else if user.is_admin() {
            Access::allow()
        } else {
            Access::deny(lang::get!("Only admins delete staff."))
        }
    }

    /// Decides what a new staff member does at the magazine, which only admins do.
    pub fn assign_role(user: &User) -> bool {
        user.is_admin()
    }

    /// Changes a colleague's role, which only admins do, and never their own, so that the magazine
    /// always keeps an admin.
    pub fn change_role(user: &User, member: &User) -> Access {
        if user.id == member.id {
            Access::deny(lang::get!("You can't change your own role."))
        } else if user.is_admin() {
            Access::allow()
        } else {
            Access::deny(lang::get!("Only admins change roles."))
        }
    }

    /// Turns a colleague's second factors off, for someone who lost their phone and their recovery
    /// codes. Staff manage their own on their profile.
    pub fn reset_multi_factor_authentication(user: &User, member: &User) -> Access {
        if user.id == member.id {
            Access::deny(lang::get!("Manage your own on your profile."))
        } else if user.is_admin() {
            Access::allow()
        } else {
            Access::deny(lang::get!("Only admins reset multi-factor authentication."))
        }
    }

    /// Sees and revokes a colleague's AI access from their Staff page: the personal access tokens and
    /// AI clients that act as them, such as a token a contributor forgot. Staff manage their own on
    /// their profile.
    pub fn revoke_ai_access(user: &User, member: &User) -> Access {
        if user.id == member.id {
            Access::deny(lang::get!("Manage your own on your profile."))
        } else if user.is_admin() {
            Access::allow()
        } else {
            Access::deny(lang::get!("Only admins revoke a colleague's AI access."))
        }
    }

    /// Sees what a colleague's role may do on their Access page, which the admins, who change roles,
    /// read before they change one.
    pub fn view_access(user: &User, _member: &User) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny(lang::get!("Only admins see what a role may do."))
        }
    }

    /// Sees and rotates the staff's API tokens, such as a departing writer's.
    pub fn manage_api_tokens(user: &User) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny(lang::get!("Only admins manage API tokens."))
        }
    }
}

#[factory(User)]
pub struct UserFactory;

/// A verified editor who set up their authenticator app, unless a state says otherwise.
impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role: Role::Editor,
            app_authentication_secret: AppAuthentication::<User>::generate_secret(),
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    /// A staff member who hasn't set a second factor up yet, as a new hire.
    pub fn without_multi_factor_authentication(self) -> Self {
        self.state(|user, _| user.app_authentication_secret(None::<String>))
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
