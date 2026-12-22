//! The newsletter's deliveries, which its provider's script reports through the newsroom's HTTP API on an editor's
//! token. No desk works on them, so the resource has no pages: a report validates by its own rules and the
//! resource's, fills the delivery, and reads back as what the script reads. The HTTP case
//! `api/resource-without-pages.json` holds what both implementations answer.

use app::admin::resources::DeliveryResource;
use app::models::{Delivery, Issue, IssueStatus, Role, User};
use halogen::ai::Scope;
use halogen::json::Value;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{anvil, forge, staff};

#[laravel::test]
async fn the_provider_reports_an_issue_and_then_its_opens(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let issue = create!(Issue::factory() { status: IssueStatus::Sent })
        .recycle(&forge)
        .await?;
    let provider = app
        .halogen()
        .tenant(&forge)
        .api(&editor)
        .scopes([Scope::Read, Scope::Write]);
    let report = |opened: i32| json!({ "issue_id": issue.id, "delivered": 480, "opened": opened, "bounced": 5 });

    let created = provider.post::<DeliveryResource>(report(0)).await;
    created.assert_status(201);
    assert!(created.header("etag").is_none(), "a report has no version to send back");
    assert_eq!(created.json(), report(0));
    let delivery = Delivery::query()
        .filter(Delivery::issue_id.eq(issue.id))
        .first()
        .await?
        .expect("the delivery");
    assert_eq!((delivery.delivered, delivery.bounced), (480, 5));

    // An issue has one delivery, which the provider reports again as it changes.
    provider
        .post::<DeliveryResource>(report(0))
        .await
        .assert_problem(422, "/issue_id");
    provider
        .patch::<DeliveryResource>(delivery.id, report(481))
        .await
        .assert_problem(422, "/opened");
    let opened = provider.patch::<DeliveryResource>(delivery.id, report(212)).await;
    opened.assert_ok();
    assert_eq!(opened.json()["opened"], 212);
    assert_eq!(Delivery::find_or_fail(delivery.id).await?.opened, 212);
    Ok(())
}

#[laravel::test]
async fn a_report_of_the_wrong_shape_is_refused_by_its_member(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let issue = create!(Issue::factory() { status: IssueStatus::Sent })
        .recycle(&forge)
        .await?;
    let refused = app
        .halogen()
        .tenant(&forge)
        .api(&editor)
        .scopes([Scope::Write])
        .post::<DeliveryResource>(json!({ "issue_id": issue.id, "delivered": 480, "opened": 0, "bounced": "five" }))
        .await;
    refused.assert_problem(422, "/bounced");
    refused.assert_dont_see("i32").assert_dont_see("ReportedDelivery");
    Ok(())
}

#[laravel::test]
async fn an_issue_of_the_other_title_takes_no_report_through_this_one(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = staff(Role::Editor).await?;
    let theirs = create!(Issue::factory() { status: IssueStatus::Sent })
        .recycle(&anvil)
        .await?;
    app.halogen()
        .tenant(&forge)
        .api(&editor)
        .scopes([Scope::Write])
        .post::<DeliveryResource>(json!({ "issue_id": theirs.id, "delivered": 60, "opened": 12, "bounced": 0 }))
        .await
        .assert_problem(422, "/issue_id");
    assert!(
        Delivery::query()
            .filter(Delivery::issue_id.eq(theirs.id))
            .first()
            .await?
            .is_none()
    );
    Ok(())
}

#[laravel::test]
async fn a_board_member_reads_the_deliveries_and_reports_none(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let issue = create!(Issue::factory() { status: IssueStatus::Sent })
        .recycle(&forge)
        .await?;
    create!(Delivery {
        issue_id: issue.id,
        delivered: 300,
        opened: 120,
        bounced: 2
    })
    .await?;
    let board = app
        .halogen()
        .tenant(&forge)
        .api(&viewer)
        .scopes([Scope::Read, Scope::Write]);
    let listed = board.index::<DeliveryResource>().await;
    listed.assert_ok();
    assert_eq!(
        listed.json()["data"],
        json!([{ "issue_id": issue.id, "delivered": 300, "opened": 120, "bounced": 2 }])
    );
    board
        .post::<DeliveryResource>(json!({ "issue_id": issue.id, "delivered": 1, "opened": 0, "bounced": 0 }))
        .await
        .assert_problem_status(403);
    Ok(())
}

#[laravel::test]
async fn the_deliveries_have_no_pages(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    for path in [
        "/admin/forge/deliveries",
        "/admin/forge/deliveries/create",
        "/admin/forge/deliveries/1",
    ] {
        app.get(path).acting_as_past_challenge(&editor).await.assert_status(404);
    }
    app.get("/admin/forge/issues")
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok()
        .assert_dont_see(r"forge\/deliveries");
    Ok(())
}

#[laravel::test]
async fn the_application_s_code_reports_a_delivery_as_a_script_does(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let issue = create!(Issue::factory() { status: IssueStatus::Sent })
        .recycle(&forge)
        .await?;
    let report = json!({ "issue_id": issue.id, "delivered": 120, "opened": 30, "bounced": 1 });
    let read = app
        .halogen::<User>()
        .tenant(&forge)
        .scope(async || {
            let panel = halogen::panel::<User>().await?;
            let deliveries = panel.records(&editor, "deliveries").await?;
            let Value::Object(values) = report.clone() else {
                unreachable!("a report is an object")
            };
            let written = deliveries.create(values).await?;
            Ok(deliveries.read(&written.key).await?)
        })
        .await?;
    assert_eq!(Value::Object(read.attributes), report);
    Ok(())
}
