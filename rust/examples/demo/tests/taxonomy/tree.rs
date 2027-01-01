//! Trees that The Forge's own two levels don't show: one of any depth, whose moves ask for the form
//! and its hooks, one of three levels that counts its positions down, and one with more sections
//! than a page holds.

use app::models::{Category, Publication, Role, User};
use app::policies::AdminPolicy;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};
use halogen::testing::assert_panel_boots;
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, Status};
use halogen_react::React;
use laravel::auth::{Access, policy};
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{forge, staff, version_tag};

pub struct MenuPolicy;

#[policy]
impl MenuPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, section: &Category) -> Access {
        if section.slug == "sealed" {
            Access::deny("Sealed")
        } else {
            Access::allow()
        }
    }

    pub fn delete(_user: &User, _section: &Category) -> bool {
        true
    }

    pub fn reorder(_user: &User) -> bool {
        true
    }
}

#[halogen::resource(model = Category, policy = MenuPolicy, user = User, tenant = Publication,
    tenant_ownership_relationship = Category::publication_id, slug = "sections")]
impl halogen::ResourceHooks for AnyDepthResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            Select::tree(Category::parent_id, Category::name, Category::parent_id).ignore_record(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((TextColumn::new(Category::name).searchable(),))
            .without_pagination()
            .default_sort(Category::position, SortDirection::Asc)
            .tree(Category::parent_id)
            .reorderable(Category::position)
    }

    async fn form_locked(section: &Category, _user: &User) -> Option<String> {
        (section.slug == "locked").then(|| "The section stays where it is".to_owned())
    }

    async fn before_save(section: &Category, _input: &(), _user: &User) -> laravel::Result<()> {
        if section.slug == "pinned" {
            laravel::abort!(409, "The section is pinned.");
        }
        Ok(())
    }

    async fn after_reorder(sections: &[Category], _user: &User) -> laravel::Result<()> {
        if sections.iter().any(|section| section.slug == "archive") {
            laravel::abort!(409, "The archive's menu keeps its order.");
        }
        Ok(())
    }
}

#[halogen::resource(model = Category, policy = MenuPolicy, user = User, tenant = Publication,
    tenant_ownership_relationship = Category::publication_id, slug = "sections")]
impl halogen::ResourceHooks for ThreeLevelsResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            Select::tree(Category::parent_id, Category::name, Category::parent_id).ignore_record(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((TextColumn::new(Category::name).searchable(),))
            .without_pagination()
            .default_sort(Category::position, SortDirection::Desc)
            .tree(Category::parent_id)
            .reorderable(Category::position)
            .reorder_direction(SortDirection::Desc)
            .max_depth(3)
    }
}

#[halogen::resource(model = Category, policy = MenuPolicy, user = User, tenant = Publication,
    tenant_ownership_relationship = Category::publication_id, slug = "sections")]
impl halogen::ResourceHooks for ShortPageResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            Select::tree(Category::parent_id, Category::name, Category::parent_id).ignore_record(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .paginated([2])
            .max_selectable_records(2)
            .columns((TextColumn::new(Category::name).searchable(),))
            .without_pagination()
            .default_sort(Category::position, SortDirection::Asc)
            .tree(Category::parent_id)
            .reorderable(Category::position)
    }
}

#[halogen::resource(model = Category, policy = MenuPolicy, user = User, tenant = Publication,
    tenant_ownership_relationship = Category::publication_id, slug = "sections")]
impl halogen::ResourceHooks for LooseFormResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            Select::tree(Category::parent_id, Category::name, Category::parent_id),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .columns((TextColumn::new(Category::name).searchable(),))
            .without_pagination()
            .default_sort(Category::position, SortDirection::Asc)
            .tree(Category::parent_id)
            .reorderable(Category::position)
    }
}

struct Menu;

impl PanelId for Menu {
    const ID: &'static str = "menu";
}

