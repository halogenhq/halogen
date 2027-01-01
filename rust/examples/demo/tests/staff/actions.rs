//! The API token in the Security tab's "API access" section, which only admins get: an admin
//! regenerates it beside its field before a departing writer's token stops working, and copies it for
//! a new colleague. The fee statement that an admin
//! downloads for a freelance writer.

use std::sync::Mutex;

use app::admin::actions::{DownloadAllFeeStatements, DownloadFeeStatement, DownloadFeeStatements, RegenerateApiToken};
use app::admin::resources::StaffResource;
use app::models::{DatabaseNotification, Post, Role, User};
use halogen::events::MASKED;
use halogen::testing::prelude::*;
use halogen::testing::{ActivityEvent, AssertableHalogenPage};
use halogen::{Notification, Status};
use laravel::model::create;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{cache, notification, queue, storage};
use serde_json::Value;

use crate::support::{forge, staff};

/// The "API access" section of the Security tab, as the page gives it.
fn api_access_section(page: &AssertableHalogenPage) -> Option<Value> {
    page.prop("resource.form.components.0.children.1.children")
        .and_then(Value::as_array)
        .and_then(|components| components.iter().find(|component| component["heading"] == "API access"))
        .cloned()
}

/// The API token's field in the "API access" section, as the page gives it.
fn api_token_field(page: &AssertableHalogenPage) -> Option<Value> {
    api_access_section(page)?["children"]
        .as_array()?
        .iter()
        .find(|component| component["name"] == "api_token")
        .cloned()
}

