use app::admin::resources::{PostResource, UserResource};
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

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
async fn pages_receive_only_the_attributes_they_show(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let tess = create!(User::factory() { name: "Tess", email: "tess@example.com", api_token: "tok_secret" }).await?;

    let index = app
        .halogen()
        .search("tess@example.com")
        .index::<UserResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    index
        .has_count("records.data", 1)
        .equals("records.data.0.email", "tess@example.com")
        .missing("records.data.0.api_token")
        .assert_count_table_records(1);
    assert_eq!(
        attributes(index.prop("records.data.0")),
        ["created_at", "email", "id", "name"],
        "the route key, the title and the table's columns"
    );

    let edit = app
        .halogen()
        .edit::<UserResource>(tess.id)
        .acting_as(&admin)
        .await
        .assert_halogen();
    edit.equals("record.name", "Tess").missing("record.api_token");
    assert_eq!(
        attributes(edit.prop("record")),
        ["email", "id", "name", "version"],
        "the form's fields, without the passwords, and the record's version"
    );

    let post = create!(Post::factory() { user: &admin, title: "Hello", body: "Long text" }).await?;
    let index = app
        .halogen()
        .index::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    index.equals("records.data.0.title", "Hello");
    assert_eq!(
        attributes(index.prop("records.data.0")),
        [
            "canonical_url",
            "comments_count",
            "cover",
            "created_at",
            "id",
            "published",
            "published_at",
            "reading_time",
            "slug",
            "status",
            "title",
            "user__name"
        ]
    );

    let edit = app
        .halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&admin)
        .await
        .assert_halogen();
    edit.equals("record.body", "Long text")
        .equals("record.user_id", admin.id)
        .has("record.created_at")
        .missing("record.slug")
        .missing("record.updated_at");
    Ok(())
}

#[laravel::test]
async fn a_secret_behind_a_password_input_never_reaches_the_edit_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let tess = create!(User::factory() { recovery_code: "rc_secret" }).await?;

    let edit = app
        .halogen()
        .edit::<UserResource>(tess.id)
        .acting_as(&admin)
        .await
        .assert_halogen();
    assert_eq!(edit.form_field("recovery_code")["type"], json!("password"));
    edit.missing("record.recovery_code");

    // A blank password input keeps the secret, and a filled one replaces it.
    let update = |recovery_code: &'static str| {
        app.halogen()
            .update::<UserResource>(
                tess.id,
                FormData::new()
                    .set(User::name, &tess.name)
                    .set(User::email, &tess.email)
                    .set(User::recovery_code, recovery_code),
            )
            .acting_as(&admin)
    };
    update("")
        .await
        .assert_redirect_to(format!("/admin/users/{}/edit", tess.id));
    assert_eq!(
        User::find_or_fail(tess.id).await?.recovery_code.as_deref(),
        Some("rc_secret")
    );
    update("rc_rotated")
        .await
        .assert_redirect_to(format!("/admin/users/{}/edit", tess.id));
    assert_eq!(
        User::find_or_fail(tess.id).await?.recovery_code.as_deref(),
        Some("rc_rotated")
    );
    Ok(())
}

#[laravel::test]
async fn the_list_tells_what_the_user_may_do_to_each_record(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let locked = create!(User::factory() { email: "lee@locked.test" }).await?;

    app.halogen()
        .index::<UserResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals(&format!("can.{}", ann.id), ["view", "update"])
        .equals(&format!("can.{}", bob.id), ["view", "update", "delete"])
        .equals(&format!("can.{}", locked.id), ["delete"]);

    let draft = create!(Post::factory() { user: &ann }).await?;
    let published = create!(Post::factory().published() { user: &ann }).await?;
    let bobs = create!(Post::factory() { user: &bob }).await?;
    let page = app
        .halogen()
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen();
    page.equals(&format!("can.{}", draft.id), ["view", "update", "delete"])
        .equals(&format!("can.{}", published.id), ["view", "update"])
        .equals(&format!("can.{}", bobs.id), Vec::<&str>::new());
    assert_eq!(
        page.prop("can").and_then(Value::as_object).map(|can| can.len()),
        Some(3)
    );
    Ok(())
}

#[laravel::test]
async fn relationship_filters_offer_only_the_records_the_user_may_see(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { name: "Zoe Admin" }).await?;
    let guest = create!(User::factory() { name: "Gus Guest", email: "gus@guest.test" }).await?;
    create!(Post::factory() { user: &guest, title: "By Gus" }).await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("resource.table.filters.2.name", "user")
        .equals(&format!("resource.table.filters.2.options.{}", guest.id), "Gus Guest");

    // The guest may list posts but not users, so the author filter names no one.
    let page = app
        .halogen()
        .index::<PostResource>()
        .acting_as(&guest)
        .await
        .assert_halogen();
    page.equals("resource.table.filters.2.name", "user")
        .equals("resource.table.filters.2.relationship.titleAttribute", "name")
        .equals("resource.table.filters.2.options", json!({}))
        .assert_count_table_records(1);

    // The form's author select is unchanged: its options still come from the endpoint, which
    // denies the guest.
    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&guest)
        .await
        .assert_halogen();
    assert_eq!(
        create.form_field("user_id")["relationship"],
        json!({ "titleAttribute": "name" })
    );
    assert!(create.form_field("user_id").get("options").is_none());
    app.halogen()
        .options::<PostResource>("user_id")
        .acting_as(&guest)
        .await
        .assert_forbidden();
    Ok(())
}
