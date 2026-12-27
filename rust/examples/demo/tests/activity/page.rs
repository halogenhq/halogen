//! The Activity page, where admins review the day's changes and the board reads them: its filters by
//! actor, resource, event and date, the link from a staff member's View page to their own entries,
//! the entries that it leaves out of the records a viewer may not see, and those of another title.

use app::admin::actions::{Approve, ApproveSelected};
use app::admin::pages::SettingsPage;
use app::admin::profile::ProfilePage;
use app::admin::resources::{CommentResource, PostResource, StaffResource, SubscriberResource};
use app::models::{ActivityEntry, Post, Role, Subscriber, User};
use halogen::action::DeleteAction;
use halogen::activity_log::NewActivity;
use halogen::events::Origin;
use halogen::form::{Form, TextInput};
use halogen::store::ActivityLogStore;
use halogen::table::{Table, TextColumn};
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use laravel::auth::policy;
use laravel::foundation::Providers;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};
use serde_json::{Value, json};

use crate::support::{Masthead, Queries, anvil, draft, edit_of, forge, names, pending_comment, staff};

/// The Activity page as `member` sees it with the query `pairs`, whose brackets the URL encodes.
async fn activity(app: &Application, member: &User, pairs: &[(&str, String)]) -> AssertableHalogenPage {
    let query: Vec<String> = pairs
        .iter()
        .map(|(key, value)| format!("{}={value}", key.replace('[', "%5B").replace(']', "%5D")))
        .collect();
    app.get(format!("/admin/forge/activity?{}", query.join("&")))
        .acting_as_past_challenge(member)
        .await
        .assert_halogen()
}

