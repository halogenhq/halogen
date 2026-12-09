//! A Hanoi newsroom with staff away from it: the panel shows times in Hanoi's zone, or in the staff
//! member's own (`src/admin/mod.rs`), and its pages share the zone that the renderer formats them in.

use crate::support::{ActingAsStaff, forge};
use app::admin::resources::StaffResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_page_shares_the_newsrooms_zone_or_the_staff_members_own(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    for (zone, shared) in [
        (None, "Asia/Ho_Chi_Minh"),
        (Some("Europe/Berlin"), "Europe/Berlin"),
        // A zone that the database doesn't know, such as one written by hand, keeps the newsroom's.
        (Some("Mars/Olympus"), "Asia/Ho_Chi_Minh"),
    ] {
        let user = create!(User::factory().has(User::publications, &forge).admin() { timezone: zone }).await?;
        app.halogen()
            .tenant(&forge)
            .index::<StaffResource>()
            .acting_as_staff(&user)
            .await
            .assert_halogen()
            .equals("panel.timezone", shared);
    }
    Ok(())
}

#[laravel::test]
async fn a_guest_gets_the_newsrooms_zone(app: Application) -> laravel::Result<()> {
    app.get("/admin/login")
        .await
        .assert_halogen()
        .equals("panel.timezone", "Asia/Ho_Chi_Minh");
    Ok(())
}
