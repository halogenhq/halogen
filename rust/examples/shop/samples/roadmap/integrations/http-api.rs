// The samples of docs/rust/integrations/http-api.md, which no target compiles.

//#region integrations/http-api/1
use halogen::Panel;
use halogen::api::Api;
use halogen_react::React;

use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::{AccessToken, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .access_tokens::<AccessToken>()
        .api(Api::new())
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
}
//#endregion integrations/http-api/1

//#region integrations/http-api/3
use halogen::api::ApiAccess;

use crate::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
use crate::admin::relation_managers::ItemsRelationManager;
use crate::models::Order;

impl OrderResource {
    /// The warehouse's script reads the orders, corrects their notes and ships them.
    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
            .update()
            .action::<MarkAsShipped>()
            .bulk_action::<MarkSelectedAsShipped>()
            .relation_manager::<ItemsRelationManager>()
            .without_fields([Order::user_id])
            .description("The customers' orders, which the warehouse ships.")
    }
}
//#endregion integrations/http-api/3

//#region integrations/http-api/6
use halogen::api::ApiAccess;

use crate::api::{ProductFeedItem, PriceUpdate};

impl ProductResource {
    /// The marketplace feed reads its own shape and writes prices alone.
    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
            .update()
            .representation::<ProductFeedItem>()
            .input::<PriceUpdate>()
    }
}
//#endregion integrations/http-api/6

//#region integrations/http-api/7
use halogen::Panel;
use halogen::api::Api;

use crate::admin::resources::{OrderResource, ProductResource};
use crate::models::{AccessToken, User};
use crate::policies::AdminPolicy;

pub fn integrations() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .path("integrations")
        .without_ui()
        .access_tokens::<AccessToken>()
        .api(Api::new())
        .resource::<OrderResource>()
        .resource::<ProductResource>()
}
//#endregion integrations/http-api/7

//#region integrations/http-api/9
app.halogen()
    .api(&staff)
    .scopes([Scope::Read])
    .get::<OrderResource>("10263")
    .await
    .assert_ok();
//#endregion integrations/http-api/9

//#region integrations/http-api/10
use halogen::api::ApiAccess;
use laravel::model::Fill;
use laravel::validation::Validate;
use serde::{Deserialize, Serialize};

use crate::models::{Coupon, CouponPolicy};

/// What a script reads of a coupon.
#[derive(Serialize, schemars::JsonSchema)]
pub struct CouponCode {
    pub code: String,
    pub percent_off: i32,
}

impl From<&Coupon> for CouponCode {
    fn from(coupon: &Coupon) -> Self {
        Self {
            code: coupon.code.clone(),
            percent_off: coupon.percent_off,
        }
    }
}

/// What the marketing platform sends for a coupon, which fills it.
#[derive(Clone, Serialize, Deserialize, halogen::Input, Validate, Fill)]
#[fills(Coupon)]
pub struct IssuedCoupon {
    #[validate(required, max_length(20))]
    pub code: String,
    #[validate(required, min_value(1), max_value(90))]
    pub percent_off: i32,
}

/// Coupons are issued by the marketing platform, and nobody edits one in the panel, so
/// the resource has no pages.
#[halogen::resource(
    model = Coupon,
    policy = CouponPolicy,
    representation = CouponCode,
    input = IssuedCoupon
)]
impl halogen::ResourceHooks for CouponResource {
    fn api() -> ApiAccess<Self> {
        ApiAccess::read().create().update()
    }
}
//#endregion integrations/http-api/10
