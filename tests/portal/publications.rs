//! The publisher's titles that a member of staff switches between (`HasTenants<Publication>`): those they work for,
//! by name, or every title for an admin, whom no title lists.

use app::models::{Publication, Role};
use halogen::HasTenants;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::staff;

#[laravel::test]
async fn staff_switch_between_the_titles_they_work_for(_app: Application) -> laravel::Result<()> {
    let forge = create!(Publication {
        name: "The Forge",
        slug: "forge"
    })
    .await?;
    let anvil = create!(Publication {
        name: "The Anvil",
        slug: "anvil"
    })
    .await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Contributor).await?;
    let admin = staff(Role::Admin).await?;
    let newcomer = staff(Role::Contributor).await?;
    forge.users().attach([&editor, &writer]).await?;
    anvil.users().attach(&editor).await?;

    let names = |titles: Vec<Publication>| titles.into_iter().map(|title| title.name).collect::<Vec<_>>();
    assert_eq!(names(editor.tenants().await?), ["The Anvil", "The Forge"]);
    assert_eq!(names(writer.tenants().await?), ["The Forge"]);
    assert_eq!(names(admin.tenants().await?), ["The Anvil", "The Forge"]);
    assert!(newcomer.tenants().await?.is_empty());

    assert!(writer.can_access_tenant(&forge).await?);
    assert!(!writer.can_access_tenant(&anvil).await?);
    assert!(admin.can_access_tenant(&anvil).await?);
    assert_eq!(
        writer.default_tenant().await?.map(|title| title.slug),
        Some("forge".to_owned())
    );
    Ok(())
}
