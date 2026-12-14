// The samples of docs/rust/testing/http-api.md, which no target compiles.

//#region testing/http-api/1
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::ai::Scope;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn a_script_corrects_the_notes_of_the_order_it_read(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = create!(Order::factory() { number: "10263" }).await?;
    let api = app.halogen().api(&staff).scopes([Scope::Read, Scope::Write]);

    let read = api.get::<OrderResource>("10263").await;
    read.assert_ok();
    let etag = read.header("etag").expect("the order's version").to_owned();

    api.patch::<OrderResource>("10263", json!({ "notes": "Leave at the door" }))
        .header("if-match", &etag)
        .await
        .assert_ok();
    assert_eq!(
        Order::find_or_fail(order.id).await?.notes.as_deref(),
        Some("Leave at the door")
    );
    Ok(())
}
//#endregion testing/http-api/1

//#region testing/http-api/2
api.patch::<OrderResource>("10263", json!({ "notes": "Leave at the door" }))
    .await
    .assert_precondition_required();

api.patch::<OrderResource>("10263", json!({ "shipping_country": "" }))
    .header("if-match", &etag)
    .await
    .assert_problem(422, "/shipping_country");

api.patch::<OrderResource>("10263", json!({ "notes": "Leave at the door" }))
    .header("if-match", &etag)
    .await
    .assert_ok();
api.patch::<OrderResource>("10263", json!({ "notes": "Call first" }))
    .header("if-match", &etag)
    .await
    .assert_precondition_failed();
//#endregion testing/http-api/2

//#region testing/http-api/3
let response = api
    .action::<MarkSelectedAsShipped>(json!({
        "selection": { "all": true, "read": "processing", "except": ["10270"] },
    }))
    .await;
response.assert_ok();
assert_eq!(response.json()["records"][0]["outcome"], "succeeded");
//#endregion testing/http-api/3
