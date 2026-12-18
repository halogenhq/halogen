//! The magazine's side of the Health plugin (`halogen-health`, from a repository of its own): who sees
//! what the website runs on, and the checks that say whether it holds.

use std::sync::Arc;

use halogen_health::spatie_health::Check;
use halogen_health::spatie_health::checks::{CacheCheck, DatabaseCheck, LaravelDatabase, UsedDiskSpaceCheck};
use halogen_health::{Health, HealthUser};

use crate::admin::navigation::Desk;
use crate::models::User;

/// The admins, who call the host when a check fails, and run the checks again once it's fixed.
impl HealthUser for User {
    fn can_view_health(&self) -> bool {
        self.is_admin()
    }

    fn can_run_health_checks(&self) -> bool {
        self.is_admin()
    }
}

/// What an issue needs to go out: the database, the cache that holds the writers' sessions, and room on
/// the disk for the covers and the subscribers' workbooks. Its page is an item of the Administration
/// desk of its own, rather than one of the Website cluster's, so that the sidebar counts what fails.
pub fn health() -> Health {
    Health::new(|health| {
        health.checks([
            DatabaseCheck::new(Arc::new(LaravelDatabase)).registered(),
            CacheCheck::new().registered(),
            // Its card shows the share of the disk in use, as 41%, under the plugin's name for the check.
            UsedDiskSpaceCheck::new().registered(),
        ])?;
        Ok(())
    })
    .navigation_group(Desk::Administration)
}
