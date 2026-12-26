//! A post's timeline on its View page: it loads only when asked for, shows each viewer the changes
//! to the fields that they may see now, and names the AI client that wrote through a staff member.

use std::borrow::Cow;

use app::admin::actions::{Publish, PublishInput};
use app::admin::resources::PostResource;
use app::models::{ActivityEntry, Post, PostPolicy, Role, User};
use halogen::activity_log::NewActivity;
use halogen::api::ApiAccess;
use halogen::entries::{Infolist, TextEntry};
use halogen::events::{FieldChange, Origin};
use halogen::form::{Form, TextInput};
use halogen::store::ActivityLogStore;
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{ActivityEvent, AssertableHalogenPage};
use laravel::foundation::Providers;
use laravel::http::Method;
use laravel::testing::prelude::*;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::Serialize;
use serde_json::Value;

use crate::support::{draft, edit_of, forge, staff};

/// The timeline's entry of `event` in the page's `activity` prop.
fn timeline_entry<'a>(timeline: &'a AssertableHalogenPage<()>, event: &str) -> &'a Value {
    timeline
        .prop("activity.data")
        .and_then(Value::as_array)
        .and_then(|entries| entries.iter().find(|entry| entry["event"] == event))
        .unwrap_or_else(|| panic!("expected a `{event}` entry in the timeline"))
}

#[laravel::test]
async fn a_writers_fee_is_in_the_admins_timeline_and_never_in_a_viewers_props(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let viewer = staff(Role::Viewer).await?;
    let contributor = staff(Role::Contributor).await?;
    let post = draft(&contributor, "Field notes from Da Nang").await?;

    // The editor-in-chief sets what the magazine pays the freelance writer.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::fee, 1_500_000))
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&post.id, |entry| {
            entry.event == ActivityEvent::Updated
                && entry
                    .change(Post::fee)
                    .is_some_and(|change| change.new == json!(1_500_000))
        })
        .await;

    // The timeline is an optional prop: the page sends it only when its section asks.
    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen();
    view.equals("hasActivity", true).missing("activity").equals(
        "activityUrl",
        format!(
            "http://localhost/admin/forge/activity?filter[resource][]=posts&filter[record_key]={}",
            post.id
        ),
    );
    let timeline = view.reload_only(&["activity"]).await;
    let updated = timeline_entry(&timeline, "updated");
    assert_eq!(updated["kind"], "updated");
    assert_eq!(updated["actor"]["id"], json!(admin.id));
    assert_eq!(updated["changes"][0]["field"], "fee");
    assert_eq!(
        (&updated["changes"][0]["old"], &updated["changes"][0]["new"]),
        (&json!(null), &json!(1_500_000))
    );

    // A board member reads the same timeline, narrowed to the fields that they may see: the fee is
    // in neither the page nor its timeline.
    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen();
    let timeline = view.reload_only(&["activity"]).await;
    assert_eq!(timeline_entry(&timeline, "updated")["changes"], json!([]));
    for page in [&view, &timeline] {
        let props = serde_json::to_string(&page.page().props)?;
        assert!(
            !props.contains("1500000") && !props.contains("\"fee\""),
            "a viewer's props hold the fee: {props}"
        );
    }
    Ok(())
}

#[laravel::test]
async fn the_timeline_shows_the_writers_edit_and_the_editors_publish(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let post = draft(&author, "Ownership, explained").await?;

    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Ownership, explained again"))
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Publish>(post.id, PublishInput { published_at: None })
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/posts")
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&post.id, |entry| {
            entry.event == ActivityEvent::action::<Publish>()
                && entry.actor.as_ref().is_some_and(|actor| actor.id == editor.id)
        })
        .await;

    let timeline = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .reload_only(&["activity"])
        .await;
    let updated = timeline_entry(&timeline, "updated");
    assert_eq!(updated["label"], "Updated");
    assert_eq!(updated["actor"]["id"], json!(author.id));
    assert_eq!(updated["changes"][0]["label"], "Title");
    let published = timeline_entry(&timeline, "publish");
    assert_eq!(
        (&published["kind"], &published["label"]),
        (&json!("action"), &json!("Published"))
    );
    assert_eq!(published["actor"]["id"], json!(editor.id));
    // The reindex that the save started is the job's own entry, under its own name.
    assert_eq!(timeline_entry(&timeline, "reindexed")["kind"], "action");
    Ok(())
}