#[laravel::test]
async fn an_admin_regenerates_a_staff_members_api_token_in_the_form(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let leaving =
        create!(User::factory().has(User::publications, &forge).contributor() { api_token: "tok_old" }).await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<StaffResource>(leaving.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen();
    page.missing("record.api_token")
        .equals("formActions.regenerate-api-token", json!({}));
    let field = api_token_field(&page).expect("the API token's field");
    assert_eq!(field["suffixActions"][0]["name"], "regenerate-api-token");
    assert_eq!(field["suffixActions"][0]["requiresConfirmation"], true);
    assert_eq!(
        field["suffixActions"][1]["transform"],
        json!({ "type": "copy", "field": "api_token" }),
        "the browser copies the token alone"
    );

    let response = app
        .halogen()
        .tenant(&forge)
        .call_form_action::<StaffResource, RegenerateApiToken>(FormData::new().set(User::api_token, "tok_old"))
        .record(leaving.id)
        .acting_as_past_challenge(&admin)
        .await;
    response.assert_ok();
    let token = response.patch().state["api_token"]
        .as_str()
        .expect("a new token")
        .to_owned();
    assert_ne!(token, "tok_old");
    assert_eq!(token.len(), 40);
    assert_eq!(
        User::find_or_fail(leaving.id).await?.api_token.as_deref(),
        Some("tok_old"),
        "the action changes the form, and the save writes it"
    );

    app.halogen()
        .tenant(&forge)
        .update::<StaffResource>(
            leaving.id,
            FormData::new()
                .set(User::name, &leaving.name)
                .set(User::email, &leaving.email)
                .set(User::role, leaving.role)
                .set(User::api_token, token.as_str()),
        )
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    assert_eq!(User::find_or_fail(leaving.id).await?.api_token, Some(token));
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<StaffResource>(&leaving.id, |entry| {
            entry.event == ActivityEvent::Updated
                && entry
                    .changes
                    .iter()
                    .any(|change| change.field == "api_token" && change.old == MASKED && change.new == MASKED)
        })
        .await;
    Ok(())
}

#[laravel::test]
async fn only_admins_see_and_regenerate_api_tokens(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = create!(User::factory().has(User::publications, &forge).author() { api_token: "tok_kept" }).await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<StaffResource>(writer.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    page.missing("record.api_token")
        .missing("formActions.regenerate-api-token");
    assert!(
        api_access_section(&page).is_none(),
        "the section is the admins', with its field"
    );

    app.halogen()
        .tenant(&forge)
        .call_form_action::<StaffResource, RegenerateApiToken>(FormData::new())
        .record(writer.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();

    // A forged token in an editor's save is no field of theirs: the section that holds it is the
    // admins', so the token is neither validated, as short as it is, nor written.
    app.halogen()
        .tenant(&forge)
        .update_raw::<StaffResource>(
            writer.id,
            json!({
                "name": writer.name,
                "email": writer.email,
                "role": "author",
                "api_token": "tok_forged",
            }),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert_eq!(
        User::find_or_fail(writer.id).await?.api_token.as_deref(),
        Some("tok_kept")
    );
    Ok(())
}

#[laravel::test]
async fn an_admin_downloads_a_writers_fee_statement_through_a_one_time_link(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let writer = create!(User::factory().has(User::publications, &forge).contributor() { name: "Freelancer" }).await?;
    create!(Post::factory() { user: &writer, title: "Ownership, explained", fee: 1_500_000 })
        .recycle(&forge)
        .await?;
    create!(Post::factory() { user: &writer, title: "Lifetimes, \"simply\"", fee: 500_000 })
        .recycle(&forge)
        .await?;
    create!(Post::factory() { user: &writer, title: "Unpaid" })
        .recycle(&forge)
        .await?;

    // The run checks the action, then sends the browser to the link, which the page stays under.
    let started = app
        .halogen()
        .tenant(&forge)
        .call_action::<StaffResource, DownloadFeeStatement>(writer.id, ())
        .acting_as_past_challenge(&admin)
        .header("x-inertia", "true")
        .await;
    started.assert_status(409);
    let link = started.header("x-inertia-location").expect("the link").to_owned();
    assert!(
        link.contains("/admin/forge/staff/action-downloads/") && link.contains("signature="),
        "{link}"
    );
    let token = link
        .split(['/', '?'])
        .find(|part| part.len() == 26)
        .expect("the link's token");
    let kept: String = cache::get(&format!("halogen.actions.download:{token}"))
        .await?
        .expect("the run that waits");
    assert!(!kept.contains("fee-statement"), "{kept}");

    app.get(link.as_str())
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    let file = app.get(link.as_str()).acting_as_past_challenge(&admin).await;
    file.assert_ok().assert_download("Freelancer fee statement.csv");
    let lines: Vec<String> = file.text().lines().map(str::to_owned).collect();
    assert_eq!(lines[0], "Title,Published at,Fee (VND)");
    let mut rows = lines[1..].to_vec();
    rows.sort();
    assert_eq!(
        rows,
        [
            "\"Lifetimes, \"\"simply\"\"\",,500000",
            "\"Ownership, explained\",,1500000",
        ]
    );
    app.get(link.as_str())
        .acting_as_past_challenge(&admin)
        .await
        .assert_not_found();

    // Only admins see the fees, so the row offers the statement to no one else.
    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .assert_record_action_hidden::<DownloadFeeStatement>(writer.id);
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, DownloadFeeStatement>(writer.id, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn an_admin_downloads_the_fee_statements_of_the_selected_writers_in_one_file(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let ann = create!(User::factory().has(User::publications, &forge).contributor() { name: "Ann" }).await?;
    let ben = create!(User::factory().has(User::publications, &forge).contributor() { name: "Ben" }).await?;
    let unpaid = create!(User::factory().has(User::publications, &forge).contributor() { name: "Cy" }).await?;
    create!(Post::factory() { user: &ann, title: "Ownership", fee: 1_500_000 })
        .recycle(&forge)
        .await?;
    create!(Post::factory() { user: &ben, title: "Lifetimes", fee: 500_000 })
        .recycle(&forge)
        .await?;
    let link = async |keys: &[i64]| {
        let started = app
            .halogen()
            .tenant(&forge)
            .call_bulk_collection_action::<StaffResource, DownloadFeeStatements>(keys, ())
            .acting_as_past_challenge(&admin)
            .header("x-inertia", "true")
            .await;
        started.assert_status(409);
        started.header("x-inertia-location").expect("the link").to_owned()
    };

    let file = link(&[ann.id, ben.id, unpaid.id]).await;
    let file = app.get(file.as_str()).acting_as_past_challenge(&admin).await;
    file.assert_ok().assert_download("Fee statements.csv");
    let lines: Vec<String> = file.text().lines().map(str::to_owned).collect();
    assert_eq!(
        lines,
        [
            "Writer,Title,Published at,Fee (VND)",
            "Ann,Ownership,,1500000",
            "Ben,Lifetimes,,500000",
        ]
    );

    // A writer who is owed nothing gets a toast in place of an empty file.
    let empty = link(&[unpaid.id]).await;
    app.get(empty.as_str())
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();

    // A record that is gone when the link is followed takes the file with it.
    let late = link(&[ann.id, unpaid.id]).await;
    User::query().filter(User::id.eq(unpaid.id)).delete().await?;
    app.get(late.as_str())
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    Ok(())
}

#[laravel::test]
async fn a_moderator_who_may_not_list_the_staff_runs_nothing_on_a_selection(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let writer =
        create!(User::factory().has(User::publications, &forge).author() { name: "Ann", email: "ann@example.com" })
            .await?;
    let refused = app
        .post("/admin/forge/staff/bulk-actions/delete")
        .acting_as_past_challenge(&moderator)
        .header("accept", "application/json")
        .json(json!({ "keys": [writer.id.to_string()] }))
        .await;
    refused.assert_forbidden();
    assert!(!refused.text().contains("Ann"), "{}", refused.text());
    Ok(())
}

#[laravel::test]
async fn an_admin_gets_every_fee_statement_from_the_bell_once_the_queue_made_the_file(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let ann = create!(User::factory().has(User::publications, &forge).contributor() { name: "Ann" }).await?;
    create!(Post::factory() { user: &ann, title: "Ownership", fee: 1_500_000 })
        .recycle(&forge)
        .await?;
    let local = storage::fake("local")?;
    let queue = queue::fake();
    let notifications = notification::fake();
    let list = app.halogen().tenant(&forge).index_url::<StaffResource>();
    app.halogen()
        .tenant(&forge)
        .call_resource_action::<StaffResource, DownloadAllFeeStatements>(())
        .acting_as_past_challenge(&admin)
        .from(&list)
        .await
        .assert_redirect();
    queue.assert_action_queued::<DownloadAllFeeStatements>();
    let (jobs, finished) = queue.queued_run::<StaffResource, DatabaseNotification, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();

    let run_url = Mutex::new(String::new());
    notifications.assert_database_notification_sent::<Notification>(&admin, |notification| {
        let [action] = &notification.actions[..] else {
            return false;
        };
        *run_url.lock().unwrap() = action.run_url.clone().unwrap_or_default();
        notification.status == Status::Success && action.label == "Download"
    });
    let run_url = run_url.into_inner().unwrap();
    let open = || {
        app.post(&run_url)
            .acting_as_past_challenge(&admin)
            .from(&list)
            .follow_redirects()
    };

    let page = open().await.assert_halogen();
    let file = page.page().flash.get("file").expect("the file").clone();
    assert!(file.get("viewer").is_none() && file.get("url").is_none(), "{file}");
    let statements = app
        .get(file["downloadUrl"].as_str().expect("its download"))
        .acting_as_past_challenge(&admin)
        .await;
    statements.assert_ok().assert_download("Fee statements.csv");
    let lines: Vec<String> = statements.text().lines().map(str::to_owned).collect();
    assert_eq!(lines, ["Writer,Title,Published at,Fee (VND)", "Ann,Ownership,,1500000"]);

    app.post(&run_url)
        .acting_as_past_challenge(&editor)
        .from(&list)
        .await
        .assert_not_found();
    app.post(format!("{run_url}x"))
        .acting_as_past_challenge(&admin)
        .from(&list)
        .await
        .assert_not_found();

    // The prune deletes the file past its retention, and the bell says so before it and after.
    app.travel(49.hours());
    for _ in 0..2 {
        let page = open().await.assert_halogen();
        page.assert_notified(Status::Danger, "Files are kept for 2 days. Run it again for a new one.");
        assert!(!page.page().flash.contains_key("file"));
        app.command("halogen:prune").await.assert_successful();
    }
    let files: Vec<String> = local.all_files("halogen-files").try_collect().await?;
    assert!(files.is_empty(), "{files:?}");
    Ok(())
}
