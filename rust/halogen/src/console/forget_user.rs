use laravel::console::{Console, command};
use laravel::prelude::*;
use serde_json::Value;

use crate::panel::Panels;

/// Erase a user from the tables that the panels keep: delete what is theirs, such as their notifications and access
/// tokens, empty the messages they wrote, and clear their ID from the activity log. Run it before you delete the
/// user, whose own row stays.
#[command("halogen:forget-user")]
pub(super) async fn forget_user(
    /// The user's ID, as the users' table holds it.
    id: String,
    /// The ID of a panel that the user logs in to, such as `admin`, when the panels have users of several types.
    #[arg(long)]
    panel: Option<String>,
    panels: Inject<Panels>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let panels = match panels.forgetting(panel.as_deref()) {
        Ok(panels) => panels,
        Err(problem) => {
            console.error(problem);
            return Ok(1);
        }
    };
    let mut is_complete = true;
    for forgotten in crate::accounts::forget_in(&panels, &Value::String(id)).await? {
        match forgotten.rows {
            Some(rows) => console.line(format!("{}: {rows}", forgotten.store)),
            None => {
                is_complete = false;
                console.error(format!(
                    "{}: the application's store doesn't implement `forget_user`, so clear it yourself.",
                    forgotten.store
                ));
            }
        }
    }
    if is_complete {
        console.success(
            "The user is erased from the panels' tables. Entries about them in the activity log, names in text and your \
             own tables are yours to check.",
        );
    }
    Ok(u8::from(!is_complete))
}
