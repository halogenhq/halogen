// The samples of docs/rust/integrations/assistant.md, which no target compiles.

//#region integrations/assistant/1
use halogen::Panel;
use halogen::assistant::Assistant;
use halogen_react::React;

use crate::admin::resources::{OrderResource, ProductResource};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<OrderResource>()
        .resource::<ProductResource>()
        .assistant(Assistant::new())
}
//#endregion integrations/assistant/1

//#region integrations/assistant/3
use std::time::Duration;

use halogen::assistant::Assistant;
use laravel::rate_limit::Limit;

Panel::new(AdminPolicy::view_panel).assistant(
    Assistant::new()
        .rate_limit(Limit::per_minute(10))
        .daily_token_budget(200_000)
        .retention(Duration::from_secs(90 * 24 * 60 * 60)),
)
//#endregion integrations/assistant/3

//#region integrations/assistant/4
let assistant = fake_assistant()
    .reply_with_tool_call(
        "list-records",
        json!({ "resource": "orders", "read": "pending" }),
    )
    .then_text("There are 12 pending orders.");
//#endregion integrations/assistant/4
