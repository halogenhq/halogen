use laravel::db::seeder;
use laravel::model::create;
use laravel::storage;

use super::at;
use super::staff::member;
use crate::models::Publication;

/// The publisher's titles: The Forge, the magazine, with its anvil on the `public` disk, and The Anvil, its sister
/// title, which shows its initials. Each lists the staff who work for it. The writers work for one title, while the
/// section editor, the community manager and the board serve both, and the admins run every title without a row.
#[seeder]
pub async fn publications() -> laravel::Result<()> {
    super::staff().await?;

    storage::disk("public")?
        .put(
            "publications/forge.svg",
            include_bytes!("../../../../../examples/forge/media/publications/forge.svg"),
        )
        .await?;
    let forge = create!(Publication {
        name: "The Forge",
        slug: "forge",
        tagline: "Software, made by the people who make it.",
        logo: "publications/forge.svg",
        color: "#c9f31d",
        created_at: at(-900, 9, 0)?,
    })
    .await?;
    let anvil = create!(Publication {
        name: "The Anvil",
        slug: "anvil",
        tagline: "Hardware and the code that runs on it.",
        color: "#c2410c",
        created_at: at(-300, 9, 0)?,
    })
    .await?;

    for email in [
        "editor@example.com",
        "author@example.com",
        "contributor@example.com",
        "moderator@example.com",
        "viewer@example.com",
        "invited@example.com",
    ] {
        forge.users().attach(&member(email).await?).await?;
    }
    for email in ["editor@example.com", "moderator@example.com", "viewer@example.com"] {
        anvil.users().attach(&member(email).await?).await?;
    }

    Ok(())
}

/// The seeded title whose slug is `slug`, `forge` or `anvil`.
pub(super) async fn title(slug: &str) -> laravel::Result<Publication> {
    Publication::query()
        .filter(Publication::slug.eq(slug))
        .first_or_fail()
        .await
}
