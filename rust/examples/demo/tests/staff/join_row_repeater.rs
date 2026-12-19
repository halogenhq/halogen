//! A repeater over a `#[belongs_to_many]` relation's join rows, which The Forge places nowhere: Staff → Beats edits a
//! beat's lead and start through its manager's join-row form. A desk panel of this test's own lists the staff with
//! their beats in their form, each item a section and its join row, which a save syncs inside its transaction.

use app::models::{Beat, Category, User};
use halogen::form::{DatePicker, Form, Repeater, TextInput, Toggle};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, any_user};
use halogen_react::React;
use laravel::model::{create, joined};
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::json;

use crate::support::forge;

/// Whoever signs in plans the desks.
pub struct DeskPolicy;

impl DeskPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _member: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _member: &User) -> bool {
        true
    }

    pub fn delete(_user: &User, _member: &User) -> bool {
        false
    }
}

/// The sections, which anyone who signs in may list, so that a beat chooses one.
pub struct SectionPolicy;

impl SectionPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _section: &Category) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _section: &Category) -> bool {
        false
    }

    pub fn delete(_user: &User, _section: &Category) -> bool {
        false
    }
}

#[halogen::resource(model = User, policy = DeskPolicy, user = User, slug = "desks", without_tenant_scope)]
impl halogen::ResourceHooks for DeskResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required(),
            Repeater::belongs_to_many(User::categories, Category::name)
                .related_label("Section")
                .schema(|beat: Form<Beat>| {
                    beat.components((Toggle::new(Beat::lead_editor), DatePicker::new(Beat::since)))
                }),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name),))
    }
}

#[halogen::resource(model = Category, policy = SectionPolicy, user = User, slug = "sections", without_tenant_scope)]
impl halogen::ResourceHooks for SectionResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}

/// The desks' panel, beside the staff's and the contributors'.
pub struct Desks;

impl PanelId for Desks {
    const ID: &'static str = "desks";
}

fn with_desks() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Desks>()
                    .path("desks")
                    .renderer::<React>()
                    .resource::<DeskResource>()
                    .resource::<SectionResource>(),
            );
        })
        .create()
}

#[laravel::test(app = with_desks)]
async fn a_save_syncs_the_links_and_writes_each_join_row(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let member = create!(User::factory() { name: "Mai Tran" }).await?;
    let news = create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;
    let releases = create!(Category::factory() { name: "Releases", slug: "releases" })
        .recycle(&forge)
        .await?;
    let guides = create!(Category::factory() { name: "Guides", slug: "guides" })
        .recycle(&forge)
        .await?;
    member
        .categories()
        .attach([
            (
                &news,
                joined!(Beat {
                    lead_editor: true,
                    since: Some(civil::date(2024, 3, 1))
                }),
            ),
            (
                &releases,
                joined!(Beat {
                    lead_editor: false,
                    since: None
                }),
            ),
        ])
        .await?;
    let desks = || app.halogen::<User>().panel::<Desks>();

    // Each item is a section and its join row, headed by the section's select.
    let edit = desks()
        .edit::<DeskResource>(member.id)
        .acting_as(&member)
        .await
        .assert_halogen();
    edit.component("Halogen/Resources/Edit")
        .equals(
            "record.categories",
            json!([
                { "id": news.id, "lead_editor": true, "since": "2024-03-01" },
                { "id": releases.id, "lead_editor": false, "since": null },
            ]),
        )
        .equals("resource.form.components.1.children.0.name", "id")
        .equals("resource.form.components.1.children.0.label", "Section")
        .equals("resource.form.components.1.children.1.name", "lead_editor");

    // A save keeps News with another start, drops Releases and adds Guides.
    desks()
        .update_raw::<DeskResource>(
            member.id,
            json!({
                "name": "Mai Tran",
                "categories": [
                    { "id": news.id, "lead_editor": false, "since": "2025-01-15" },
                    { "id": guides.id, "lead_editor": true, "since": null },
                ],
            }),
        )
        .acting_as(&member)
        .await
        .assert_redirect();
    let rows = member
        .categories()
        .joined()
        .query(|query| query.order_by(Category::name))
        .get()
        .await?;
    let rows: Vec<(&str, bool, Option<civil::Date>)> = rows
        .iter()
        .map(|row| (row.name.as_str(), row.join.lead_editor, row.join.since))
        .collect();
    assert_eq!(
        rows,
        [("Guides", true, None), ("News", false, Some(civil::date(2025, 1, 15)))]
    );
    Ok(())
}

#[laravel::test(app = with_desks)]
async fn an_item_chooses_a_section_once_and_one_that_exists(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let member = create!(User::factory() { name: "Mai Tran" }).await?;
    let news = create!(Category::factory() { name: "News", slug: "news" })
        .recycle(&forge)
        .await?;
    let desks = || app.halogen::<User>().panel::<Desks>();
    let save = |categories: serde_json::Value| {
        desks()
            .update_raw::<DeskResource>(member.id, json!({ "name": "Mai Tran", "categories": categories }))
            .header("accept", "application/json")
            .acting_as(&member)
    };

    save(json!([{ "id": news.id }, { "id": news.id }]))
        .await
        .assert_invalid(&["categories.1.id"]);
    save(json!([{ "id": news.id + 1000 }]))
        .await
        .assert_invalid(&["categories.0.id"]);
    save(json!([{ "id": news.id, "since": "next spring" }]))
        .await
        .assert_invalid(&["categories.0.since"]);
    assert!(member.categories().get().await?.is_empty());
    Ok(())
}
