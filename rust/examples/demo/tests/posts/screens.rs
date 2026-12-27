//! The screens that the assistant composes over the posts, which staff save and share: each figure is
//! what the typed builders give over the same posts, read again for each viewer, and a screen that
//! asks for more than a screen holds is refused at its path.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use app::models::{Category, Post, Role, Stage, User};
use halogen::HasOptions;
use halogen::assistant::ContentPart;
use halogen::schema::{ConversationPart, ScreenPartData};
use halogen::testing::prelude::*;
use halogen::testing::{FakesAssistant, Reply, SentStep};
use halogen::widgets::{Partition, Stat};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{anvil, forge, staff};

const SCREENS: &str = "/admin/forge/screens";

// What the posts of the week's desk show: a count, the largest key, and a count per stage.
fn desk() -> Value {
    json!([
        { "type": "stats", "stats": [
            { "label": "Posts", "resource": "posts", "aggregate": "count" },
            { "label": "Newest", "resource": "posts", "aggregate": "max", "column": "id" }
        ] },
        { "type": "chart", "resource": "posts", "chart": "pie", "aggregate": "count", "by": "stage" }
    ])
}

// Shows `parts` to `user` through the assistant: the conversation and the call, as a save names them.
async fn shown(app: &Application, user: &User, parts: Value) -> Value {
    let screen = json!({ "title": "Publishing this quarter", "parts": parts });
    let _provider = app
        .fake_assistant()
        .script([Reply::call("show-screen", screen), Reply::text("Here it is.")]);
    let answer = app
        .halogen()
        .tenant(&forge().await.unwrap())
        .assistant(user)
        .send("How is the desk?")
        .await;
    let call = answer
        .parts()
        .iter()
        .find_map(|part| match part {
            ConversationPart::Tool(tool) if tool.tool_name == "show-screen" => Some(tool.tool_call_id.clone()),
            _ => None,
        })
        .expect("the assistant showed a screen");
    json!({ "conversationId": answer.conversation().unwrap(), "toolCallId": call })
}

// Shows `parts` to `user` through the assistant, and saves the screen as theirs: its URL.
async fn saved(app: &Application, user: &User, parts: Value) -> String {
    let source = shown(app, user, parts).await;
    let saved = app
        .post(SCREENS)
        .json(json!({ "source": source }))
        .acting_as_past_challenge(user)
        .await;
    saved.assert_redirect();
    saved.header("location").expect("the saved screen's page").to_owned()
}

async fn part(app: &Application, user: &User, screen: &str, index: usize) -> ScreenPartData {
    let response = app
        .get(format!("{screen}/{index}"))
        .acting_as_past_challenge(user)
        .await;
    response.assert_status(200);
    serde_json::from_value(response.json()).expect("a part's data")
}

// Whether a tool's answer that `step` sends the model refuses the screen with a fault at `path`.
fn refused_at(step: &SentStep, path: &str) -> bool {
    step.request()
        .messages
        .iter()
        .flat_map(|message| &message.content)
        .any(|part| match part {
            ContentPart::ToolResult(result) => serde_json::from_str::<Value>(&result.output).is_ok_and(|output| {
                output["faults"]
                    .as_array()
                    .is_some_and(|faults| faults.iter().any(|fault| fault["path"] == path))
            }),
            _ => false,
        })
}

fn stats(data: ScreenPartData) -> Vec<Value> {
    let ScreenPartData::Stats(stats) = data else {
        panic!("not figures: {data:?}");
    };
    stats.stats.stats.into_iter().map(|stat| stat.value).collect()
}

fn groups(data: ScreenPartData) -> (Vec<String>, Vec<f64>) {
    let ScreenPartData::Chart(chart) = data else {
        panic!("not a chart: {data:?}");
    };
    let values = chart.chart.datasets[0].data.clone();
    (chart.chart.labels, values)
}