fn menu() -> Panel<User, Menu> {
    Panel::new(AdminPolicy::view_panel)
        .id::<Menu>()
        .path("/menu")
        .renderer::<React>()
        .tenant::<Publication>()
}

fn serving(panel: Panel<User, Menu>) -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(panel);
        })
        .create()
}

fn any_depth() -> Application {
    serving(menu().resource::<AnyDepthResource>())
}

fn three_levels() -> Application {
    serving(menu().resource::<ThreeLevelsResource>())
}

fn short_page() -> Application {
    serving(menu().resource::<ShortPageResource>())
}

async fn section(slug: &str, parent: Option<&Category>, position: i32) -> laravel::Result<Category> {
    create!(Category::factory() { name: slug, slug, parent_id: parent.map(|parent| parent.id), position })
        .recycle(&forge().await?)
        .await
}

/// The slugs under `parent`, or at the top for none, by their positions.
async fn under(parent: Option<&Category>) -> laravel::Result<Vec<String>> {
    let forge = forge().await?;
    let query = Category::query().filter(Category::publication_id.eq(forge.id));
    let query = match parent {
        Some(parent) => query.filter(Category::parent_id.eq(parent.id)),
        None => query.filter(Category::parent_id.is_null()),
    };
    let sections = query.order_by(Category::position).get().await?;
    Ok(sections.into_iter().map(|section| section.slug).collect())
}

#[laravel::test(app = three_levels)]
async fn a_move_refuses_a_place_that_the_tree_lacks(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let a = section("a", None, 2).await?;
    let b = section("b", Some(&a), 1).await?;
    let c = section("c", Some(&b), 1).await?;
    let other = section("other", None, 1).await?;
    let below = section("below", Some(&other), 1).await?;
    let menu = app.halogen().panel::<Menu>().tenant(&forge);

    for (key, parent, before) in [
        ("a", Some("a"), None),
        ("a", Some("c"), None),
        ("other", Some("b"), None),
        ("below", Some("c"), None),
        ("other", None, Some("c")),
        ("other", None, Some("other")),
    ] {
        menu.move_record::<ThreeLevelsResource>(key, parent, before)
            .acting_as(&editor)
            .from("/menu/forge/sections")
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Danger, "The list changed since it loaded. Reorder it again.");
        assert_eq!(under(None).await?, ["other", "a"], "{key} under {parent:?}");
        assert_eq!(under(Some(&other)).await?, ["below"], "{key} under {parent:?}");
        assert_eq!(under(Some(&c)).await?, [""; 0], "{key} under {parent:?}");
    }

    // The list counts the positions down, so the first of the two holds the highest.
    menu.move_record::<ThreeLevelsResource>("other", Some("a"), Some("b"))
        .acting_as(&editor)
        .await
        .assert_redirect();
    assert_eq!(under(Some(&a)).await?, ["b", "other"]);
    assert_eq!(Category::find_or_fail(below.id).await?.parent_id, Some(other.id));
    Ok(())
}

#[laravel::test(app = any_depth)]
async fn a_tree_without_a_most_takes_a_section_at_any_depth_but_under_its_own(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mut above = section("first", None, 1).await?;
    let first = above.id;
    for slug in ["second", "third", "fourth"] {
        above = section(slug, Some(&above), 1).await?;
    }
    let last = section("last", None, 2).await?;
    let menu = app.halogen().panel::<Menu>().tenant(&forge);

    menu.move_record::<AnyDepthResource>("last", Some("fourth"), None)
        .acting_as(&editor)
        .await
        .assert_redirect();
    assert_eq!(under(Some(&above)).await?, ["last"]);

    // The form refuses the loop too, however deep the section is.
    menu.update::<AnyDepthResource>(
        "first",
        FormData::new()
            .set(Category::name, "First")
            .set(Category::parent_id, Some(last.id)),
    )
    .acting_as(&editor)
    .header("accept", "application/json")
    .await
    .assert_unprocessable()
    .assert_invalid(&["parent_id"]);
    menu.move_record::<AnyDepthResource>("first", Some("last"), None)
        .acting_as(&editor)
        .await
        .assert_redirect();
    assert_eq!(Category::find_or_fail(first).await?.parent_id, None);
    Ok(())
}

