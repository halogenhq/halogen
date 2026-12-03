use std::future::Future;

use halogen::Icon;
use halogen::custom::CustomPage;
use laravel::auth::{Ability, Access};
use serde::Serialize;

use crate::models::{Post, User};
use crate::policies::AdminPolicy;

/// What the `Reports` page component receives as `props`, which `cargo test` exports to
/// `resources/js/halogen/reports.gen.ts`.
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/reports.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct ReportsProps {
    #[ts(type = "number")]
    pub published: u64,
    #[ts(type = "number")]
    pub drafts: u64,
}

/// The posts by status, on a page that the `Reports` component of the demo's asset module renders
/// inside the panel's layout.
pub struct ReportsPage;

impl CustomPage for ReportsPage {
    type User = User;
    type Props = ReportsProps;

    const COMPONENT: &'static str = "Reports";
    const SLUG: &'static str = "reports";
    const TITLE: &'static str = "Reports";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::ChartColumn);
    const NAVIGATION_GROUP: Option<&'static str> = Some("Content");

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(AdminPolicy::view_panel, Some(user), ())
    }

    async fn props(_user: &User) -> laravel::Result<ReportsProps> {
        let published = Post::query().filter(Post::published.eq(true)).count().await?;
        let drafts = Post::query().filter(Post::published.eq(false)).count().await?;
        Ok(ReportsProps { published, drafts })
    }
}
