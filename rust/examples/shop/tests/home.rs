//! The cases of a panel's own home, `conformance/http/home`, which every language's Shop answers the
//! same, on two panels beside Shop's: one that registers no resource, and the catalog's, whose tags
//! only an admin may list.

use std::path::Path;
use std::process::ExitCode;

use app::admin::resources::{CategoryResource, TagResource};
use app::models::{Role, User};
use app::policies::AdminPolicy;
use halogen::testing::HttpCases;
use halogen::{Panel, PanelId, PolicyAbility};
use halogen_react::React;

struct Empty;

impl PanelId for Empty {
    const ID: &'static str = "empty";
}

struct Catalog;

impl PanelId for Catalog {
    const ID: &'static str = "catalog";
}

fn empty() -> Panel<User, Empty> {
    Panel::new(AdminPolicy::view_panel)
        .id::<Empty>()
        .path("/empty")
        .renderer::<React>()
}

fn catalog() -> Panel<User, Catalog> {
    Panel::new(AdminPolicy::view_panel)
        .id::<Catalog>()
        .path("/catalog")
        .renderer::<React>()
        .resource::<CategoryResource>()
        .resource::<TagResource>()
        .authorize_with(keeps_tags_for_admins)
}

async fn keeps_tags_for_admins(
    user: &User,
    ability: PolicyAbility,
) -> laravel::Result<Option<bool>> {
    let is_refused =
        ability.name() == "TagPolicy::view_any" && !matches!(user.role, Role::Admin);
    Ok(is_refused.then_some(false))
}

fn main() -> ExitCode {
    HttpCases::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/http"),
    )
    .only("home")
    .acting_as_first(User::role)
    .run(|| {
        app::testing::configure(app::configure()).with_providers(|providers| {
            providers.add(empty());
            providers.add(catalog());
        })
    })
}
