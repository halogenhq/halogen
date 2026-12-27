//! The staff list: search, sort, filter and pages, what each role may do to each member, the
//! columns only admins see, the portrait that leads each member's card on a phone, and the records it projects.

use app::admin::resources::StaffResource;
use app::models::{Post, Role, User};
use halogen::Status;
use halogen::action::{DeleteAction, DeleteBulkAction};
use halogen::table::SortDirection;
use halogen::testing::AssertableHalogenPage;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{Masthead, anvil, forge, staff};

/// The names of the list's columns, as `user` receives them.
fn columns(page: &AssertableHalogenPage) -> Vec<String> {
    page.prop("resource.table.columns")
        .and_then(Value::as_array)
        .expect("the table's columns")
        .iter()
        .map(|column| column["name"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// The attributes of a projected record, sorted.
fn attributes(record: Option<&Value>) -> Vec<String> {
    let mut names: Vec<String> = record
        .and_then(Value::as_object)
        .expect("a record")
        .keys()
        .cloned()
        .collect();
    names.sort();
    names
}

#[laravel::test]
async fn staff_are_listed_with_search_sort_filter_and_pages(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin =
        create!(User::factory().has(User::publications, &forge).admin() { name: "Zelda", email: "zelda@example.com" })
            .await?;
    let ann =
        create!(User::factory().has(User::publications, &forge) { name: "Ann", email: "ann@example.com" }).await?;
    create!(User::factory().has(User::publications, &forge) { name: "Annie", email: "annie@example.com" }).await?;
    let anna = create!(User::factory().has(User::publications, &forge).unverified() { name: "Anna", email: "anna@example.com" }).await?;
    // Between "Anna" and "Ann" by name, so that "Ann" is on the second page of ten.
    for n in 0..9 {
        create!(User::factory().has(User::publications, &forge) { name: format!("Ann {n}"), email: format!("ann{n}@example.com") }).await?;
    }

    app.halogen()
        .tenant(&forge)
        .search("ann")
        .sort(User::name, SortDirection::Desc)
        .query([("page", "1")])
        .index::<StaffResource>()
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .resource::<StaffResource>()
        .equals("resource.modelLabel", "staff member")
        .equals("resource.pluralModelLabel", "staff")
        .assert_table_column_exists(User::email)
        .assert_table_filter_exists("verified")
        .equals("resource.table.filtersLayout", "dropdown")
        .assert_can_see_table_records([anna.id])
        .assert_can_not_see_table_records([ann.id, admin.id])
        .assert_count_table_records(12)
        .equals("records.data.0.name", "Annie")
        .equals("records.data.1.name", "Anna")
        .missing("records.data.0.password")
        .equals("query.sort", json!([{ "name": "name", "descending": true }]))
        .equals("canCreate", true);

    app.halogen()
        .tenant(&forge)
        .search("ann")
        .filter_named("verified", false)
        .index::<StaffResource>()
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([anna.id]);

    // A column that the table doesn't sort by is ignored.
    app.halogen()
        .tenant(&forge)
        .sort(User::password, SortDirection::Asc)
        .index::<StaffResource>()
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .equals("records.data.0.name", "Zelda");
    Ok(())
}

// No column of the list takes a place on the card, so the portrait takes the image's by default.
#[laravel::test]
async fn each_members_card_leads_with_their_portrait(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    app.get("/admin/forge/staff")
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .equals("resource.table.columns.0.name", "avatar")
        .equals("resource.table.columns.0.card", "image")
        .equals("resource.table.columns.1.card", "title");
    Ok(())
}

#[laravel::test]
async fn only_admins_see_what_the_magazine_paid_each_writer(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    let writer = create!(User::factory().has(User::publications, &forge).contributor() { name: "Freelancer" }).await?;
    create!(Post::factory() { user: &writer, fee: 1_500_000, reading_time: 4 })
        .recycle(&forge)
        .await?;
    create!(Post::factory() { user: &writer, fee: 500_000, reading_time: 7 })
        .recycle(&forge)
        .await?;
    // The Anvil paid for this one.
    create!(Post::factory() { user: &writer, fee: 900_000, reading_time: 30 })
        .recycle(&anvil().await?)
        .await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .search("Freelancer")
        .index::<StaffResource>()
        .acting_as_past_challenge(&masthead.admin)
        .await
        .assert_halogen();
    let shown = columns(&page);
    assert_eq!(
        shown,
        [
            "avatar",
            "name",
            "email",
            "role",
            "posts_count",
            "posts_sum_fee",
            "posts_avg_reading_time",
            "roles"
        ]
    );
    page.equals("records.data.0.posts_count", 2)
        .equals("records.data.0.posts_sum_fee", 2_000_000)
        .equals("records.data.0.posts_avg_reading_time", 5.5)
        .equals("records.data.0.role", "contributor")
        .equals("resource.table.columns.0.circular", true)
        .equals("resource.table.columns.0.decorative", true)
        .equals("resource.table.columns.0.defaultUrl", "/avatars/default.svg")
        .equals("resource.table.columns.5.numeric", json!({ "currency": "VND" }))
        .equals(
            "resource.table.columns.5.headerTooltip",
            "What the magazine paid for their posts",
        );

    for member in [&masthead.editor, &masthead.viewer] {
        let page = app
            .halogen()
            .tenant(&forge)
            .search("Freelancer")
            .index::<StaffResource>()
            .acting_as_past_challenge(member)
            .await
            .assert_halogen();
        assert!(!columns(&page).contains(&"posts_sum_fee".to_owned()));
        page.missing("records.data.0.posts_sum_fee");
    }
    Ok(())
}

#[laravel::test]
async fn the_list_tells_what_each_role_may_do_to_each_member(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    let colleague = staff(Role::Editor).await?;
    let (admin, editor) = (&masthead.admin, &masthead.editor);

    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(editor)
        .await
        .assert_halogen()
        .equals("canCreate", false)
        .equals(&format!("can.{}", editor.id), ["view", "update"])
        .equals(&format!("can.{}", colleague.id), ["view", "update"])
        .equals(&format!("can.{}", admin.id), ["view"]);
    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(admin)
        .await
        .assert_halogen()
        .equals("canCreate", true)
        .equals(&format!("can.{}", admin.id), ["view", "update"])
        .equals(&format!("can.{}", editor.id), ["view", "update", "delete"])
        .equals(
            "resource.table.toolbarActions.0.group.0.name",
            "download-fee-statements",
        )
        .equals("resource.table.toolbarActions.0.group.1.name", "delete")
        .equals(
            &format!("bulkActions.{}", editor.id),
            ["download-fee-statements", "delete", "assign-roles-in-bulk"],
        )
        .equals(
            &format!("bulkActions.{}", admin.id),
            ["download-fee-statements", "assign-roles-in-bulk"],
        );

    // Writers reach only their own record; moderators have no staff list.
    let author = &masthead.author;
    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(author)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([author.id]);
    app.halogen()
        .tenant(&forge)
        .show::<StaffResource>(editor.id)
        .acting_as_past_challenge(author)
        .await
        .assert_not_found();
    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(&masthead.moderator)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn staff_are_deleted_one_by_one_or_from_the_selection(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let leaving = staff(Role::Author).await?;
    let departed = staff(Role::Contributor).await?;

    // The policy denies it, so the row doesn't offer it: a forced request is forbidden.
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, DeleteAction>(admin.id, ())
        .acting_as_past_challenge(&admin)
        .from("/admin/forge/staff")
        .await
        .assert_forbidden();
    app.assert_database_has("users", json!({ "id": admin.id })).await;

    let deleted = app
        .halogen()
        .tenant(&forge)
        .call_action::<StaffResource, DeleteAction>(leaving.id, ())
        .acting_as_past_challenge(&admin)
        .await;
    deleted.assert_redirect_to("/admin/forge/staff");
    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(&admin)
        .with_cookies_from(&deleted)
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Staff member deleted")
        .assert_can_not_see_table_records([leaving.id]);
    app.assert_database_missing("users", json!({ "id": leaving.id })).await;
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, DeleteAction>(424242, ())
        .acting_as_past_challenge(&admin)
        .await
        .assert_not_found();

    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<StaffResource, DeleteBulkAction>([departed.id, admin.id], ())
        .acting_as_past_challenge(&admin)
        .from("/admin/forge/staff")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 1, skipped 1");
    app.assert_database_missing("users", json!({ "id": departed.id })).await;
    app.assert_database_has("users", json!({ "id": admin.id })).await;
    Ok(())
}

#[laravel::test]
async fn a_writer_with_posts_is_deleted_once_they_are_handed_over(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let writer = create!(User::factory().has(User::publications, &forge).author() { name: "Wren Writer" }).await?;
    let departed = staff(Role::Contributor).await?;
    let post = create!(Post::factory() { user: &writer }).recycle(&forge).await?;

    // `before_delete` halts the delete that would take their post with them.
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, DeleteAction>(writer.id, ())
        .acting_as_past_challenge(&admin)
        .from("/admin/forge/staff")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(
            Status::Danger,
            "Wren Writer still writes 1 posts. Hand them over before deleting them.",
        );
    app.assert_database_has("users", json!({ "id": writer.id })).await;
    app.assert_database_has("posts", json!({ "id": post.id })).await;

    // A bulk delete skips them, and deletes the others.
    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<StaffResource, DeleteBulkAction>([writer.id, departed.id], ())
        .acting_as_past_challenge(&admin)
        .from("/admin/forge/staff")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 1, skipped 1");
    app.assert_database_has("users", json!({ "id": writer.id })).await;
    app.assert_database_missing("users", json!({ "id": departed.id })).await;

    Post::find_or_fail(post.id).await?.update().user_id(admin.id).await?;
    app.halogen()
        .tenant(&forge)
        .call_action::<StaffResource, DeleteAction>(writer.id, ())
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect_to("/admin/forge/staff");
    app.assert_database_missing("users", json!({ "id": writer.id })).await;
    Ok(())
}

#[laravel::test]
async fn pages_receive_only_the_attributes_they_show(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let tess = create!(User::factory().has(User::publications, &forge) { name: "Tess", email: "tess@example.com", api_token: "tok_secret" }).await?;

    let index = app
        .halogen()
        .tenant(&forge)
        .search("tess@example.com")
        .index::<StaffResource>()
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen();
    index
        .has_count("records.data", 1)
        .equals("records.data.0.email", "tess@example.com")
        .missing("records.data.0.api_token")
        .missing("records.data.0.remember_token");
    assert_eq!(
        attributes(index.prop("records.data.0")),
        [
            "avatar",
            "email",
            "id",
            "name",
            "posts_avg_reading_time",
            "posts_count",
            "posts_sum_fee",
            "role",
            "roles"
        ],
        "the route key, the title and the table's columns"
    );

    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<StaffResource>(tess.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen();
    edit.equals("record.name", "Tess").missing("record.api_token");
    assert_eq!(
        attributes(edit.prop("record")),
        [
            "avatar",
            "bio",
            "categories",
            "email",
            "id",
            "multi_factor_authentication",
            "name",
            "role",
            "timezone",
            "version"
        ],
        "the form's fields and entries, without the passwords, and the record's version"
    );

    app.halogen()
        .tenant(&forge)
        .edit::<StaffResource>(tess.id)
        .acting_as_past_challenge(&staff(Role::Editor).await?)
        .await
        .assert_halogen()
        .equals("record.name", "Tess")
        .missing("record.api_token");
    Ok(())
}
