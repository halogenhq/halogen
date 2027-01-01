//! The order of the website's menu, which the staff keep by dragging the sections in the tree of the
//! Categories list, and that of a list without a tree: every section of the title takes a place, and a
//! list that changed since it loaded writes nothing.

use std::sync::{Arc, Mutex};

use app::admin::resources::CategoryResource;
use app::models::{Category, CategoryPolicy, Publication, Role, User};
use app::policies::AdminPolicy;
use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, Status};
use halogen_react::React;
use laravel::broadcast;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

const LIST: &str = "/admin/forge/categories";

#[laravel::test]
async fn a_move_tells_the_open_lists_of_every_section_it_placed_in_one_event(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mut sections = Vec::new();
    for (position, slug) in (1..).zip(["news", "events", "opinion"]) {
        sections.push(
            create!(Category::factory() { name: slug, slug, position })
                .recycle(&forge)
                .await?
                .id,
        );
    }
    let broadcasts = broadcast::fake();

    app.halogen()
        .tenant(&forge)
        .move_record::<CategoryResource>("opinion", None, Some("news"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    let told = broadcasts.broadcast_named("RecordsChanged");
    assert_eq!(
        told.len(),
        1,
        "{:#?}",
        told.iter().map(|sent| &sent.payload).collect::<Vec<_>>()
    );
    let mut keys: Vec<i64> = serde_json::from_value(told[0].payload["keys"].clone())?;
    keys.sort_unstable();
    sections.sort_unstable();
    assert_eq!(keys, sections);
    Ok(())
}

#[laravel::test]
async fn a_move_writes_one_statement_and_logs_the_section_that_moved_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let ran = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&ran);
    laravel::db::listen(move |query| {
        let sql = query.sql.to_lowercase().replace(['"', '`'], "");
        seen.lock().unwrap().push(sql);
    });
    let mut position = 0;
    for more in [3, 20] {
        for _ in 0..more {
            position += 1;
            let slug = format!("section-{position}");
            create!(Category::factory() { name: &slug, slug: &slug, position })
                .recycle(&forge)
                .await?;
        }
        let last = format!("section-{position}");
        let first = Category::query()
            .filter(Category::publication_id.eq(forge.id))
            .order_by(Category::position)
            .first_or_fail()
            .await?;
        ran.lock().unwrap().clear();
        app.halogen()
            .tenant(&forge)
            .move_record::<CategoryResource>(last.as_str(), None, Some(first.slug.as_str()))
            .acting_as_past_challenge(&editor)
            .await
            .assert_redirect();
        let ran = ran.lock().unwrap();
        let writes = |start: &str| ran.iter().filter(|sql| sql.starts_with(start)).count();
        assert_eq!(writes("update categories"), 1, "{ran:#?}");
        assert_eq!(writes("insert into activity_log"), 1, "{ran:#?}");
    }
    Ok(())
}

/// The 403 and the written order are the HTTP cases `lists/reorderings.json` and `lists/tree-moves.json`.
#[laravel::test]
async fn the_community_team_keeps_the_menus_order(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    for (position, slug) in (1..).zip(["news", "events"]) {
        create!(Category::factory() { name: slug, slug, position })
            .recycle(&forge)
            .await?;
    }

    // The list shows the order already, so it comes back without a toast.
    app.halogen()
        .tenant(&forge)
        .move_record::<CategoryResource>("events", None, Some("news"))
        .acting_as_past_challenge(&moderator)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .equals("records.data.0.slug", "events")
        .equals("resource.table.reorderable", true)
        .missing_flash("toasts");
    app.halogen()
        .tenant(&forge)
        .index::<CategoryResource>()
        .acting_as_past_challenge(&staff(Role::Author).await?)
        .await
        .assert_halogen()
        .missing("resource.table.reorderable");
    Ok(())
}

struct Menu;

impl PanelId for Menu {
    const ID: &'static str = "menu";
}

#[derive(Default)]
struct Positions {
    before: Mutex<Vec<(String, i32)>>,
    after: Mutex<Vec<(String, i32)>>,
}

fn positions(sections: &[Category]) -> Vec<(String, i32)> {
    sections
        .iter()
        .map(|section| (section.slug.clone(), section.position))
        .collect()
}

#[halogen::resource(model = Category, policy = CategoryPolicy, user = User, tenant = Publication,
    tenant_ownership_relationship = Category::publication_id, slug = "sections")]
impl halogen::ResourceHooks for SectionResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((TextColumn::new(Category::name),))
            .without_pagination()
            .default_sort(Category::position, SortDirection::Asc)
            .reorderable(Category::position)
    }

    async fn before_reorder(records: &[Category], _user: &User) -> laravel::Result<()> {
        *laravel::resolve::<Positions>().await?.before.lock().unwrap() = positions(records);
        Ok(())
    }

    async fn after_reorder(records: &[Category], _user: &User) -> laravel::Result<()> {
        *laravel::resolve::<Positions>().await?.after.lock().unwrap() = positions(records);
        if records[0].slug == "opinion" {
            laravel::abort!(409, "Opinion cannot lead the menu.");
        }
        Ok(())
    }
}

