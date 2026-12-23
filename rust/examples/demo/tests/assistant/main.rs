//! The newsroom's assistant, which the staff ask about the magazine in their own words, over a fake
//! provider that the tests script: the run of an answer, which goes on without the request that started
//! it and stops from another; the writes that it proposes and the staff approve, once, as they were
//! frozen; and its guards: another user's conversations, an admin who acts as someone else, another
//! title, a request from another site, its limits and its traces.

#[path = "../support/mod.rs"]
mod support;

mod approvals;
mod guards;
mod inputs;
mod run;
mod undo;

use app::models::{Post, User};
use halogen::ai::{Scope, Tool};
use halogen::testing::prelude::*;
use laravel::Application;
use serde_json::{Value, json};

/// The version of `post` that get-record gives `user`, which an update and a versioned action carry.
async fn version(app: &Application, user: &User, post: &Post) -> Value {
    let read = app
        .halogen()
        .tenant(&support::forge().await.expect("The Forge"))
        .mcp(user)
        .scopes([Scope::Read])
        .tool(Tool::GetRecord, json!({ "resource": "posts", "key": post.id }))
        .await;
    read.assert_ok();
    read.structured()["version"].clone()
}
