//! What a selection of the moderators' sweep may hold, beside the HTTP case `api/moderation-sweep`: the application's
//! code names a comment by its key as it is written, and a sweep leaves out five hundred at most.

use std::collections::BTreeMap;

use app::admin::actions::ApproveSelected;
use app::models::{Comment, CommentStatus, Role, User};
use halogen::action::RecordOutcome;
use halogen::ai::Scope;
use halogen::json::Map;
use halogen::records::{RecordSelection, RunResult, RunTarget};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{draft, forge, pending_comment, staff};

#[laravel::test]
async fn the_application_s_code_names_a_record_by_its_key_as_it_is_written(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Counting to seven").await?;
    let left_out = pending_comment(&post).await?;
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

    Ok(())
}

#[laravel::test]
async fn a_selection_of_every_comment_leaves_out_five_hundred_at_most(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let except: Vec<String> = (1..=501).map(|key| key.to_string()).collect();
    app.halogen()
        .tenant(&forge)
        .api(&moderator)
        .scopes([Scope::Read, Scope::Actions])
        .action::<ApproveSelected>(json!({ "selection": { "all": true, "tab": "pending", "except": except } }))
        .await
        .assert_problem(422, "/selection");
    Ok(())
}