#[laravel::test]
async fn an_edit_through_claude_reads_via_claude_and_never_shows_its_token(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "Async traits, a year on").await?;
    let token = "01kcj2q3nb4s1v3w9x7y5z6a8m";

    // The editor asked Claude, connected through the panel's MCP server, to tighten the title: the
    // write records the client that made it, which the MCP server keeps as the request's origin.
    ActivityEntry::record(NewActivity {
        user: json!(editor.id),
        origin: Origin::Mcp {
            client: "Claude".to_owned(),
            token: token.to_owned(),
        },
        panel: "/admin".to_owned(),
        resource: Some("posts".to_owned()),
        record_key: Some(post.id.to_string()),
        record_title: Some(post.title.clone()),
        event: "updated".to_owned(),
        batch: None,
        tenant: Some(forge.id.to_string()),
        changes: vec![FieldChange {
            field: "title".to_owned(),
            label: None,
            old: json!(post.title),
            new: json!("Async traits, one year on"),
            ..FieldChange::default()
        }],
        restored_from: None,
    })
    .await?;
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<PostResource>(&post.id, |entry| {
            entry.origin
                == Origin::Mcp {
                    client: "Claude".to_owned(),
                    token: token.to_owned(),
                }
        })
        .await;

    let timeline = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .reload_only(&["activity"])
        .await;
    let updated = timeline_entry(&timeline, "updated");
    assert_eq!(updated["actor"]["id"], json!(editor.id));
    assert_eq!(updated["origin"], json!({ "kind": "mcp", "client": "Claude" }));

    let page = app
        .get("/admin/forge/activity")
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen();
    let row = page
        .prop("records.data")
        .and_then(Value::as_array)
        .and_then(|rows| rows.iter().find(|row| row["event"] == "updated"))
        .expect("the page lists the edit");
    let name = updated["actor"]["name"].as_str().unwrap_or_default();
    assert_eq!(row["actor"], format!("{name} via Claude"));
    for page in [&timeline, &page] {
        let props = serde_json::to_string(&page.page().props)?;
        assert!(!props.contains(token), "a page's props hold the token: {props}");
    }
    Ok(())
}

/// The View page shows the fee to the admins alone. The form has no rule of its own, since whoever opens it may set
/// the fee.
#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "commissions")]
impl halogen::ResourceHooks for CommissionResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(), TextInput::new(Post::fee)))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
        infolist.components((
            TextEntry::new(Post::title),
            TextEntry::new(Post::fee).visible_for(PostPolicy::view_fee),
        ))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().representation::<Commission>()
    }
}

#[derive(Serialize)]
struct Commission {
    id: i64,
    title: String,
    fee: Option<i64>,
}

impl From<&Post> for Commission {
    fn from(post: &Post) -> Self {
        Self {
            id: post.id,
            title: post.title.clone(),
            fee: post.fee,
        }
    }
}

impl JsonSchema for Commission {
    fn schema_name() -> Cow<'static, str> {
        "Commission".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "object" })
    }
}

fn with_commissions() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<CommissionResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_commissions)]
async fn a_reader_who_never_opens_the_form_learns_nothing_that_the_view_page_hides(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let post = draft(&staff(Role::Contributor).await?, "Field notes from Da Nang").await?;
    let edit = FormData::new()
        .set(Post::title, "Field notes from Hoi An")
        .set(Post::fee, 1_500_000);
    app.halogen()
        .tenant(&forge)
        .update::<CommissionResource>(post.id, edit)
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    let viewer = staff(Role::Viewer).await?;
    app.halogen()
        .tenant(&forge)
        .edit::<CommissionResource>(post.id)
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();

    for (reader, expected) in [(admin, vec!["title", "fee"]), (viewer, vec!["title"])] {
        let timeline = app
            .halogen()
            .tenant(&forge)
            .show::<CommissionResource>(post.id)
            .acting_as_past_challenge(&reader)
            .await
            .assert_halogen()
            .reload_only(&["activity"])
            .await;
        let changed: Vec<&str> = timeline_entry(&timeline, "updated")["changes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|change| change["field"].as_str())
            .collect();
        assert_eq!(changed, expected, "{:?}'s timeline", reader.role);

        let api = app.halogen().tenant(&forge).api(&reader);
        let read = api.get::<CommissionResource>(post.id).await;
        read.assert_ok();
        let listed = api.request(Method::GET, "/commissions").await;
        listed.assert_ok();
        for (place, post) in [("record", &read.json()), ("list", &listed.json()["data"][0])] {
            assert_eq!(post["title"], "Field notes from Hoi An", "{place}");
            assert_eq!(
                post.get("fee").is_some(),
                expected.contains(&"fee"),
                "{:?} reads the fee in the {place}",
                reader.role
            );
        }
    }
    Ok(())
}
