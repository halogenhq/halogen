use app::admin::resources::{AnnouncementResource, CategoryResource, PostResource};
use app::models::{Post, User};
use halogen::ResourcePage;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::url::to;

#[laravel::test]
async fn a_table_sends_its_default_sort_and_whether_to_create_another(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.halogen()
        .index::<AnnouncementResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals(
            "resource.table.defaultSort",
            json!({ "column": "created_at", "descending": true }),
        )
        .equals("resource.table.createAnother", true);
    app.halogen()
        .create::<CategoryResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .missing("resource.table.defaultSort")
        .missing("resource.table.createAnother");
    Ok(())
}

#[laravel::test]
async fn resource_pages_have_typed_urls(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = create!(Post::factory() { user: &author }).await?;
    let panel = app.halogen::<User>();
    let url = |page: ResourcePage<'_, i64>| page.url::<User>("posts");

    assert_eq!(url(ResourcePage::Index)?, to(&panel.index_url::<PostResource>()));
    assert_eq!(url(ResourcePage::Create)?, to(&panel.create_url::<PostResource>()));
    assert_eq!(
        url(ResourcePage::Edit(&post.id))?,
        to(&panel.edit_url::<PostResource>(post.id))
    );
    assert_eq!(
        url(ResourcePage::View(&post.id))?,
        to(&format!("/admin/posts/{}", post.id))
    );
    assert_eq!(
        ResourcePage::<str>::Edit("a/b c").url::<User>("categories")?,
        to("/admin/categories/a%2Fb%20c/edit")
    );
    Ok(())
}

#[laravel::test]
async fn a_prefetch_isnt_the_page_a_guest_returns_to(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let prefetch = app
        .halogen::<User>()
        .index::<PostResource>()
        .header("purpose", "prefetch")
        .await;
    prefetch.assert_redirect_to("/admin/login");
    app.post("/admin/login")
        .with_cookies_from(&prefetch)
        .json(json!({ "email": user.email, "password": "password" }))
        .await
        .assert_redirect_to("/admin");
    Ok(())
}

#[laravel::test]
async fn a_list_without_a_sort_is_sorted_by_default(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let announcements = app.halogen::<User>();

    announcements
        .index::<AnnouncementResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("query.sort", "created_at")
        .equals("query.descending", true)
        .equals("recordUrls", json!({}));
    app.halogen::<User>()
        .sort("title")
        .index::<AnnouncementResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("query.sort", "title")
        .equals("query.descending", false);
    Ok(())
}

#[laravel::test]
async fn create_another_returns_to_a_blank_create_form(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;

    app.post("/admin/posts?_another=1")
        .json(json!({ "user_id": author.id, "title": "One of many" }))
        .acting_as(&author)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Create")
        .assert_notified(halogen::Status::Success, "Created.");
    app.assert_database_has("posts", json!({ "title": "One of many" }))
        .await;
    Ok(())
}
