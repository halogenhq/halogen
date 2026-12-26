//! The previous and next records of a post's pages: each list's own order, whatever it sorts by, read in a few
//! bounded queries, and a policy that refuses the neighbours.

use std::sync::Mutex;

use app::models::{Comment, CommentStatus, Role, User};
use halogen::PolicyAbility;
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::query_counts::Log;
use crate::support::{draft, forge, staff};

fn seeded() -> Application {
    app::testing::seeded().create()
}

async fn seeded_staff(role: Role) -> laravel::Result<User> {
    User::query()
        .filter(User::role.eq(role))
        .order_by(User::id)
        .first_or_fail()
        .await
}

fn opened_from(page: &str, list: &str) -> String {
    format!("{page}?list={}", list.replace('=', "%3D").replace('&', "%26"))
}

/// The partial reload that an open page sends for its neighbours, without the page's own visit.
async fn navigation(app: &Application, user: &User, page: &str, list: &str) -> Value {
    app.get(opened_from(page, list))
        .acting_as_past_challenge(user)
        .header("x-inertia", "true")
        .header("x-inertia-version", app.halogen::<User>().asset_version().await)
        .header("x-inertia-partial-component", "Halogen/Resources/Edit")
        .header("x-inertia-partial-data", "recordNavigation")
        .await
        .assert_halogen_partial_reload()
        .page()
        .props["recordNavigation"]
        .clone()
}

async fn listed(app: &Application, user: &User, list: &str, query: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for page in 1.. {
        let read = app
            .get(format!("{list}?{query}&per_page=50&page={page}"))
            .acting_as_past_challenge(user)
            .await
            .assert_halogen();
        let records = &read.page().props["records"];
        for record in records["data"].as_array().expect("the list's records") {
            keys.push(record["id"].to_string());
        }
        if records["last_page"].as_u64() <= Some(page) {
            break;
        }
    }
    keys
}

// Equal values, missing values, a related record's and a relationship's count order records each in a way of their own.
#[laravel::test(app = seeded)]
async fn previous_and_next_lead_through_each_list_in_its_order(app: Application) -> laravel::Result<()> {
    let lists: [(Role, &str, Option<&str>, &[&str]); 4] = [
        (
            Role::Editor,
            "posts",
            None,
            &[
                "",
                "sort=-title",
                "sort=submitted_at",
                "sort=-submitted_at",
                "sort=user__name",
                "group=-stage",
                "group=category",
                "group=-category&sort=-user__name",
                "search=rust",
                "filter[published]=1&sort=title",
            ],
        ),
        (
            Role::Admin,
            "staff",
            None,
            &["", "sort=posts_count", "sort=-posts_count", "search=an"],
        ),
        (Role::Admin, "staff", Some("top-writers"), &["", "sort=output"]),
        (
            Role::Editor,
            "meetups",
            None,
            &["", "sort=starts_at", "sort=-starts_at"],
        ),
    ];
    for (role, resource, lens, queries) in lists {
        let user = seeded_staff(role).await?;
        let pages = format!("/admin/forge/{resource}");
        for query in queries {
            let (list, carried) = match lens {
                Some(lens) => (format!("{pages}/lenses/{lens}"), format!("lens={lens}&{query}")),
                None => (pages.clone(), (*query).to_owned()),
            };
            let keys = listed(&app, &user, &list, query).await;
            assert!(keys.len() > 1, "{list}?{query} holds {keys:?}");
            for (index, key) in keys.iter().enumerate() {
                assert_eq!(
                    navigation(&app, &user, &format!("{pages}/{key}/edit"), &carried).await,
                    json!({
                        "previous": index.checked_sub(1).map(|before| &keys[before]),
                        "next": keys.get(index + 1),
                        "position": index + 1,
                        "total": keys.len(),
                    }),
                    "{list}?{query} at {key}"
                );
            }
        }
    }
    Ok(())
}

#[laravel::test(app = seeded)]
async fn a_read_of_the_neighbours_is_bounded_whatever_the_list_holds(app: Application) -> laravel::Result<()> {
    let moderator = seeded_staff(Role::Moderator).await?;
    let page = app
        .get("/admin/forge/comments/60/edit?list=")
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    let log = Log::start();

    page.reload_only(&["recordNavigation"])
        .await
        .has_count("recordNavigation", 4);
    let queries = log.take();
    for sql in queries.iter().filter(|sql| sql.contains("from comments")) {
        assert!(
            sql.contains(" limit ") || sql.contains("id in (") || sql.contains("id = any("),
            "a query reads the whole list: {sql}"
        );
    }
    Ok(())
}

/// How many comments the policy was asked to let the user update, and whether it lets the page's own alone.
static ASKED: Mutex<Option<usize>> = Mutex::new(None);

async fn refuse_neighbours(_user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    if ability.name() != "CommentPolicy::update" {
        return Ok(None);
    }
    let mut asked = ASKED.lock().unwrap();
    let Some(count) = asked.as_mut() else {
        return Ok(None);
    };
    *count += 1;
    Ok((*count > 1).then_some(false))
}

fn refusing_neighbours() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().authorize_with(refuse_neighbours));
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = refusing_neighbours)]
async fn a_policy_that_refuses_each_neighbour_is_asked_about_a_hundred_on_each_side(
    app: Application,
) -> laravel::Result<()> {
    forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let mut comments = Vec::new();
    for _ in 0..300 {
        comments.push(create!(Comment::factory() { post: &post, status: CommentStatus::Pending }).await?);
    }
    let page = app
        .get(opened_from(
            &format!("/admin/forge/comments/{}/edit", comments[150].id),
            "tab=pending",
        ))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();

    *ASKED.lock().unwrap() = Some(0);
    let reloaded = page.reload_only(&["recordNavigation"]).await;
    let asked = ASKED.lock().unwrap().take();
    let navigation = &reloaded.page().props["recordNavigation"];
    assert_eq!(
        (&navigation["previous"], &navigation["next"]),
        (&Value::Null, &Value::Null)
    );
    assert_eq!(asked, Some(201));
    Ok(())
}
