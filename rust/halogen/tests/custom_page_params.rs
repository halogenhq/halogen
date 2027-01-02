//! Custom pages with a parameter in their address: each part of a page reads the value under the page's own policy, a
//! value that doesn't parse is a 404, and the boot refuses an address that a page can't have.

use std::sync::Mutex;

use halogen::action::{PageAction, PageActions};
use halogen::cluster::ClusterInfo;
use halogen::custom::{CustomPage, PageHandler, PageHandlers, param};
use halogen::form::FileUpload;
use halogen::testing::prelude::*;
use halogen::{
    Action, ActionDefinition, ActionResult, AssetModule, Cluster, CustomElements, Icon, Input, Panel, PanelPage,
    any_user,
};
use laravel::auth::Access;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User, WRITER, boot_report};

/// The lots that runs of [`Seal`] sealed.
static SEALED: Mutex<Vec<i64>> = Mutex::new(Vec::new());

struct LotsPage;

impl PanelPage for LotsPage {
    type User = User;
    const SLUG: &'static str = "lots";

    fn title() -> halogen::i18n::Label {
        "Lots".into()
    }
}

impl CustomPage for LotsPage {
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Board";

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}

/// Nobody opens lot 9, and the writer opens lot 1 alone.
struct LotPage;

impl PanelPage for LotPage {
    type User = User;
    const SLUG: &'static str = "lots/{lot}";

