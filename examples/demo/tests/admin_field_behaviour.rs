use app::admin::resources::{CategoryResource, PostResource};
use app::models::{Post, User};
use halogen::json::Value;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

/// The names of the page's form fields, inside layouts or not.
fn field_names(page: &AssertableHalogenPage) -> Vec<String> {
    fn walk(components: &Value, names: &mut Vec<String>) {
        for component in components.as_array().into_iter().flatten() {
            if let Some(name) = component["name"].as_str() {
                names.push(name.to_owned());
            }
            walk(&component["children"], names);
        }
    }
    let mut names = Vec::new();
    walk(page.prop("resource.form.components").expect("a form"), &mut names);
    names
}

#[laravel::test]
async fn a_disabled_field_shows_its_value_but_is_never_written(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let imported =
        create!(Post::factory() { user: &author, title: "Imported", canonical_url: "https://old.test/a" }).await?;

    let edit = app
        .halogen()
        .edit::<PostResource>(imported.id)
        .acting_as(&author)
        .await
        .assert_halogen();
    let canonical = edit.form_field("canonical_url");
    assert_eq!(
        (&canonical["disabled"], &canonical["hint"], &canonical["hintIcon"]),
        (&json!(true), &json!("Set on import"), &json!("lock"))
    );
    edit.equals("record.canonical_url", "https://old.test/a");

    app.halogen()
        .update::<PostResource>(
            imported.id,
            json!({ "title": "Imported", "canonical_url": "not a url, and never checked" }),
        )
        .acting_as(&author)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", imported.id));
    let reloaded = Post::find_or_fail(imported.id).await?;
    assert_eq!(reloaded.canonical_url.as_deref(), Some("https://old.test/a"));

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    assert_eq!(create.form_field("canonical_url")["hiddenOn"], json!(["create"]));
    app.halogen()
        .store::<PostResource>(json!({ "user_id": author.id, "title": "Fresh", "canonical_url": "https://evil.test" }))
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let fresh = Post::first_where(Post::title.eq("Fresh")).await?.expect("created");
    assert_eq!(fresh.canonical_url, None);
    Ok(())
}

#[laravel::test]
async fn a_field_hidden_from_a_user_is_left_out_of_their_pages_and_never_validated_nor_written(
    app: Application,
) -> laravel::Result<()> {
    let editor = User::factory().create().await?;
    let contributor = create!(User::factory() { email: "cody@contributor.test" }).await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&contributor)
        .await
        .assert_halogen();
    assert!(
        !field_names(&create).contains(&"featured".to_owned()),
        "{:?}",
        field_names(&create)
    );
    let editors = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen();
    assert!(field_names(&editors).contains(&"featured".to_owned()));

    app.halogen()
        .store::<PostResource>(json!({ "user_id": contributor.id, "title": "Pinned?", "featured": "not a boolean" }))
        .acting_as(&contributor)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Pinned?")).await?.expect("created");
    assert!(!post.featured, "the field is neither validated nor written");

    let post = create!(Post::factory() { user: &contributor, title: "Featured", featured: true }).await?;
    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&contributor)
        .await
        .assert_halogen()
        .missing("record.featured");
    app.halogen()
        .update::<PostResource>(post.id, json!({ "title": "Featured", "featured": false }))
        .acting_as(&contributor)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert!(Post::find_or_fail(post.id).await?.featured, "the column is unchanged");
    Ok(())
}

#[laravel::test]
async fn a_field_a_user_may_not_change_is_read_only_and_never_written(app: Application) -> laravel::Result<()> {
    let contributor = create!(User::factory() { email: "cody@contributor.test" }).await?;
    let post = create!(Post::factory() { user: &contributor, title: "Reviewed", reviewer_id: contributor.id }).await?;

    let edit = app
        .halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&contributor)
        .await
        .assert_halogen();
    assert_eq!(edit.form_field("reviewer_id")["readOnly"], json!(true));
    edit.equals("record.reviewer_id", contributor.id);

    app.halogen()
        .update::<PostResource>(post.id, json!({ "title": "Reviewed", "reviewer_id": null }))
        .acting_as(&contributor)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(Post::find_or_fail(post.id).await?.reviewer_id, Some(contributor.id));
    // A read-only select shows its choice from the option labels, so its options stay closed.
    app.halogen()
        .options::<PostResource>("reviewer_id")
        .acting_as(&contributor)
        .await
        .assert_forbidden();

    let owner = User::factory().create().await?;
    let owned = create!(Post::factory() { user: &owner, title: "Owned" }).await?;
    let edit = app
        .halogen()
        .edit::<PostResource>(owned.id)
        .acting_as(&owner)
        .await
        .assert_halogen();
    assert!(edit.form_field("reviewer_id").get("readOnly").is_none());
    app.halogen()
        .options::<PostResource>("reviewer_id")
        .acting_as(&owner)
        .await
        .assert_ok();
    app.halogen()
        .update::<PostResource>(owned.id, json!({ "title": "Owned", "reviewer_id": owner.id }))
        .acting_as(&owner)
        .await
        .assert_redirect_to(format!("/admin/posts/{}/edit", owned.id));
    assert_eq!(Post::find_or_fail(owned.id).await?.reviewer_id, Some(owner.id));
    Ok(())
}

#[laravel::test]
async fn a_slug_derives_from_the_name_in_the_browser(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<CategoryResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let slug = create.form_field("slug");
    assert_eq!(slug["deriveFrom"], json!({ "field": "name", "using": "slug" }));
    assert_eq!(slug["hint"], "Follows the name until you edit it");
    Ok(())
}
