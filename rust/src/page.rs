use halogen::action::{PageAction, PageActions};
use halogen::form::Form;
use halogen::widgets::Widgets;
use halogen::{Action, ActionDefinition, ActionResult, Badge, Color, Icon, Notification, PageTable, Status};
use laravel::auth::Access;
use spatie_health::RunOptions;
use spatie_health::integration::{HealthFactory, run};

use crate::runs::{latest, problems};
use crate::{HealthChecks, HealthPolicy, HealthRuns, HealthUser};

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

/// Runs every check and keeps its results, as `health:check` does.
#[derive(Action)]
pub struct RunHealthChecks;

impl<U: HealthUser> PageAction<HealthPage<U>> for RunHealthChecks {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Run checks").icon(Icon::RefreshCw)
    }

    async fn authorize(user: &U) -> laravel::Result<Access> {
        Ok(HealthPolicy::run(user))
    }

    async fn handle(_user: &U, _input: ()) -> laravel::Result<ActionResult> {
        let factory = laravel::resolve::<HealthFactory>().await?;
        let toast = match run(&factory, RunOptions::default()).await? {
            None => Notification::new("The checks are paused.")
                .body("They run again when the pause ends, or after health:resume.")
                .status(Status::Warning),
            Some(snapshot) => match problems(&snapshot).count() {
                0 => Notification::new("All checks pass.").status(Status::Success),
                1 => Notification::new("1 check needs attention.").status(Status::Warning),
                count => Notification::new(format!("{count} checks need attention.")).status(Status::Warning),
            },
        };
        Ok(ActionResult::notify(toast))
    }
}