#[laravel::test]
async fn a_screens_figures_are_the_typed_builders_over_the_same_posts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let screen = saved(&app, &admin, desk()).await;

    let posts = || Post::query().filter(Post::publication_id.eq(forge.id));
    let count = Stat::of(posts()).count().await?;
    let newest = Stat::of(posts()).max(Post::id).await?;
    let figures: Vec<Value> = [count, newest]
        .into_iter()
        .map(|stat| serde_json::to_value(stat).map(|stat| stat["value"].clone()))
        .collect::<Result<_, _>>()?;
    assert_eq!(stats(part(&app, &admin, &screen, 0).await), figures);

    let by_stage = Partition::of(posts(), Post::stage).count().await?;
    let (labels, values) = groups(part(&app, &admin, &screen, 1).await);
    assert_eq!(
        labels,
        by_stage.iter().map(|group| group.label.clone()).collect::<Vec<_>>()
    );
    assert_eq!(values, by_stage.iter().map(|group| group.aggregate).collect::<Vec<_>>());
    assert_eq!(labels.len(), Stage::VALUES.len(), "a stage that no post holds is a 0");
    Ok(())
}

#[laravel::test]
async fn a_chart_by_a_relation_names_its_groups_by_the_records_that_the_viewer_may_see(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let by_section =
        json!([{ "type": "chart", "resource": "posts", "chart": "bar", "aggregate": "count", "by": "category" }]);
    let screen = saved(&app, &editor, by_section.clone()).await;
    let (labels, values) = groups(part(&app, &editor, &screen, 0).await);
    let shown: BTreeMap<String, f64> = labels.into_iter().zip(values).collect();
    let posts = Post::query().filter(Post::publication_id.eq(forge.id));
    let typed: BTreeMap<String, f64> = Partition::of(posts, Post::category_id)
        .labels(Category::name)
        .count()
        .await?
        .into_iter()
        .map(|group| (group.label, group.aggregate))
        .collect();
    for (section, count) in &typed {
        assert_eq!(shown.get(section), Some(count), "{section}");
    }
    // The posts without a section count under "Other".
    assert!(shown.len() <= typed.len() + 1, "{shown:?}");

    // A contributor may not read the sections, so their names stay out of the screen.
    let contributor = staff(Role::Contributor).await?;
    let provider = app.fake_assistant().script([
        Reply::call("show-screen", json!({ "title": "By section", "parts": by_section })),
        Reply::text("I can't."),
    ]);
    app.halogen()
        .tenant(&forge)
        .assistant(&contributor)
        .send("Posts by section?")
        .await;
    provider.assert_sent(|step| refused_at(step, "parts[0].by"));
    Ok(())
}

