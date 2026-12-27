//! The cases of a panel's own home, `conformance/http/home`, which every language's Shop answers the
//! same, on panels of its own beside Shop's.

use std::path::Path;
use std::process::ExitCode;

use app::admin::resources::{CategoryResource, TagResource};
use app::models::{Role, User};
use app::policies::{AdminPolicy, ReportPolicy};
use halogen::form::Form;
use halogen::testing::HttpCases;
use halogen::{NavigationItem, Panel, PanelId, PolicyAbility};
use halogen_react::React;

struct Empty;

impl PanelId for Empty {
    const ID: &'static str = "empty";
}

struct Floor;

impl PanelId for Floor {
    const ID: &'static str = "floor";
}

struct Office;

impl PanelId for Office {
    const ID: &'static str = "office";
}

struct Catalog;

impl PanelId for Catalog {
    const ID: &'static str = "catalog";
}

struct Labels;

impl PanelId for Labels {
    const ID: &'static str = "labels";
}

struct Counter;

impl PanelId for Counter {
    const ID: &'static str = "counter";
}

struct Safe;

impl PanelId for Safe {
    const ID: &'static str = "safe";
}

#[halogen::page(user = User, policy = AdminPolicy::view_panel)]
impl halogen::Page for StocktakingPage {
    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

#[halogen::page(user = User, policy = ReportPolicy::view_revenue)]
impl halogen::Page for PayrollPage {
    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

fn panel<I: PanelId>() -> Panel<User, I> {
    Panel::new(AdminPolicy::view_panel)
        .id::<I>()
        .path(format!("/{}", I::ID))
        .renderer::<React>()
        .authorize_with(may_create_unlisted_tags)
}

// The staff may create a category and a tag, and list the categories alone.
async fn may_create_unlisted_tags(
    user: &User,
    ability: PolicyAbility,
) -> laravel::Result<Option<bool>> {
    if matches!(user.role, Role::Admin) {
        return Ok(None);
    }
    Ok(match ability.name().as_str() {
        "TagPolicy::view_any" => Some(false),
        "TagPolicy::create" | "CategoryPolicy::create" => Some(true),
        _ => None,
    })
}

fn main() -> ExitCode {
    HttpCases::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/http"),
    )
    .only("home")
    .acting_as_first(User::role)
    .run(|| {
        app::testing::configure(app::configure()).with_providers(|providers| {
            providers.add(panel::<Empty>().profile::<StocktakingPage>());
            providers.add(panel::<Floor>().page::<StocktakingPage>());
            providers.add(panel::<Office>().page::<PayrollPage>());
            providers.add(
                panel::<Catalog>()
                    .resource::<CategoryResource>()
                    .resource::<TagResource>(),
            );
            providers.add(panel::<Labels>().resource::<TagResource>());
            providers.add(
                panel::<Counter>()
                    .resource::<CategoryResource>()
                    .resource::<TagResource>()
                    .navigation_with(|menu, _| {
                        menu.items([NavigationItem::resource::<CategoryResource>()])
                    }),
            );
            providers.add(
                Panel::new(ReportPolicy::view_revenue)
                    .id::<Safe>()
                    .path("/safe")
                    .renderer::<React>(),
            );
        })
    })
}
