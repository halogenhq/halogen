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
