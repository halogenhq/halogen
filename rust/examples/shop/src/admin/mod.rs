pub mod actions;
pub mod clusters;
pub mod components;
pub mod dashboard;
pub mod exports;
pub mod pages;
pub mod plugins;
pub mod relation_managers;
pub mod resources;
pub mod search;
pub mod widgets;

use halogen::assistant::Assistant;
use halogen::auth::{
    AppAuthentication, EmailAuthentication, MultiFactorAuthentication,
    PasskeyAuthentication,
};
use halogen::form::FormDefaults;
use halogen::{Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::models::{
    AccessToken, Conversation, DatabaseNotification, OauthClient, Screen, User,
};
use crate::policies::AdminPolicy;
use crate::translations::ShopTranslations;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

/// The shop's panel at `/admin`, where the team ships the orders and keeps the catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .access_tokens::<AccessToken>()
        .oauth::<OauthClient>()
        .mcp(halogen::ai::Mcp::new().oauth())
        // The team asks about the orders and the catalog in its own words, from every page,
        // once `.env` names a provider.
        .conversations::<Conversation>()
        .screens::<Screen>()
        .assistant(Assistant::new())
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog).icon(Icon::Store),
        ])
        // The team resets a forgotten password, and a new address on the profile changes
        // once its link is opened, since the address is where resets and codes go.
        .password_reset()
        .email_change_verification()
        .profile::<pages::ProfilePage>()
        // A second factor that each member of the team turns on from their profile.
        .multi_factor_authentication(
            MultiFactorAuthentication::new()
                .app(AppAuthentication::new().recoverable())
                .email(EmailAuthentication::new())
                .passkeys(PasskeyAuthentication::new()),
        )
        // Orders are placed and shipped to the minute.
        .form_defaults(FormDefaults::new().without_seconds())
        //#region forms/translatable-fields/panel
        // The store sells in English and Vietnamese, whatever language the team reads.
        .content_locale("en", "English")
        .content_locale("vi", "Vietnamese")
        .translation_driver(ShopTranslations)
        //#endregion forms/translatable-fields/panel
        // The bell keeps what waits for each member of the team, such as a product that
        // runs low.
        .database_notifications::<DatabaseNotification>()
        .dashboard::<dashboard::ShopDashboard>()
        .resource::<resources::OrderResource>()
        .resource::<resources::CustomerResource>()
        .resource::<resources::ProductResource>()
        .resource::<resources::CategoryResource>()
        .resource::<resources::OrderItemResource>()
        .resource::<resources::TagResource>()
        .plugin::<plugins::StockAlerts>()
}
