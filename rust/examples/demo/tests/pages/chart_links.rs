//! The lists that a chart's own numbers lead to, for those who may open them.

use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::widgets::{ChartWidget, Context, Dataset, ListUrl, Widget, Widgets};
use halogen::{Dashboard, Panel, PanelId, PanelPage, any_user};
use halogen_react::React;
use laravel::testing::prelude::*;

use app::models::{Role, Subscriber, SubscriberPolicy, User};

use crate::support::staff;

#[halogen::resource(model = Subscriber, policy = SubscriberPolicy, without_tenant_scope, user = User, slug = "readers")]
impl halogen::ResourceHooks for ReaderResource {
    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table.columns((TextColumn::new(Subscriber::email),))
    }
}

#[derive(Widget)]
struct ReadersPerEdition;

impl Widget for ReadersPerEdition {
    type User = User;
    type Filters = ();
    type Content = ChartWidget;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<ChartWidget> {
        let readers = ListUrl::<ReaderResource>::new().filter(Subscriber::locale, "en");
        Ok(ChartWidget::bar()
            .labels(["English", "Print"])
            .dataset(Dataset::new("Readers", [4.0, 9.0]).urls([Some(readers), None]))
            .dataset(Dataset::new("Target", [5.0, 5.0])))
    }
}

struct Home;

impl PanelPage for Home {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for Home {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<ReadersPerEdition>()
    }
}

struct Editions;

impl PanelId for Editions {
    const ID: &'static str = "editions";
}

fn with_editions() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Editions>()
                    .path("editions")
                    .renderer::<React>()
                    .dashboard::<Home>()
                    .resource::<ReaderResource>(),
            );
        })
        .create()
}

#[laravel::test(app = with_editions)]
async fn a_charts_values_lead_to_the_lists_that_the_user_may_open(app: Application) -> laravel::Result<()> {
    let list = "http://localhost/editions/readers?filter%5Blocale%5D=en";
    for (role, urls) in [
        (Role::Moderator, vec![Some(list.to_owned()), None]),
        (Role::Author, vec![]),
    ] {
        let chart = app
            .get("/editions")
            .acting_as(&staff(role).await?)
            .await
            .assert_halogen()
            .widget_data::<ReadersPerEdition>()
            .await;
        assert_eq!(chart.datasets[0].urls, urls, "{role:?}");
        assert_eq!(chart.datasets[1].urls, vec![]);
    }
    Ok(())
}
