use laravel::db::seeder;
use laravel::model::create;
use laravel::storage;

use super::at;
use crate::models::{Role, User};

/// A staff member of the seed: one per role, who all log in with the password `password`, and an
/// invitee who hasn't verified their email yet.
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
}

const STAFF: [Member; 7] = [
    Member {
        name: "Linh Tran",
        email: "test@example.com",
        role: Role::Admin,
        locale: "en",
        timezone: None,
        bio: Some("Editor-in-chief of The Forge, and its first writer."),
        avatar: Some(("avatars/linh-tran.png", include_bytes!("media/avatars/linh-tran.png"))),
        verified: true,
    },
    Member {
        name: "Minh Nguyen",
        email: "editor@example.com",
        role: Role::Editor,
        locale: "vi",
        timezone: None,
        bio: Some("Edits the News and Tutorials sections."),
        avatar: Some((
            "avatars/minh-nguyen.png",
            include_bytes!("media/avatars/minh-nguyen.png"),
        )),
        verified: true,
    },
    Member {
        name: "An Pham",
        email: "author@example.com",
        role: Role::Author,
        locale: "en",
        timezone: None,
        bio: Some("Staff writer on databases and the web."),
        avatar: Some(("avatars/an-pham.png", include_bytes!("media/avatars/an-pham.png"))),
        verified: true,
    },
    Member {
        name: "Bao Le",
        email: "contributor@example.com",
        role: Role::Contributor,
        locale: "vi",
        timezone: None,
        bio: Some("Freelance writer in Da Nang, on Rust and WebAssembly."),
        avatar: Some(("avatars/bao-le.png", include_bytes!("media/avatars/bao-le.png"))),
        verified: true,
    },
    Member {
        name: "Chi Vo",
        email: "moderator@example.com",
        role: Role::Moderator,
        locale: "vi",
        timezone: None,
        bio: Some("Runs the comments, the meetups and the newsletter's audience."),
        avatar: Some(("avatars/chi-vo.png", include_bytes!("media/avatars/chi-vo.png"))),
        verified: true,
    },
    Member {
        name: "Dung Hoang",
        email: "viewer@example.com",
        role: Role::Viewer,
        locale: "en",
        // A board member who reads the panel from Berlin.
        timezone: Some("Europe/Berlin"),
        bio: None,
        avatar: Some(("avatars/dung-hoang.png", include_bytes!("media/avatars/dung-hoang.png"))),
        verified: true,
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
    },
];

/// The magazine's staff, and their portraits on the `public` disk.
#[seeder]
pub async fn staff() -> laravel::Result<()> {
    let public = storage::disk("public")?;
    for (index, member) in (0_i64..).zip(&STAFF) {
        if let Some((path, bytes)) = member.avatar {
            public.put(path, bytes).await?;
        }
        let joined = at(-720 + index * 30, 9, 0)?;
        create!(User {
            name: member.name,
            email: member.email,
            email_verified_at: member.verified.then_some(joined),
            password: "password",
            role: member.role,
            locale: member.locale,
            timezone: member.timezone,
            bio: member.bio,
            avatar: member.avatar.map(|(path, _)| path),
            created_at: joined,
        })
        .await?;
    }

    Ok(())
}

/// The seeded staff member whose email is `email`.
pub(super) async fn member(email: &str) -> laravel::Result<User> {
    User::query().filter(User::email.eq(email)).first_or_fail().await
}