    fn title() -> halogen::i18n::Label {
        "Lot".into()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LotProps {
    lot: i64,
    weigh_url: String,
    next_url: String,
}

impl CustomPage for LotPage {
    type Props = LotProps;
    type Query = ();

    const COMPONENT: &'static str = "Board";

    async fn authorize(user: &User) -> laravel::Result<Access> {
        let lot = param::<i64>("lot")?;
        Ok(if lot != 9 && (user.is_editor || lot == 1) {
            Access::allow()
        } else {
            Access::deny("The lot is closed.")
        })
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<LotProps> {
        let lot = param::<i64>("lot")?;
        Ok(LotProps {
            lot,
            weigh_url: Weigh::url()?,
            next_url: Self::url_to([("lot", lot + 1)])?,
        })
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<Seal>()
    }

    fn handlers(handlers: PageHandlers<Self>) -> PageHandlers<Self> {
        handlers.add::<Weigh>()
    }
}

#[laravel::input]
#[validate(authenticated)]
struct WeighInput {
    #[validate(required)]
    grams: i64,
}

struct Weigh;

impl PageHandler<LotPage> for Weigh {
    const NAME: &'static str = "weigh";
    type Input = WeighInput;
    type Output = Value;

    async fn handle(_user: &User, input: WeighInput) -> laravel::Result<Value> {
        Ok(json!({ "lot": param::<i64>("lot")?, "grams": input.grams }))
    }
}

#[derive(Action)]
struct Seal;

impl PageAction<LotPage> for Seal {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Seal")
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        SEALED.lock().unwrap().push(param("lot")?);
        Ok(ActionResult::success("Sealed."))
    }
}

fn base() -> Panel<User> {
    Panel::new(any_user::<User>).renderer::<Fixture>().asset_module(
        AssetModule::embedded(
            CustomElements,
            "elements",
            laravel::embed!("tests/support/elements"),
            "elements.js",
        )
        .pages(["Board"]),
    )
}

fn create() -> Application {
    support::create(base().custom_page::<LotsPage>().custom_page::<LotPage>())
}

#[laravel::test(app = create)]
async fn a_page_reads_the_value_in_its_address(app: Application) {
    app.get("/admin/lots/7")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("props.lot", 7)
        .equals("props.weighUrl", "http://localhost/admin/lots/7/weigh")
        .equals("props.nextUrl", "http://localhost/admin/lots/8")
        .equals(
            "breadcrumbs",
            json!([{ "title": "Lots", "url": "/admin/lots" }, { "title": "Lot" }]),
        )
        .equals("panel.navigation.0.items.0.activePattern", "/admin/lots*")
        .missing("panel.navigation.0.items.1");

    app.post("/admin/lots/7/weigh")
        .json(json!({ "grams": 30 }))
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_json(json!({ "lot": 7, "grams": 30 }));
    app.post("/admin/lots/7/actions/seal")
        .json(json!({}))
        .acting_as(&EDITOR)
        .await
        .assert_redirect_to("/admin/lots/7");
    assert!(SEALED.lock().unwrap().contains(&7));
}

#[laravel::test(app = create)]
async fn each_address_answers_to_the_pages_own_policy(app: Application) {
    app.get("/admin/lots/1").acting_as(&WRITER).await.assert_ok();
    for (user, lot) in [(&EDITOR, 9), (&WRITER, 5)] {
        app.get(format!("/admin/lots/{lot}"))
            .acting_as(user)
            .await
            .assert_forbidden();
        app.post(format!("/admin/lots/{lot}/weigh"))
            .json(json!({ "grams": 30 }))
            .acting_as(user)
            .await
            .assert_forbidden();
        app.post(format!("/admin/lots/{lot}/actions/seal"))
            .json(json!({}))
            .acting_as(user)
            .await
            .assert_forbidden();
    }
    for lot in ["seven", "1.5", "null"] {
        app.get(format!("/admin/lots/{lot}"))
            .acting_as(&EDITOR)
            .await
            .assert_not_found();
        app.post(format!("/admin/lots/{lot}/weigh"))
            .json(json!({ "grams": 30 }))
            .acting_as(&EDITOR)
            .await
            .assert_not_found();
        app.post(format!("/admin/lots/{lot}/actions/seal"))
            .json(json!({}))
            .acting_as(&EDITOR)
            .await
            .assert_not_found();
    }
    let sealed = SEALED.lock().unwrap();
    assert!(!sealed.contains(&9) && !sealed.contains(&5), "{sealed:?}");
}

struct Warehouse;

impl Cluster for Warehouse {
    const SLUG: &'static str = "warehouse";

    fn title() -> halogen::i18n::Label {
        "Warehouse".into()
    }
}

fn create_clustered() -> Application {
    let warehouse = ClusterInfo::of::<Warehouse>();
    support::create(
        base()
            .custom_page_with::<LotsPage>(|page| page.cluster(warehouse))
            .custom_page_with::<LotPage>(|page| page.cluster(warehouse)),
    )
}

#[laravel::test(app = create_clustered)]
async fn a_page_with_a_parameter_keeps_to_its_cluster(app: Application) {
    app.get("/admin/warehouse/lots/7")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("props.nextUrl", "http://localhost/admin/warehouse/lots/8")
        .equals(
            "breadcrumbs",
            json!([
                { "title": "Warehouse", "url": "/admin/warehouse" },
                { "title": "Lots", "url": "/admin/warehouse/lots" },
                { "title": "Lot" },
            ]),
        )
        .equals("subNavigation.0.isActive", true)
        .missing("subNavigation.1");
}

/// A page with what an address with a parameter can't carry.
struct LabelPage;

impl PanelPage for LabelPage {
    type User = User;
    const SLUG: &'static str = "labels/{label}";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::Tag);

    fn title() -> halogen::i18n::Label {
        "Label".into()
    }
}

impl CustomPage for LabelPage {
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Board";

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<Photograph>()
    }
}

#[derive(Input, Serialize, Deserialize)]
struct PhotographInput {
    photo: String,
}

#[derive(Action)]
struct Photograph;

impl PageAction<LabelPage> for Photograph {
    type Input = PhotographInput;

    fn definition(definition: ActionDefinition<(), PhotographInput>) -> ActionDefinition<(), PhotographInput> {
        definition
            .label("Photograph")
            .schema((FileUpload::new(PhotographInput::photo).label("Photo"),))
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &User, _input: PhotographInput) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[test]
fn the_boot_refuses_an_address_that_a_page_cant_have() {
    let at = |slug: &'static str| base().custom_page_with::<LotPage>(move |page| page.slug(slug));
    for (slug, problem) in [
        ("{lot}", "starts with a parameter"),
        ("uploads/{lot}", "one of the panel's own paths"),
        ("lots/{lot}/{lot}", "twice"),
        ("lots/{tenant}", "the panel's own paths take"),
    ] {
        let report = boot_report(&at(slug));
        assert!(report.contains(problem), "{slug}: {report}");
    }
    let shared = boot_report(
        &at("lots/{lot}/log")
            .custom_page_with::<LabelPage>(|page| page.slug("lots/new/{label}"))
            .custom_page::<LotsPage>(),
    );
    assert!(shared.contains("answer one address"), "{shared}");
    assert!(shared.contains("an item in the sidebar has no value for"), "{shared}");
    assert!(shared.contains("uploads files in its modal"), "{shared}");
}