#[halogen::resource(model = Category, policy = CategoryPolicy, user = User, tenant = Publication,
    tenant_ownership_relationship = Category::publication_id, slug = "countdown")]
impl halogen::ResourceHooks for CountdownResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((TextColumn::new(Category::name),))
            .without_pagination()
            .default_sort(Category::position, SortDirection::Desc)
            .reorderable(Category::position)
            .reorder_direction(SortDirection::Desc)
    }

    async fn mutate_before_create(data: &mut FormData<Category>, _input: &(), _user: &User) -> laravel::Result<()> {
        if data.get(Category::slug).as_deref() == Some("pinned") {
            data.insert(Category::position, 9);
        }
        Ok(())
    }
}

fn with_menu() -> Application {
    app::testing::configure()
        .with_services(|app| {
            app.instance(Positions::default());
        })
        .with_providers(|providers| {
            providers.add(
                Panel::new(AdminPolicy::view_panel)
                    .id::<Menu>()
                    .path("/menu")
                    .renderer::<React>()
                    .tenant::<Publication>()
                    .resource::<SectionResource>()
                    .resource::<CountdownResource>(),
            );
        })
        .create()
}

#[laravel::test(app = with_menu)]
async fn a_list_that_changed_since_it_loaded_keeps_its_order(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    for (position, slug) in (1..).zip(["news", "events", "opinion"]) {
        create!(Category::factory() { name: slug, slug, position })
            .recycle(&forge)
            .await?;
    }
    let menu = app.halogen().panel::<Menu>().tenant(&forge);

    // Another editor added Opinion after this list loaded.
    menu.reorder::<SectionResource>(["events", "news"])
        .acting_as(&editor)
        .from("/menu/forge/sections")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The list changed since it loaded. Reorder it again.");
    app.assert_database_has("categories", json!({ "slug": "news", "position": 1 }))
        .await;
    app.assert_database_has("categories", json!({ "slug": "events", "position": 2 }))
        .await;

    // A section of another title, or one deleted since, names no section of this list.
    let anvil_news = create!(Category::factory() { name: "Anvil news", slug: "anvil-news" }).await?;
    menu.reorder::<SectionResource>(["opinion", "news", anvil_news.slug.as_str()])
        .acting_as(&editor)
        .await
        .assert_not_found();
    menu.reorder::<SectionResource>(["news", "news", "events"])
        .acting_as(&editor)
        .await
        .assert_unprocessable()
        .assert_invalid(&["keys"]);
    app.assert_database_has("categories", json!({ "slug": "opinion", "position": 3 }))
        .await;
    Ok(())
}

#[laravel::test(app = with_menu)]
async fn both_hooks_see_the_requested_order_and_a_refusal_rolls_it_back(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    for (position, slug) in (1..).zip(["news", "events", "opinion"]) {
        create!(Category::factory() { name: slug, slug, position })
            .recycle(&forge)
            .await?;
    }
    let menu = app.halogen().panel::<Menu>().tenant(&forge);
    let seen = app.resolve::<Positions>().await;
    menu.reorder::<SectionResource>(["events", "opinion", "news"])
        .acting_as(&editor)
        .await
        .assert_redirect();
    let order = [
        ("events".to_owned(), 1),
        ("opinion".to_owned(), 2),
        ("news".to_owned(), 3),
    ];
    assert_eq!(
        *seen.before.lock().unwrap(),
        [
            ("events".to_owned(), 2),
            ("opinion".to_owned(), 3),
            ("news".to_owned(), 1)
        ]
    );
    assert_eq!(*seen.after.lock().unwrap(), order);
    let stored = || {
        Category::query()
            .filter(Category::publication_id.eq(forge.id))
            .order_by(Category::position)
            .get()
    };
    assert_eq!(positions(&stored().await?), order);

    menu.reorder::<SectionResource>(["opinion", "news", "events"])
        .acting_as(&editor)
        .await
        .assert_status(409);
    assert_eq!(
        *seen.after.lock().unwrap(),
        [
            ("opinion".to_owned(), 1),
            ("news".to_owned(), 2),
            ("events".to_owned(), 3)
        ]
    );
    assert_eq!(positions(&stored().await?), order);
    Ok(())
}

#[laravel::test(app = with_menu)]
async fn a_new_section_comes_last_where_the_list_counts_down(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    for (position, slug) in (1..).zip(["events", "news"]) {
        create!(Category::factory() { name: slug, slug, position })
            .recycle(&forge)
            .await?;
    }
    for slug in ["opinion", "pinned"] {
        app.halogen()
            .panel::<Menu>()
            .tenant(&forge)
            .store::<CountdownResource>(FormData::new().set(Category::name, slug).set(Category::slug, slug))
            .acting_as(&editor)
            .await
            .assert_redirect();
    }

    let stored = Category::query()
        .filter(Category::publication_id.eq(forge.id))
        .order_by(Category::position)
        .get()
        .await?;
    let expected = [("opinion", 1), ("events", 2), ("news", 3), ("pinned", 9)];
    assert_eq!(
        positions(&stored),
        expected.map(|(slug, position)| (slug.to_owned(), position))
    );
    Ok(())
}
