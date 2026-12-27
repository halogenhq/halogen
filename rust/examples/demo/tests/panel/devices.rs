//! The devices on a profile past the fifty that it lists. What the list says of a device, who sees none and the logout
//! are the HTTP cases `authentication/devices` and `accounts/devices-while-impersonating`.

use app::models::Role;
use halogen::testing::prelude::*;
use laravel::db::{self, values};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

use crate::support::staff;

fn with_sessions_in_the_database() -> Application {
    app::testing::configure()
        .with_env("SESSION_DRIVER", "database")
        .create()
}

#[laravel::test(app = with_sessions_in_the_database)]
async fn a_profile_lists_fifty_devices_and_counts_the_rest(app: Application) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;
    for index in 0..52_i64 {
        db::table("sessions")
            .insert(values! {
                id: format!("device-{index:02}"),
                user_id: author.id,
                payload: "",
                last_activity: laravel::now().timestamp() - (index + 1).minutes(),
            })
            .await?;
    }

    let profile = app.get("/admin/forge/profile").acting_as_past_challenge(&author).await;
    profile
        .assert_ok()
        .assert_halogen()
        .has_count("devices.items", 50)
        .equals("devices.items.0.isCurrent", true)
        .equals("devices.more", 3);
    Ok(())
}
