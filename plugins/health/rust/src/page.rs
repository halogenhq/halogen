use halogen::action::{PageAction, PageActions};
use halogen::form::Form;
use halogen::widgets::Widgets;
use halogen::{Action, ActionDefinition, ActionResult, Badge, Color, Icon, Notification, PageTable, Status};
use laravel::auth::Access;
use laravel::db;
use laravel::lang;
use laravel::rate_limit::Limit;
use spatie_health::integration::{HealthFactory, run};
use spatie_health::{RunOptions, Snapshot};

use crate::runs::{HealthRuns, latest, problems};
use crate::{HealthChecks, HealthPolicy, HealthUser};

/// The checks' last results, with the runs before them.
#[halogen::page(
    slug = "health",
    title = "Health",
    policy = HealthPolicy::view,
    navigation_icon = Icon::HeartPulse
)]
impl<U: HealthUser> halogen::Page for HealthPage<U> {
    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<RunHealthChecks>()
    }

    fn header_widgets(widgets: Widgets<U>) -> Widgets<U> {
        widgets.add::<HealthChecks<U>>()
    }

    fn table() -> Option<PageTable<U>> {
        Some(HealthRuns::table())
    }

    /// The number of checks that need attention.
    fn navigation_badge(_user: &U) -> Option<impl Future<Output = laravel::Result<Option<Badge>>> + Send> {
        Some(async {
            let count = latest().await?.map_or(0, |run| problems(&run).count());
            Ok((count > 0).then(|| Badge::new(count).color(Color::Danger)))
        })
    }
}

/// Runs every check and keeps its results, as `health:check` does, five times a minute at most for each
/// user, since each run calls every check.
#[derive(Action)]
pub struct RunHealthChecks;

impl<U: HealthUser> PageAction<HealthPage<U>> for RunHealthChecks {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Run checks")
            .icon(Icon::RefreshCw)
            .rate_limit(Limit::per_minute(5))
    }

    async fn authorize(user: &U) -> laravel::Result<Access> {
        Ok(HealthPolicy::run(user))
    }

    // A panel with `database_transactions` runs the action in one, which the checks can't join from the thread that they
    // query the database on, so they run once it commits. Without one they run at once. After the commit an error
    // reaches no response, so a run that fails is reported, and its toast says so.
    async fn handle(_user: &U, _input: ()) -> laravel::Result<ActionResult> {
        db::after_commit(async || {
            let factory = laravel::resolve::<HealthFactory>().await?;
            match run(&factory, RunOptions::default()).await {
                Ok(snapshot) => toast(snapshot.as_ref()),
                Err(error) => {
                    laravel::report(error);
                    Notification::new(lang::get!("The checks didn't finish."))
                        .body(lang::get!("The log has the error."))
                        .status(Status::Danger)
                }
            }
            .send()
        })
        .await?;
        Ok(ActionResult::none())
    }
}

fn toast(snapshot: Option<&Snapshot>) -> Notification {
    let Some(snapshot) = snapshot else {
        return Notification::new(lang::get!("The checks are paused."))
            .body(lang::get!(
                "They run again when the pause ends, or after health:resume."
            ))
            .status(Status::Warning);
    };
    match problems(snapshot).count() {
        0 => Notification::new(lang::get!("All checks pass.")).status(Status::Success),
        count => Notification::new(lang::choice!(
            count as u64,
            ":count check needs attention.",
            ":count checks need attention."
        ))
        .status(Status::Warning),
    }
}
