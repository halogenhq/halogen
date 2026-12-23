//! The moderators' hourly sweep through the newsroom's HTTP API: Chi Vo's script approves the
//! pending comments, all but the ones it flags, in one call with her personal access token, and hears
//! what it did with each.

use std::collections::BTreeMap;

use app::admin::actions::ApproveSelected;
use app::admin::resources::CommentResource;
use app::models::{Comment, CommentStatus, Role, User};
use halogen::action::RecordOutcome;
use halogen::ai::{Scope, Tool};
use halogen::json::Map;
use halogen::records::{RecordSelection, RunResult, RunTarget};
use halogen::testing::prelude::*;
use laravel::http::Method;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{draft, forge, pending_comment, staff};

#[laravel::test]
async fn the_sweep_approves_every_pending_comment_but_the_flagged_ones(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 1.92 lands").await?;
    let mut pending = Vec::new();
    for _ in 0..4 {
        pending.push(pending_comment(&post).await?);
    }
    let spam = create!(Comment::factory() { post: &post, status: CommentStatus::Spam }).await?;
    let (flagged, trusted) = pending.split_at(2);

    let response = app
        .halogen()
        .tenant(&forge)
        .api(&moderator)
        .scopes([Scope::Read, Scope::Actions])
        .action::<ApproveSelected>(json!({
            "selection": {
                "all": true,
                "read": "pending",
                "except": [flagged[0].id.to_string(), flagged[1].id.to_string()],
            },
        }))
        .await;
    response.assert_ok();
    let records = response.json()["records"].clone();
    let mut outcomes: Vec<(String, String)> = records
        .as_array()
        .expect("one outcome per comment")
        .iter()
        .map(|record| {
            (
                record["key"].as_str().unwrap_or_default().to_owned(),
                record["outcome"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    outcomes.sort();
    let mut expected: Vec<(String, String)> = trusted
        .iter()
        .map(|comment| (comment.id.to_string(), "succeeded".to_owned()))
        .collect();
    expected.sort();
    assert_eq!(outcomes, expected);
    for comment in trusted {
        assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Approved);
    }
    for comment in flagged {
        assert_eq!(Comment::find_or_fail(comment.id).await?.status, CommentStatus::Pending);
    }
    assert_eq!(Comment::find_or_fail(spam.id).await?.status, CommentStatus::Spam);
    Ok(())
}

#[laravel::test]
async fn the_sweep_hears_which_part_of_its_selection_the_queue_doesn_t_take(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let api = app
        .halogen()
        .tenant(&forge)
        .api(&moderator)
        .scopes([Scope::Read, Scope::Actions]);

    // The queue keeps its pending comments under a tab, `read`, not a filter.
    api.action::<ApproveSelected>(json!({ "selection": { "all": true, "filters": { "status": "pending" } } }))
        .await
        .assert_problem(422, "/selection/filters/status");
    api.action::<ApproveSelected>(json!({ "selection": { "all": true, "read": "trash" } }))
        .await
        .assert_problem(422, "/selection/read");
    api.action::<ApproveSelected>(json!({ "selection": { "keys": ["1"] }, "input": "yes" }))
        .await
        .assert_problem(422, "/input");
    Ok(())
}

#[laravel::test]
async fn a_selection_runs_on_a_record_once_by_the_key_as_it_is_written(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Counting to seven").await?;
    let key = pending_comment(&post).await?.id.to_string();
    let left_out = pending_comment(&post).await?;
    let api = app
        .halogen()
        .tenant(&forge)
        .api(&moderator)
        .scopes([Scope::Read, Scope::Actions]);

    let answer = api
        .action::<ApproveSelected>(json!({
            "selection": { "keys": [format!("+{key}"), format!("0{}", left_out.id), &key] },
        }))
        .await;
    answer.assert_ok();
    let records = answer.json()["records"].clone();
    for (at, outcome) in ["rejected", "rejected", "succeeded"].into_iter().enumerate() {
        assert_eq!(records[at]["outcome"], outcome, "{records}");
    }
    assert_eq!(Comment::find_or_fail(left_out.id).await?.status, CommentStatus::Pending);

    // The application's code sends a space that the HTTP API trims.
    let other = pending_comment(&post).await?.id.to_string();
    let spaced = format!(" {}", left_out.id);
    let outcome = app
        .halogen::<User>()
        .tenant(&forge)
        .scope(async || {
            let panel = halogen::panel::<User>().await?;
            let comments = panel.records(&moderator, "comments").await?;
            let target = RunTarget::Records {
                selection: RecordSelection::Keys(vec![spaced.clone(), other.clone()]),
                versions: BTreeMap::new(),
            };
            match comments.run("approve-selected", target, Map::new()).await? {
                RunResult::Outcome(outcome) => Ok(outcome),
                ran => unreachable!("{ran:?}"),
            }
        })
        .await?;
    assert_eq!(outcome.outcome(&spaced), Some(&RecordOutcome::Rejected(None)));
    assert_eq!(outcome.outcome(&other), Some(&RecordOutcome::Succeeded));
    assert_eq!(Comment::find_or_fail(left_out.id).await?.status, CommentStatus::Pending);

    let except: Vec<String> = (1..=501).map(|key| key.to_string()).collect();
    api.action::<ApproveSelected>(json!({ "selection": { "all": true, "read": "pending", "except": except } }))
        .await
        .assert_problem(422, "/selection");
    Ok(())
}

#[laravel::test]
async fn the_queue_the_script_and_the_agent_count_pending_comments_on_one_post(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Borrowing a slice").await?;
    let other = draft(&writer, "Moving a vector").await?;
    pending_comment(&post).await?;
    pending_comment(&post).await?;
    pending_comment(&other).await?;
    create!(Comment::factory() { post: &post, status: CommentStatus::Spam }).await?;

    let expected = json!({"body": {"count": 2}});
    let panel = app.halogen().tenant(&forge);
    panel
        .clone()
        .query([("tab", "pending")])
        .filter_relationship(Comment::post, post.id)
        .index::<CommentResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok()
        .assert_halogen()
        .reload_only(&["allSummaries"])
        .await
        .equals("allSummaries", &expected);

    let api = panel
        .api(&moderator)
        .request(
            Method::GET,
            &format!("/comments?read=pending&filter%5Bpost%5D={}&summaries=true", post.id),
        )
        .await;
    assert_eq!(api.assert_ok().json()["summaries"]["all"], expected);
    let listed = panel
        .mcp(&moderator)
        .scopes([Scope::Read])
        .tool(
            Tool::ListRecords,
            json!({"resource":"comments", "read":"pending", "filters":{"post":post.id}, "summaries":true}),
        )
        .await;
    assert_eq!(listed.assert_ok().structured()["summaries"]["all"], expected);
    Ok(())
}
