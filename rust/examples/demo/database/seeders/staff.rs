use halogen::accounts::AppAuthentication;
use halogen::ai::{Grant, Scope};
use laravel::db::seeder;
use laravel::feature::HasFeatures;
use laravel::model::create;
use laravel::storage;

use super::{at, ulid_at};
use crate::admin::feature_flags::shared_previews;
use crate::models::{AccessToken, Role, User};

/// The SHA-256 of the secret of the token that Bao Le forgot, a secret that the seed never knew, so
/// that no request authenticates with it.
const FORGOTTEN_TOKEN_HASH: &str = "792817c2ec3a4359de8f47ce781aa6d992369476f0cdbc5901ae72380b09d4db";

/// A staff member of the seed: one per role, who all log in with the password `password`, and an
/// invitee who hasn't verified their email yet. The admin and the editor, of whom the panel requires a
/// second factor, set their authenticator apps up with the fixed demo secrets below, from which the
/// E2E's login computes their codes, and the admin kept one recovery code.
struct Member {
    name: &'static str,
    email: &'static str,
    role: Role,
    locale: &'static str,
    /// The zone of a member who works away from the Hanoi newsroom.
    timezone: Option<&'static str>,
    bio: Option<&'static str>,
    avatar: Option<(&'static str, &'static [u8])>,
    verified: bool,
    /// The secret of their authenticator app, in base32, when they set one up.
    app_authentication_secret: Option<&'static str>,
    /// The recovery code that they kept when they set their authenticator app up.
    recovery_code: Option<&'static str>,
}

// The writers have portraits, which the website prints under their articles; the rest of the staff show their initials.
const STAFF: [Member; 7] = [
    Member {
        name: "Linh Tran",
        email: "test@example.com",
        role: Role::Admin,
        locale: "en",
        timezone: None,
        bio: Some("Editor-in-chief of The Forge, and its first writer."),
        avatar: None,
        verified: true,
        app_authentication_secret: Some("KRUGKICGN5ZGOZJ2EBGGS3TIEBKHEYLO"),
        recovery_code: Some("forgeadmin-singlecode"),
    },
    Member {
        name: "Minh Nguyen",
        email: "editor@example.com",
        role: Role::Editor,
        locale: "vi",
        timezone: None,
        bio: Some("Edits the News and Tutorials sections."),
        avatar: None,
        verified: true,
        app_authentication_secret: Some("KRUGKICGN5ZGOZJ2EBGWS3TIEBHGO6LO"),
        recovery_code: None,
    },
    Member {
        name: "An Pham",
        email: "author@example.com",
        role: Role::Author,
        locale: "en",
        timezone: None,
        bio: Some("Staff writer on databases and the web."),
        avatar: Some((
            "avatars/an-pham.png",
            include_bytes!("../../../../../examples/forge/media/avatars/an-pham.png"),
        )),
        verified: true,
        app_authentication_secret: None,
        recovery_code: None,
    },
    Member {
        name: "Bao Le",
        email: "contributor@example.com",
        role: Role::Contributor,
        locale: "vi",
        timezone: None,
        bio: Some("Freelance writer in Da Nang, on Rust and WebAssembly."),
        avatar: Some((
            "avatars/bao-le.png",
            include_bytes!("../../../../../examples/forge/media/avatars/bao-le.png"),
        )),
        verified: true,
        app_authentication_secret: None,
        recovery_code: None,
    },
    Member {
        name: "Chi Vo",
        email: "moderator@example.com",
        role: Role::Moderator,
        locale: "vi",
        timezone: None,
        bio: Some("Runs the comments, the meetups and the newsletter's audience."),
        avatar: None,
        verified: true,
        app_authentication_secret: None,
        recovery_code: None,
    },
    Member {
        name: "Dung Hoang",
        email: "viewer@example.com",
        role: Role::Viewer,
        locale: "en",
        // A board member who reads the panel from Berlin.
        timezone: Some("Europe/Berlin"),
        bio: None,
        avatar: None,
        verified: true,
        app_authentication_secret: None,
        recovery_code: None,
    },
    Member {
        name: "Hai Do",
        email: "invited@example.com",
        role: Role::Author,
        locale: "en",
        timezone: None,
        bio: None,
        avatar: None,
        verified: false,
        app_authentication_secret: None,
        recovery_code: None,
    },
];

/// The magazine's staff, their portraits on the `public` disk, and the writer who shares previews.
#[seeder]
pub async fn staff() -> laravel::Result<()> {
    let public = storage::disk("public")?;
    for (index, member) in (0_i64..).zip(&STAFF) {
        if let Some((path, bytes)) = member.avatar {
            public.put(path, bytes).await?;
        }
        let joined = at(-720 + index * 30, 9, 0)?;
        let mut user = create!(User {
            name: member.name,
            email: member.email,
            email_verified_at: member.verified.then_some(joined),
            password: "password",
            role: member.role,
            locale: member.locale,
            timezone: member.timezone,
            bio: member.bio,
            avatar: member.avatar.map(|(path, _)| path),
            app_authentication_secret: member.app_authentication_secret,
            created_at: joined,
        })
        .await?;
        if let Some(code) = member.recovery_code {
            AppAuthentication::new()
                .recoverable()
                .save_recovery_codes(&mut user, &[code.to_owned()])
                .await?;
        }
    }
    forgotten_token().await?;
    // The editor-in-chief opened the preview links to one writer so far.
    member("author@example.com")
        .await?
        .features()
        .activate(shared_previews)
        .await?;

    Ok(())
}

/// The personal access token that Bao Le, a freelance contributor, made in the newsroom for a script on
/// his old laptop and forgot, which can still write his posts there for ten more days, and which an
/// admin revokes from his Staff page.
async fn forgotten_token() -> laravel::Result<()> {
    let bao = member("contributor@example.com").await?;
    let created_at = at(-80, 8, 0)?;
    create!(AccessToken {
        id: ulid_at(created_at),
        user_id: bao.id,
        panel: "/admin",
        name: "Old laptop script",
        token_hash: FORGOTTEN_TOKEN_HASH,
        scopes: Grant::new([Scope::Read, Scope::Write]).only(["posts"]),
        expires_at: at(10, 8, 0)?,
        last_used_at: Some(at(-61, 23, 40)?),
        created_at,
    })
    .await?;
    Ok(())
}

/// The seeded staff member whose email is `email`.
pub(super) async fn member(email: &str) -> laravel::Result<User> {
    User::query().filter(User::email.eq(email)).first_or_fail().await
}
