use halogen::action::PanelAction;
use halogen::{Action, ActionDefinition, ActionResult, Color, Icon};
use laravel::auth::Access;
use laravel::process::Process;
use laravel::rate_limit::Limit;
use laravel::task;
use laravel::time::ToSpan;

use crate::models::User;

/// Puts a public deployment's data back to the seed, for a visitor who wants to start over. A deployment offers it
/// by naming the command that does so in `DEMO_RESET_COMMAND`.
#[derive(Action)]
pub struct ResetDemo;

impl ResetDemo {
    pub fn command() -> Option<String> {
        std::env::var("DEMO_RESET_COMMAND").ok()
    }
}

impl PanelAction<User> for ResetDemo {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Reset the demo")
            .past_label("Reset the demo's data")
            .icon(Icon::RotateCcw)
            .color(Color::Danger)
            .requires_confirmation()
            .modal_description(
                "Every visitor's changes and uploads are deleted, the sample data comes back, and \
                 everyone signs in again.",
            )
            .rate_limit(Limit::per_minute(1))
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let command = Self::command().ok_or_else(|| laravel::abort(404))?;
        // A task of its own, which runs to its end when the visitor leaves the page meanwhile.
        task::spawn(async move {
            Process::new([command])
                .timeout(5.minutes())
                .run()
                .await?
                .ensure_successful()?;
            Ok::<_, laravel::Error>(())
        })
        .await??;
        // The page that the visitor was on may show a record that is gone, so their next login opens the panel's home.
        Ok(ActionResult::none().redirect("/admin"))
    }
}