#[laravel::test]
async fn a_shared_screen_counts_the_posts_that_each_viewer_reads(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let contributor = staff(Role::Contributor).await?;
    // The contributor's own posts, and an author's, which only the admin counts.
    Post::factory()
        .for_(Post::user, &contributor)
        .recycle(&forge)
        .count(2)
        .create()
        .await?;
    Post::factory()
        .for_(Post::user, &staff(Role::Author).await?)
        .recycle(&forge)
        .count(3)
        .create()
        .await?;
    let screen = saved(&app, &admin, desk()).await;
    app.patch(&screen)
        .json(json!({ "shared": true }))
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();

    let all = Post::query().filter(Post::publication_id.eq(forge.id)).count().await?;
    let own = Post::query().filter(Post::user_id.eq(contributor.id)).count().await?;
    assert_eq!(stats(part(&app, &admin, &screen, 0).await)[0], json!(all));
    assert_eq!(stats(part(&app, &contributor, &screen, 0).await)[0], json!(own));
    assert!(own < all);
    // Only its owner changes it.
    app.patch(&screen)
        .json(json!({ "title": "Mine now" }))
        .acting_as_past_challenge(&contributor)
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn an_editor_who_may_no_longer_share_withdraws_her_shared_screen_and_changes_nothing_that_the_team_sees(
    app: Application,
) -> laravel::Result<()> {
    let mut editor = staff(Role::Editor).await?;
    let screen = saved(&app, &editor, desk()).await;
    app.patch(&screen)
        .json(json!({ "shared": true }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    editor.update().role(Role::Author).await?;

    for change in [json!({ "title": "Read this first" }), json!({ "pinned": true })] {
        app.patch(&screen)
            .json(change)
            .acting_as_past_challenge(&editor)
            .await
            .assert_status(403);
    }
    app.patch(&screen)
        .json(json!({ "shared": false }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    app.patch(&screen)
        .json(json!({ "title": "My desk", "pinned": true }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    Ok(())
}

#[laravel::test]
async fn a_screen_that_asks_too_much_is_refused_at_its_path(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let stat = json!({ "label": "Posts", "resource": "posts", "aggregate": "count" });
    let text = json!({ "type": "text", "text": "The desk." });
    let screens = [
        (json!(vec![text.clone(); 13]), "parts"),
        (
            json!([{ "type": "stats", "stats": vec![stat.clone(); 7] }]),
            "parts[0].stats",
        ),
        (
            json!([{ "type": "stats", "stats": [
                { "label": "Posts", "resource": "posts", "aggregate": "count", "filters": { "nope": "1" } }
            ] }]),
            "parts[0].stats[0].filters.nope",
        ),
        (
            json!([{ "type": "stats", "stats": [
                { "label": "Fees", "resource": "posts", "aggregate": "sum", "column": "fee" }
            ] }]),
            "parts[0].stats[0].column",
        ),
    ];
    for (parts, path) in screens {
        let provider = app.fake_assistant().script([
            Reply::call("show-screen", json!({ "title": "Too much", "parts": parts })),
            Reply::text("I'll ask for less."),
        ]);
        let forge = forge().await?;
        app.halogen()
            .tenant(&forge)
            .assistant(&editor)
            .send("Show me everything")
            .await;
        provider.assert_sent(|step| refused_at(step, path));
    }
    Ok(())
}

#[laravel::test]
async fn a_screen_past_the_contracts_bounds_is_refused_before_any_read(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let year_and_a_day = json!({ "title": "Every day", "parts": [
        { "type": "chart", "resource": "posts", "chart": "line", "aggregate": "count",
          "date": "published_at", "interval": "day", "last": 367 },
        { "type": "stats", "stats": [
            { "label": "Published", "resource": "posts", "aggregate": "count", "date": "published_at", "days": 367 }
        ] }
    ] });
    app.halogen()
        .tenant(&forge)
        .resolve_screen(&editor, year_and_a_day)
        .await
        .assert_fault("parts[0].last", "At most 366.")
        .assert_fault("parts[1].stats[0].days", "At most 366.");
    Ok(())
}

// The model says how a chart over a date buckets its records and how far back, which no default guesses.
#[laravel::test]
async fn a_chart_over_a_date_names_its_interval_and_how_many_buckets(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let undated = json!({ "title": "By week", "parts": [
        { "type": "chart", "resource": "posts", "chart": "bar", "aggregate": "count", "date": "published_at" }
    ] });
    app.halogen()
        .tenant(&forge)
        .resolve_screen(&editor, undated)
        .await
        .assert_fault(
            "parts[0].interval",
            "A chart over a date takes an `interval`: day, week, month or year.",
        )
        .assert_fault(
            "parts[0].last",
            "A chart over a date takes `last`: how many buckets it covers, up to today's.",
        );
    Ok(())
}

#[laravel::test]
async fn a_screen_resolves_without_a_conversation_for_its_rules(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let fees = json!({ "title": "Fees", "parts": [{ "type": "stats", "stats": [
        { "label": "Fees", "resource": "posts", "aggregate": "sum", "column": "fee" }
    ] }] });
    app.halogen()
        .tenant(&forge)
        .resolve_screen(&editor, fees)
        .await
        .assert_fault(
            "parts[0].stats[0].column",
            "These records have no column `fee` that you may read. The columns are `id`, `title`, `slug`, `stage`, \
             `category_id`, `published`, `published_at`, `expires_on`, `featured`, `reading_time`, `submitted_at`, \
             `comments_enabled`, `cover`, `created_at`.",
        );
    app.halogen()
        .tenant(&forge)
        .resolve_screen(&editor, json!({ "title": "Desk", "parts": desk() }))
        .await
        .assert_resolved();
    Ok(())
}

#[laravel::test]
async fn a_table_offers_the_page_sizes_of_its_list(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let table = json!([{ "type": "table", "resource": "posts", "columns": ["title", "stage"], "per_page": 7 }]);
    let screen = saved(&app, &editor, table).await;
    let ScreenPartData::Table(table) = part(&app, &editor, &screen, 0).await else {
        panic!("not a table");
    };
    let offered = &table.table.resource.table.pagination_page_options;
    let per_page = table.table.query.per_page.expect("the page's size");
    assert!(offered.contains(&per_page), "{per_page} isn't among {offered:?}");
    Ok(())
}

#[laravel::test]
async fn a_calls_screen_shows_the_toast_that_waits_once(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let source = shown(&app, &editor, desk()).await;
    let page = format!(
        "/admin/forge/assistant/conversations/{}/calls/{}/screen",
        source["conversationId"].as_str().unwrap_or_default(),
        source["toolCallId"].as_str().unwrap_or_default()
    );
    let session = app.get("/admin/forge").acting_as_past_challenge(&editor).await;
    session.assert_ok();
    app.post(SCREENS)
        .json(json!({ "source": source }))
        .acting_as_past_challenge(&editor)
        .with_cookies_from(&session)
        .await
        .assert_redirect();
    let open = async || {
        app.get(&page)
            .acting_as_past_challenge(&editor)
            .with_cookies_from(&session)
            .await
    };
    open().await.assert_halogen().flash("toasts.0.title", "Screen saved");
    open().await.assert_halogen().missing_flash("toasts");
    Ok(())
}

#[laravel::test]
async fn a_screen_of_an_earlier_answer_still_shows_and_saves(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let _provider = app.fake_assistant().script([
        Reply::call("show-screen", json!({ "title": "The desk", "parts": desk() })),
        Reply::text("Here it is."),
        Reply::text("Noted."),
        Reply::text("Noted again."),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    let first = assistant.send("How is the desk?").await;
    let call = first
        .parts()
        .iter()
        .find_map(|part| match part {
            ConversationPart::Tool(tool) if tool.tool_name == "show-screen" => Some(tool.tool_call_id.clone()),
            _ => None,
        })
        .expect("the assistant showed a screen");
    // The later answers empty the first one's results.
    assistant.send("Thanks").await;
    assistant.send("And now?").await;
    let conversation = assistant.conversation().expect("the conversation");

    app.get(format!(
        "/admin/forge/assistant/conversations/{conversation}/calls/{call}/screen/0"
    ))
    .acting_as_past_challenge(&editor)
    .await
    .assert_status(200);
    app.post(SCREENS)
        .json(json!({ "source": { "conversationId": conversation, "toolCallId": call } }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    Ok(())
}

// A screen comes out of a conversation, whose rows are encrypted, and its words may name what the conversation read.
#[laravel::test]
async fn a_saved_screen_keeps_its_title_and_queries_encrypted(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let parts = json!([{ "type": "table", "resource": "posts", "search": "Rust in production" }]);
    let screen = saved(&app, &editor, parts).await;
    let id = screen.rsplit('/').next().expect("the screen's ID");

    for column in ["title", "screen"] {
        let stored: Option<String> = db::table("halogen_screens")
            .filter(db::col("id").eq(id))
            .value(column)
            .await?;
        let stored = stored.unwrap_or_default();
        assert!(!stored.is_empty());
        assert!(
            !stored.contains("Publishing") && !stored.contains("Rust in production"),
            "{column}: {stored}"
        );
    }
    let page = app
        .get(&screen)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    assert_eq!(page.prop("saved.title"), Some(&json!("Publishing this quarter")));
    Ok(())
}

#[laravel::test]
async fn an_admin_acting_as_someone_else_has_none_of_their_screens(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let screen = saved(&app, &editor, desk()).await;
    for path in [SCREENS.to_owned(), screen.clone(), format!("{screen}/0")] {
        app.get(&path)
            .acting_as_past_challenge(&editor)
            .impersonated_by(&admin)
            .await
            .assert_status(404);
    }
    let page = app
        .get("/admin/forge")
        .acting_as_past_challenge(&editor)
        .impersonated_by(&admin)
        .await
        .assert_halogen();
    let navigation = page.prop("panel.navigation").expect("the panel shares its navigation");
    assert!(!navigation.to_string().contains("/screens"), "{navigation}");
    Ok(())
}

// The sidebar names no screen's owner, so a teammate's pinned screen costs a page no query.
#[laravel::test]
async fn the_sidebar_lists_a_teammates_pinned_screen_without_reading_who_saved_it(
    app: Application,
) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let screen = saved(&app, &admin, desk()).await;
    let queries = Arc::new(Mutex::new(0_usize));
    let counted = Arc::clone(&queries);
    db::listen(move |_| *counted.lock().unwrap() += 1);
    let visit = async || {
        *queries.lock().unwrap() = 0;
        let page = app
            .get("/admin/forge")
            .acting_as_past_challenge(&editor)
            .await
            .assert_halogen();
        let navigation = page.prop("panel.navigation").expect("the panel shares its navigation");
        (*queries.lock().unwrap(), navigation.to_string())
    };

    let (alone, navigation) = visit().await;
    assert!(!navigation.contains("Publishing this quarter"), "{navigation}");
    app.patch(&screen)
        .json(json!({ "shared": true, "pinned": true }))
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    let (with_the_admins, navigation) = visit().await;
    assert!(navigation.contains("Publishing this quarter"), "{navigation}");
    assert_eq!(with_the_admins, alone);
    Ok(())
}

// The browser asks for a screen's parts as its output arrives, while the model still writes, from any server.
#[laravel::test]
async fn a_screen_s_parts_load_while_its_answer_goes_on(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let provider = app.fake_assistant().script([
        Reply::call(
            "show-screen",
            json!({ "title": "Desk", "parts": [
                { "type": "table", "resource": "posts", "columns": ["title"], "per_page": 5 }
            ] }),
        ),
        Reply::text("Here is the desk.").held(),
    ]);
    let assistant = app.halogen().tenant(&forge).assistant(&editor);
    let going = tokio::time::timeout(
        std::time::Duration::from_millis(500),
        assistant.send("Show me the desk"),
    )
    .await;
    assert!(going.is_err(), "the held answer ended");

    let conversations = "/admin/forge/assistant/conversations";
    let listed = app
        .get(conversations)
        .header("accept", "application/json")
        .acting_as_past_challenge(&editor)
        .await;
    let conversation = listed.json()["data"][0]["id"]
        .as_str()
        .expect("the conversation")
        .to_owned();
    app.get(format!("{conversations}/{conversation}/calls/call-1-0/screen/0"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(200);
    provider.release();
    Ok(())
}

#[laravel::test]
async fn another_titles_screens_are_out_of_reach(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let screen = saved(&app, &admin, desk()).await;
    let elsewhere = screen.replace("/admin/forge/", &format!("/admin/{}/", anvil().await?.slug));
    app.get(&elsewhere)
        .acting_as_past_challenge(&admin)
        .await
        .assert_status(404);
    app.get(format!("{elsewhere}/0"))
        .acting_as_past_challenge(&admin)
        .await
        .assert_status(404);
    Ok(())
}

#[laravel::test]
async fn a_cross_site_page_changes_no_screen(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let screen = saved(&app, &editor, desk()).await;
    let id = screen.rsplit('/').next().unwrap_or_default();
    let requests = [
        app.post(SCREENS).json(json!({ "copy": id })),
        app.patch(&screen).json(json!({ "pinned": true })),
        app.delete(&screen),
    ];
    for request in requests {
        request
            .acting_as_past_challenge(&editor)
            .header("sec-fetch-site", "cross-site")
            .await
            .assert_status(403)
            .assert_header("x-csrf-error", "token-mismatch");
    }
    Ok(())
}
