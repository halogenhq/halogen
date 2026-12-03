//! The demo panel adds Vietnamese messages and picks the locale from `Accept-Language`
//! (`src/admin/mod.rs`, `resources/lang/halogen/vi.json`).

use app::admin::resources::{PostResource, UserResource};
use app::models::{Post, User};
use halogen::Status;
use halogen::action::DeleteBulkAction;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

const VIETNAMESE: &str = "vi-VN,vi;q=0.9,en;q=0.8";

#[laravel::test]
async fn a_vi_override_changes_the_toast(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Xin chào"),
        )
        .acting_as(&author)
        .header("accept-language", VIETNAMESE)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo.");

    let post = create!(Post::factory() { user: &author }).await?;
    app.halogen()
        .update::<PostResource>(post.id, FormData::new().set(Post::title, "Đã sửa"))
        .acting_as(&author)
        .header("accept-language", VIETNAMESE)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã lưu.");

    app.halogen()
        .store::<PostResource>(FormData::new().set(Post::user_id, author.id).set(Post::title, "Hello"))
        .acting_as(&author)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Created.");
    Ok(())
}

#[laravel::test]
async fn a_bulk_delete_reports_its_counts_in_the_locale(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let posts = Post::factory().for_(Post::user, &author).count(2).create().await?;
    app.halogen()
        .call_bulk_action::<PostResource, DeleteBulkAction>(posts.iter().map(|post| post.id), ())
        .acting_as(&author)
        .header("accept-language", "vi")
        .from("/admin/posts")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã xóa 2.");
    Ok(())
}

#[laravel::test]
async fn a_page_shares_its_locale_and_catalog(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let index = app
        .halogen()
        .index::<UserResource>()
        .acting_as(&admin)
        .header("accept-language", VIETNAMESE)
        .await;
    let page = index.assert_halogen();
    page.equals("panel.locale", "vi");
    let translations = &page.page().props["translations"];
    assert_eq!(translations["resources.created"], "Đã tạo.");
    // A message that the Vietnamese catalog leaves out keeps its English one.
    assert_eq!(translations["table.filters.indicator"], ":label: :value");
    let once = &page.page().metadata.once_props;
    assert!(
        once.keys().any(|key| key.starts_with("halogen.translations.vi.")),
        "{once:?}"
    );

    app.halogen()
        .index::<UserResource>()
        .acting_as(&admin)
        .header("accept-language", "fr-FR")
        .await
        .assert_halogen()
        .equals("panel.locale", "en");
    Ok(())
}

#[laravel::test]
async fn the_root_view_follows_the_locale(app: Application) {
    let html = app.get("/admin/login").header("accept-language", "vi").await.text();
    assert!(html.contains(r#"<html lang="vi" dir="ltr""#), "{html}");

    let html = app.get("/admin/login").await.text();
    assert!(html.contains(r#"<html lang="en" dir="ltr""#), "{html}");
}

#[laravel::test]
async fn a_failed_login_is_reported_in_the_locale(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let response = app
        .post("/admin/login")
        .header("accept-language", "vi")
        .json(json!({ "email": user.email, "password": "wrong" }))
        .await;
    response.assert_unprocessable();
    assert_eq!(
        response.json()["errors"]["email"][0],
        "Thông tin đăng nhập không khớp với dữ liệu của chúng tôi."
    );
    Ok(())
}