/// The resource and the event of each row of the page, in its order.
fn rows(page: &AssertableHalogenPage<()>) -> Vec<(String, String)> {
    page.prop("records.data")
        .and_then(Value::as_array)
        .expect("the page lists its rows")
        .iter()
        .map(|row| {
            (
                row["resource"].as_str().unwrap_or_default().to_owned(),
                row["event"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

fn sorted(mut rows: Vec<(String, String)>) -> Vec<(String, String)> {
    rows.sort();
    rows
}

fn row(resource: &str, event: &str) -> (String, String) {
    (resource.to_owned(), event.to_owned())
}

#[laravel::test]
async fn the_activity_page_filters_by_actor_resource_event_and_date(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let staff = Masthead::hire().await?;
    let _mail = mail::fake();
    let post = draft(&staff.author, "Lifetimes in practice").await?;
    let comment = pending_comment(&post).await?;

    // Ten days ago, an editor edited a post, and a moderator added a reader.
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Lifetimes, in practice"))
        .acting_as_past_challenge(&staff.editor)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .store::<SubscriberResource>(
            FormData::new()
                .set(Subscriber::email, "mai@example.com")
                .set(Subscriber::first_name, "Mai"),
        )
        .acting_as_past_challenge(&staff.moderator)
        .await
        .assert_redirect();
    app.travel(10.days());
    // Today, the moderator approved a comment.
    app.halogen()
        .tenant(&forge)
        .call_action::<CommentResource, Approve>(comment.id, ())
        .acting_as_past_challenge(&staff.moderator)
        .from("/admin/forge/comments")
        .await
        .assert_redirect();

    let admin = &staff.admin;
    assert_eq!(
        sorted(rows(&activity(&app, admin, &[]).await)),
        [
            row("comments", "approve"),
            row("posts", "reindexed"),
            row("posts", "updated"),
            row("subscribers", "created"),
        ]
    );
    let by_editor = activity(&app, admin, &[("filter[user_id][]", staff.editor.id.to_string())]).await;
    assert_eq!(
        sorted(rows(&by_editor)),
        [row("posts", "reindexed"), row("posts", "updated")]
    );
    let subscribers = activity(&app, admin, &[("filter[resource][]", "subscribers".to_owned())]).await;
    assert_eq!(rows(&subscribers), [row("subscribers", "created")]);
    let approvals = activity(&app, admin, &[("filter[event][]", "approve".to_owned())]).await;
    assert_eq!(rows(&approvals), [row("comments", "approve")]);

    let five_days_ago = laravel::now().minus(5.days()).date();
    let recent = activity(&app, admin, &[("filter[created_at]", format!("{five_days_ago}.."))]).await;
    assert_eq!(rows(&recent), [row("comments", "approve")]);
    let older = activity(&app, admin, &[("filter[created_at]", format!("..{five_days_ago}"))]).await;
    assert_eq!(
        sorted(rows(&older)),
        [
            row("posts", "reindexed"),
            row("posts", "updated"),
            row("subscribers", "created"),
        ]
    );

    // The search finds a record's entries by its key or by its title, and a timeline links to its record's alone.
    for asked in [
        [
            ("filter[resource][]", "posts".to_owned()),
            ("search", post.id.to_string()),
        ],
        [
            ("filter[resource][]", "posts".to_owned()),
            ("search", "IN+PRACTICE".to_owned()),
        ],
        [
            ("filter[resource][]", "posts".to_owned()),
            ("filter[record_key]", post.id.to_string()),
        ],
    ] {
        assert_eq!(
            sorted(rows(&activity(&app, admin, &asked).await)),
            [row("posts", "reindexed"), row("posts", "updated")],
            "{asked:?}"
        );
    }
    Ok(())
}

#[laravel::test]
async fn the_page_counts_the_records_of_its_bulk_runs_in_one_query(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let post = Post::factory().recycle(&forge).create().await?;
    for size in [2, 3] {
        let mut comments = Vec::new();
        for _ in 0..size {
            comments.push(pending_comment(&post).await?.id);
        }
        app.halogen()
            .tenant(&forge)
            .call_bulk_action::<CommentResource, ApproveSelected>(comments, ())
            .acting_as_past_challenge(&admin)
            .await
            .assert_redirect();
    }

    let counts = Queries::matching(|sql| names(sql, "activity_log") && sql.contains("count("));
    let page = activity(&app, &admin, &[("filter[event][]", "approve-selected".to_owned())]).await;
    let sizes: Vec<&Value> = page
        .prop("records.data")
        .and_then(Value::as_array)
        .expect("the page lists its rows")
        .iter()
        .map(|row| &row["entry"]["batchSize"])
        .collect();
    assert_eq!(sizes, [3, 3, 3, 2, 2]);
    assert_eq!(counts.count(), 1, "one query counts both runs");
    Ok(())
}

#[laravel::test]
async fn a_staff_members_view_page_links_to_their_own_entries(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let staff = Masthead::hire().await?;
    let _mail = mail::fake();
    let post = draft(&staff.author, "Lifetimes in practice").await?;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::title, "Lifetimes, in practice"))
        .acting_as_past_challenge(&staff.editor)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .store::<SubscriberResource>(
            FormData::new()
                .set(Subscriber::email, "mai@example.com")
                .set(Subscriber::first_name, "Mai"),
        )
        .acting_as_past_challenge(&staff.moderator)
        .await
        .assert_redirect();

    // Admins and the board follow the editor's View page to the editor's entries alone.
    let link = format!(
        "http://localhost/admin/forge/activity?filter[user_id][]={}",
        staff.editor.id
    );
    for reader in [&staff.admin, &staff.viewer] {
        app.halogen()
            .tenant(&forge)
            .show::<StaffResource>(staff.editor.id)
            .acting_as_past_challenge(reader)
            .await
            .assert_halogen()
            .equals("actionStates.activity.url", link.clone());
    }
    let page = app
        .get(link)
        .acting_as_past_challenge(&staff.admin)
        .await
        .assert_halogen();
    let actors: Vec<Value> = page
        .prop("records.data")
        .and_then(Value::as_array)
        .expect("the page lists its rows")
        .iter()
        .map(|row| row["user_id"].clone())
        .collect();
    let editor = staff.editor.id.to_string();
    assert!(!actors.is_empty(), "the editor's update is on the page");
    assert!(
        actors.iter().all(|actor| actor.as_str() == Some(editor.as_str())),
        "the page lists another member's entries: {actors:?}"
    );

    // An editor reads a colleague's profile, and has no Activity page to follow.
    app.halogen()
        .tenant(&forge)
        .show::<StaffResource>(staff.author.id)
        .acting_as_past_challenge(&staff.editor)
        .await
        .assert_halogen()
        .missing("actionStates.activity");
    Ok(())
}

#[laravel::test]
async fn the_board_reads_the_activity_without_the_records_it_may_not_see(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let staff = Masthead::hire().await?;
    let _mail = mail::fake();
    let post = create!(Post::factory() { user: &staff.author }).recycle(&forge).await?;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::fee, 900_000))
        .acting_as_past_challenge(&staff.admin)
        .await
        .assert_redirect();
    app.halogen()
        .tenant(&forge)
        .store::<SubscriberResource>(
            FormData::new()
                .set(Subscriber::email, "lan@example.com")
                .set(Subscriber::first_name, "Lan"),
        )
        .acting_as_past_challenge(&staff.moderator)
        .await
        .assert_redirect();

    // Viewers read everything but the subscribers, whose entries the page leaves out, and the fee,
    // which their rows' changes leave out.
    let page = activity(&app, &staff.viewer, &[]).await;
    assert_eq!(
        sorted(rows(&page)),
        [row("posts", "reindexed"), row("posts", "updated")]
    );
    let props = serde_json::to_string(&page.page().props)?;
    assert!(
        !props.contains("lan@example.com"),
        "a viewer's page holds a reader's address"
    );
    assert!(!props.contains("900000"), "a viewer's page holds the fee");

    // Writers and moderators have no Activity page.
    for member in [&staff.author, &staff.moderator, &staff.editor] {
        app.get("/admin/forge/activity")
            .acting_as_past_challenge(member)
            .await
            .assert_forbidden();
    }
    Ok(())
}

#[laravel::test]
async fn the_forge_never_lists_a_deleted_post_of_the_anvil(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let admin = staff(Role::Admin).await?;
    let ours = create!(Post::factory() { user: &admin, title: "Ours" })
        .recycle(&forge)
        .await?;
    let theirs = create!(Post::factory() { user: &admin, title: "Theirs" })
        .recycle(&anvil)
        .await?;
    for (title, post) in [(&forge, &ours), (&anvil, &theirs)] {
        app.halogen()
            .tenant(title)
            .call_action::<PostResource, DeleteAction>(post.id, ())
            .acting_as_past_challenge(&admin)
            .await
            .assert_redirect();
        app.halogen()
            .tenant(title)
            .assert_activity_logged::<PostResource>(post.id, |entry| entry.tenant == Some(title.id.to_string()))
            .await;
    }

    // Each post is gone, with no record left to check its title against: an entry keeps the title that it
    // was written under, and The Forge's page lists The Forge's alone.
    let page = activity(&app, &admin, &[]).await;
    let mut keys: Vec<&str> = page
        .prop("records.data")
        .and_then(Value::as_array)
        .expect("the page lists its rows")
        .iter()
        .filter_map(|row| row["record_key"].as_str())
        .collect();
    keys.dedup();
    assert_eq!(keys, [ours.id.to_string()]);
    assert_eq!(rows(&page), [row("posts", "deleted")]);
    let titles = |page: &AssertableHalogenPage<()>| -> Vec<Value> {
        let rows = page.prop("records.data").and_then(Value::as_array).expect("the rows");
        rows.iter().map(|row| row["record"].clone()).collect()
    };
    assert_eq!(titles(&page), ["Ours"]);
    let found = activity(&app, &admin, &[("search", "ours".to_owned())]).await;
    assert_eq!(titles(&found), ["Ours"]);
    let elsewhere = activity(&app, &admin, &[("search", "theirs".to_owned())]).await;
    assert_eq!(titles(&elsewhere), Vec::<Value>::new());
    Ok(())
}

/// The changes of the newest entry of `page` that `member` sees, by field, or `None` without the entry.
async fn changes_of(app: &Application, member: &User, page: &str) -> Option<Vec<String>> {
    let activity = activity(app, member, &[("filter[resource][]", page.to_owned())]).await;
    let rows = activity.prop("records.data").and_then(Value::as_array)?;
    let changes = rows.first()?["entry"]["changes"].as_array()?;
    Some(
        changes
            .iter()
            .filter_map(|change| change["field"].as_str().map(str::to_owned))
            .collect(),
    )
}

#[laravel::test]
async fn a_page_shows_its_saves_to_who_may_open_it(app: Application) -> laravel::Result<()> {
    let [forge, anvil] = [forge().await?, anvil().await?];
    let staff = Masthead::hire().await?;
    let settings = app.halogen().tenant(&forge).page_url::<SettingsPage>();
    app.patch(&settings)
        .json(json!({
            "site_name": "The Forge Weekly",
            "tagline": null,
            "contact_email": "newsroom@example.com",
            "comments_enabled_by_default": true,
            "structured_data": null,
        }))
        .acting_as_past_challenge(&staff.editor)
        .await
        .assert_redirect();
    let profile = app.halogen().tenant(&forge).page_url::<ProfilePage>();
    app.patch(&profile)
        .json(json!({
            "name": "Minh Tran", "email": staff.admin.email, "bio": "Edits the magazine.", "locale": "en",
        }))
        .acting_as_past_challenge(&staff.admin)
        .await
        .assert_redirect();

    let page = activity(&app, &staff.viewer, &[]).await;
    assert_eq!(
        sorted(rows(&page)),
        [row("profile", "page_saved"), row("website/settings", "page_saved")]
    );
    assert_eq!(
        changes_of(&app, &staff.viewer, "website/settings").await,
        Some(vec!["site_name".to_owned()])
    );
    // A colleague's profile tells that it changed, and only to its owner what.
    assert_eq!(changes_of(&app, &staff.viewer, "profile").await, Some(Vec::new()));
    let own = changes_of(&app, &staff.admin, "profile").await.expect("the entry");
    assert!(own.contains(&"bio".to_owned()), "{own:?}");

    let elsewhere = app
        .get(format!("/admin/{}/activity", anvil.slug))
        .acting_as_past_challenge(&staff.admin)
        .await
        .assert_halogen();
    assert_eq!(rows(&elsewhere), []);
    Ok(())
}

#[laravel::test]
async fn a_titles_page_reads_its_own_entries_only(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let admin = staff(Role::Admin).await?;
    let entry = |resource: &str| NewActivity {
        user: Value::Null,
        origin: Origin::Panel,
        panel: "/admin".to_owned(),
        resource: Some(resource.to_owned()),
        record_key: Some("1".to_owned()),
        record_title: None,
        event: "indexed".to_owned(),
        batch: None,
        tenant: Some(forge.id.to_string()),
        changes: Vec::new(),
        restored_from: None,
    };
    // A member of the staff is every title's, and a post one's.
    ActivityEntry::record(NewActivity {
        record_key: Some(admin.id.to_string()),
        ..entry("staff")
    })
    .await?;
    for _ in 0..250 {
        ActivityEntry::record(entry("posts")).await?;
    }

    let reads = Queries::matching(|sql| names(sql, "activity_log") && sql.contains("order by"));
    let page = app
        .get(format!("/admin/{}/activity", anvil.slug))
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen();
    assert_eq!(rows(&page), [row("staff", "indexed")]);
    assert_eq!(reads.count(), 1);
    Ok(())
}

async fn log_in(user: Option<&User>, times: usize) -> laravel::Result<()> {
    // The entries' IDs hold the time to the millisecond, so a later login has a greater one.
    std::thread::sleep(std::time::Duration::from_millis(2));
    for _ in 0..times {
        ActivityEntry::record(NewActivity {
            user: json!(user.map(|user| user.id)),
            origin: Origin::Panel,
            panel: "/admin".to_owned(),
            resource: None,
            record_key: None,
            record_title: None,
            event: "logged_in".to_owned(),
            batch: None,
            tenant: None,
            changes: Vec::new(),
            restored_from: None,
        })
        .await?;
    }
    Ok(())
}

#[laravel::test]
async fn a_titles_page_shows_the_logins_of_its_own_staff(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let admin = staff(Role::Admin).await?;
    let author = staff(Role::Author).await?;
    let editor = User::factory()
        .role(Role::Editor)
        .has(User::publications, &forge)
        .has(User::publications, &anvil)
        .create()
        .await?;
    log_in(Some(&editor), 26).await?;
    log_in(Some(&author), 30).await?;
    // The entry of an account that is gone.
    log_in(None, 1).await?;

    let (author, editor) = (author.id.to_string(), editor.id.to_string());
    let mut everyone = vec![author.as_str(), editor.as_str()];
    // As text, where "10" comes before "9".
    everyone.sort_unstable();
    // A page asks for the titles of the people whose logins it reads.
    for (title, sizes, checks, users) in [
        (&forge, [25, 25, 6], [1, 2, 2], everyone),
        (&anvil, [25, 1, 0], [2, 2, 2], vec![editor.as_str()]),
    ] {
        let path = format!("/admin/{}/activity", title.slug);
        let mut seen = Vec::new();
        for ((number, size), checks) in (1..).zip(sizes).zip(checks) {
            let asked = Queries::matching(|sql| names(sql, "publication_user"));
            let page = app
                .get(format!("{path}?filter%5Blogins%5D=1&page={number}"))
                .acting_as_past_challenge(&admin)
                .await
                .assert_halogen();
            assert_eq!(asked.count(), checks, "page {number} of {}", title.name);
            let rows = page.prop("records.data").and_then(Value::as_array).expect("the rows");
            assert_eq!(rows.len(), size, "page {number} of {}", title.name);
            seen.extend(rows.iter().filter_map(|row| row["user_id"].as_str().map(str::to_owned)));
        }
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen, users, "the logins that {} shows", title.name);

        let offered = async |query: &str| {
            let options = app
                .get(format!("{path}/filters/user_id/options?{query}"))
                .acting_as_past_challenge(&admin)
                .await;
            options.assert_ok();
            let options = options.json();
            let keys = options.as_array().expect("the options").iter();
            let mut keys: Vec<String> = keys
                .filter_map(|option| option["value"].as_str().map(str::to_owned))
                .collect();
            keys.sort_unstable();
            keys
        };
        assert_eq!(offered("").await, users, "the users that {} offers", title.name);
        assert_eq!(offered(&format!("values[]={author}&values[]={editor}")).await, users);
        assert_eq!(offered("search=nobody-has-this-name").await, Vec::<String>::new());
        let shown = async |query: String| {
            let page = app
                .get(format!("{path}?{query}"))
                .acting_as_past_challenge(&admin)
                .await
                .assert_halogen();
            page.prop("records.data")
                .and_then(Value::as_array)
                .expect("the rows")
                .len()
        };
        let by_author = if users.contains(&author.as_str()) { 25 } else { 0 };
        assert_eq!(shown(format!("filter[user_id][]={author}")).await, by_author);
        assert_eq!(shown("filter[user_id][]=999999".to_owned()).await, 0);
        assert_eq!(
            shown(format!("filter[user_id][]=999999&filter[user_id][]={editor}")).await,
            25
        );
    }
    Ok(())
}

