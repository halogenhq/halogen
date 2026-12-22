//! The issues that lead with a post or a meetup, on the record's tab: created there with the record's type and key,
//! associated from the issues that haven't gone out, and dissociated, which clears both.

use app::admin::relation_managers::{MeetupIssuesRelationManager, PostIssuesRelationManager};
use app::admin::resources::{MeetupResource, PostResource};
use app::models::{Issue, IssueStatus, Meetup, Post, Role, User};
use halogen::action::{AssociateAction, DissociateAction};
use halogen::testing::prelude::*;
use laravel::model::{MorphType, create};
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{draft, forge, staff};

#[laravel::test]
async fn an_issue_created_on_a_posts_tab_leads_with_the_post(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 1.92 in practice").await?;
    let issues = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<PostResource, PostIssuesRelationManager>(post.id);

    issues
        .store(
            FormData::new()
                .set(Issue::number, 41)
                .set(Issue::subject, "Rust 1.92, a month on"),
        )
        .acting_as_past_challenge(&editor)
        .submitted_from(&issues.page_url())
        .await
        .assert_redirect();
    let issue = Issue::query()
        .filter(Issue::subject.eq("Rust 1.92, a month on"))
        .first()
        .await?
        .expect("the tab creates the issue");
    assert_eq!(
        (issue.lead_type, issue.lead_id),
        (Some(MorphType::of::<Post>()), Some(post.id))
    );
    assert_eq!((issue.publication_id, issue.status), (forge.id, IssueStatus::Draft));
    Ok(())
}

#[laravel::test]
async fn a_meetups_tab_associates_an_unsent_issue_and_dissociates_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let meetup = create!(Meetup::factory() { title: "Wasm night" }).await?;
    let unsent = create!(Issue::factory() { subject: "Wasm, beyond the browser" })
        .recycle(&forge)
        .await?;
    let sent = create!(Issue::factory() { subject: "Wasm, last week", status: IssueStatus::Sent })
        .recycle(&forge)
        .await?;
    let issues = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<MeetupResource, MeetupIssuesRelationManager>(meetup.id);

    // A sent issue keeps the lead it went out with, so Associate offers the draft alone.
    let options = issues
        .linkable::<AssociateAction>("Wasm")
        .acting_as_past_challenge(&editor)
        .await
        .json();
    let offered: Vec<&Value> = options
        .as_array()
        .expect("options")
        .iter()
        .map(|option| &option["value"])
        .collect();
    assert_eq!(offered, [&Value::from(unsent.id.to_string())]);
    issues
        .link::<AssociateAction>([sent.id])
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(422);

    issues
        .link::<AssociateAction>([unsent.id])
        .acting_as_past_challenge(&editor)
        .submitted_from(&issues.page_url())
        .await
        .assert_redirect();
    let linked = Issue::find_or_fail(unsent.id).await?;
    assert_eq!(
        (linked.lead_type, linked.lead_id),
        (Some(MorphType::of::<Meetup>()), Some(meetup.id))
    );

    issues
        .call_action::<DissociateAction>(unsent.id, ())
        .acting_as_past_challenge(&editor)
        .submitted_from(&issues.page_url())
        .await
        .assert_redirect();
    let unlinked = Issue::find_or_fail(unsent.id).await?;
    assert_eq!((unlinked.lead_type, unlinked.lead_id), (None, None));
    Ok(())
}

#[laravel::test]
async fn a_sent_issue_keeps_the_meetup_it_led_with(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let meetup = create!(Meetup::factory() { title: "Wasm night" }).await?;
    let sent = create!(Issue::factory() {
        subject: "Wasm, last week",
        status: IssueStatus::Sent,
        lead_type: Some(MorphType::of::<Meetup>()),
        lead_id: Some(meetup.id),
    })
    .recycle(&forge)
    .await?;
    let issues = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<MeetupResource, MeetupIssuesRelationManager>(meetup.id);

    let page = issues.page().acting_as_past_challenge(&editor).await.assert_halogen();
    let actions = page
        .prop(&format!("{}.recordActions.{}", issues.prop(), sent.id))
        .expect("the sent issue's row");
    assert!(actions.get("edit").is_some(), "{actions}");
    assert!(actions.get("dissociate").is_none(), "{actions}");

    issues
        .call_action::<DissociateAction>(sent.id, ())
        .acting_as_past_challenge(&editor)
        .submitted_from(&issues.page_url())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_action_halted();
    assert_eq!(Issue::find_or_fail(sent.id).await?.lead_id, Some(meetup.id));
    Ok(())
}

#[laravel::test]
async fn only_an_editor_links_an_issue_to_a_meetup(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    // A moderator organises the meetup, so its tab shows, but the editors compose the newsletter.
    let moderator = staff(Role::Moderator).await?;
    let meetup = create!(Meetup::factory() { title: "Wasm night" }).await?;
    let unsent = create!(Issue::factory() { subject: "Wasm, beyond the browser" })
        .recycle(&forge)
        .await?;
    let issues = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<MeetupResource, MeetupIssuesRelationManager>(meetup.id);

    let page = issues
        .page()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    let header = page
        .prop(&format!("{}.resource.table.headerActions", issues.prop()))
        .and_then(Value::as_array)
        .expect("header actions");
    assert!(header.iter().all(|action| action["name"] != "create"), "{header:?}");
    issues
        .link::<AssociateAction>([unsent.id])
        .acting_as_past_challenge(&moderator)
        .submitted_from(&issues.page_url())
        .await
        .assert_redirect();
    assert_eq!(Issue::find_or_fail(unsent.id).await?.lead_type, None);
    Ok(())
}
