use halogen::ai::AiAccess;
use halogen::api::ApiAccess;
use halogen::form::{Rule, Rules};
use laravel::model::Fill;
use laravel::validation::{self, DatabaseRules, Validate};
use serde::{Deserialize, Serialize};

use crate::models::{Delivery, DeliveryPolicy, Issue, Publication, User};

/// What a script reads of an issue's delivery.
#[derive(Serialize, schemars::JsonSchema)]
pub struct DeliveryStats {
    pub issue_id: i64,
    pub delivered: i32,
    pub opened: i32,
    pub bounced: i32,
}

impl From<&Delivery> for DeliveryStats {
    fn from(delivery: &Delivery) -> Self {
        Self {
            issue_id: delivery.issue_id,
            delivered: delivery.delivered,
            opened: delivery.opened,
            bounced: delivery.bounced,
        }
    }
}

/// What the newsletter's provider reports of an issue, which fills its delivery.
#[derive(Clone, Serialize, Deserialize, halogen::Input, Validate, Fill)]
#[fills(Delivery)]
pub struct ReportedDelivery {
    #[validate(required)]
    pub issue_id: i64,
    #[validate(required, min_value(0))]
    pub delivered: i32,
    #[validate(required, min_value(0), lte(delivered))]
    pub opened: i32,
    #[validate(required, min_value(0))]
    pub bounced: i32,
}

/// The newsletter's deliveries, which its provider's script reports on an editor's token, and the weekly digest and the
/// assistant read. No desk works on them, so the resource has no pages.
#[halogen::resource(
    model = Delivery,
    policy = DeliveryPolicy,
    model_label = "delivery",
    plural_model_label = "deliveries",
    navigation_label = "Deliveries",
    tenant = Publication,
    tenant_ownership_relationship = Delivery::issue,
    representation = DeliveryStats,
    input = ReportedDelivery,
    // Its one writer reports every count afresh, so the last report stands whatever the script read before.
    without_version_check
)]
impl halogen::ResourceHooks for DeliveryResource {
    /// An issue of the request's title, which has one delivery.
    fn rules(_user: &User, delivery: Option<&Delivery>) -> Rules<Delivery> {
        let issue = validation::Rule::exists(Issue::id);
        // No title's key is 0, so a write that no title's request makes reports on no issue.
        let title = halogen::tenancy::key::<Publication>().unwrap_or(0);
        let issue = issue.filter(Issue::publication_id.eq(title));
        let once = validation::Rule::unique(Delivery::issue_id);
        let once = match delivery {
            Some(delivery) => once.ignore(delivery.id),
            None => once,
        };
        let rules: [validation::Rule; 2] = [issue.into(), once.into()];
        Rules::new().field(Delivery::issue_id, rules.map(Rule::from))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
            .create()
            .update()
            .description("How each issue of the newsletter reached its readers, as its provider reports it.")
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}