/// Two hundred checks without anyone to offer don't end the search.
#[laravel::test]
async fn people_are_found_past_those_of_other_titles(app: Application) -> laravel::Result<()> {
    let anvil = anvil().await?;
    let admin = staff(Role::Admin).await?;
    for _ in 0..205 {
        let reporter = create!(User::factory() { name: "Reporter A" }).await?;
        log_in(Some(&reporter), 1).await?;
    }
    let last = create!(User::factory() { name: "Reporter B" }).await?;
    last.publications().attach(&anvil).await?;
    log_in(Some(&last), 1).await?;

    let offered = app
        .get(format!(
            "/admin/{}/activity/filters/user_id/options?search=reporter",
            anvil.slug
        ))
        .acting_as_past_challenge(&admin)
        .await;
    offered.assert_ok();
    let offered = offered.json();
    let offered = offered.as_array().expect("the options");
    assert_eq!(offered.len(), 1);
    assert_eq!(offered[0]["value"], last.id.to_string());
    Ok(())
}

pub struct ArchivePolicy;

#[policy]
impl ArchivePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _post: &Post) -> bool {
        true
    }

    pub fn view_activity(user: &User, _post: &Post) -> bool {
        user.is_admin()
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _post: &Post) -> bool {
        true
    }

    pub fn delete(_user: &User, _post: &Post) -> bool {
        false
    }
}

#[halogen::resource(model = Post, policy = ArchivePolicy, without_tenant_scope, user = User, slug = "archive")]
impl halogen::ResourceHooks for ArchiveResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }
}

fn with_archive() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<ArchiveResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_archive)]
async fn the_page_leaves_out_a_record_whose_history_the_policy_withholds(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let staff = Masthead::hire().await?;
    let post = draft(&staff.author, "Field notes from Da Nang").await?;
    app.halogen()
        .tenant(&forge)
        .update::<ArchiveResource>(post.id, FormData::new().set(Post::title, "Field notes from Hoi An"))
        .acting_as_past_challenge(&staff.admin)
        .await
        .assert_redirect();

    let entries = [("filter[resource][]", "archive".to_owned())];
    for (reader, expected) in [
        (&staff.admin, vec![row("archive", "updated")]),
        (&staff.viewer, Vec::new()),
    ] {
        app.halogen()
            .tenant(&forge)
            .show::<ArchiveResource>(post.id)
            .acting_as_past_challenge(reader)
            .await
            .assert_ok();
        assert_eq!(
            rows(&activity(&app, reader, &entries).await),
            expected,
            "{:?}",
            reader.role
        );
    }
    Ok(())
}