#[laravel::test(app = any_depth)]
async fn another_parent_asks_for_update_and_for_the_form(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = section("news", None, 1).await?;
    for (position, slug) in (2..).zip(["sealed", "locked", "pinned"]) {
        section(slug, None, position).await?;
    }
    let menu = app.halogen().panel::<Menu>().tenant(&forge);

    menu.move_record::<AnyDepthResource>("sealed", None, Some("news"))
        .acting_as(&editor)
        .await
        .assert_redirect();
    assert_eq!(under(None).await?, ["sealed", "news", "locked", "pinned"]);
    for (key, status) in [("sealed", 403), ("locked", 409), ("pinned", 409)] {
        menu.move_record::<AnyDepthResource>(key, Some("news"), None)
            .acting_as(&editor)
            .await
            .assert_status(status);
    }
    assert_eq!(under(Some(&news)).await?, [""; 0]);
    Ok(())
}

#[laravel::test(app = any_depth)]
async fn a_move_that_a_hook_refuses_leaves_the_parent_too(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = section("news", None, 1).await?;
    section("archive", Some(&news), 1).await?;
    let opinion = section("opinion", None, 2).await?;

    app.halogen()
        .panel::<Menu>()
        .tenant(&forge)
        .move_record::<AnyDepthResource>("opinion", Some("news"), Some("archive"))
        .acting_as(&editor)
        .await
        .assert_status(409);
    assert_eq!(under(Some(&news)).await?, ["archive"]);
    assert_eq!(Category::find_or_fail(opinion.id).await?.parent_id, None);
    Ok(())
}

#[laravel::test(app = any_depth)]
async fn a_move_of_a_section_that_changed_since_writes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = section("news", None, 1).await?;
    section("opinion", None, 2).await?;
    let menu = app.halogen().panel::<Menu>().tenant(&forge);
    assert!(
        menu.index::<AnyDepthResource>()
            .acting_as(&editor)
            .await
            .assert_halogen()
            .prop("recordVersions.opinion")
            .is_some()
    );

    menu.versions([("opinion", version_tag("opinion", "2001-01-01T00:00:00Z"))])
        .move_record::<AnyDepthResource>("opinion", Some("news"), None)
        .acting_as(&editor)
        .from("/menu/forge/sections")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The category has changed. Reload and try again.");
    assert_eq!(under(Some(&news)).await?, [""; 0]);
    Ok(())
}

#[laravel::test(app = any_depth)]
async fn a_part_of_the_list_or_another_order_has_no_tree(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = section("news", None, 1).await?;
    section("releases", Some(&news), 1).await?;
    let menu = app.halogen().panel::<Menu>().tenant(&forge);

    menu.index::<AnyDepthResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .equals("recordParents", json!({ "releases": "news" }));
    menu.search("e")
        .index::<AnyDepthResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .equals("recordParents", json!(null));
    Ok(())
}

#[laravel::test(app = short_page)]
async fn more_sections_than_a_page_holds_have_no_tree(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let news = section("news", None, 1).await?;
    section("releases", Some(&news), 1).await?;
    let menu = app.halogen().panel::<Menu>().tenant(&forge);

    for (added, parents) in [(None, json!({ "releases": "news" })), (Some("opinion"), json!(null))] {
        if let Some(slug) = added {
            section(slug, None, 2).await?;
        }
        menu.index::<ShortPageResource>()
            .acting_as(&editor)
            .await
            .assert_halogen()
            .equals("recordParents", parents);
    }
    Ok(())
}

#[test]
#[should_panic(expected = "its table's `tree(..)` writes `parent_id` through the form's field of the same column")]
fn a_tree_moves_only_by_a_tree_select_that_leaves_the_record_out() {
    assert_panel_boots(&menu().resource::<LooseFormResource>());
}
