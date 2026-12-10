//! A Hanoi newsroom: the panel speaks the staff member's language, or else the browser's, with the
//! demo's Vietnamese messages (`src/admin/mod.rs`, `resources/lang/halogen/vi.json`).

use app::admin::resources::{CategoryResource, CommentResource, StaffResource, SubscriberResource};
use app::models::{Category, Comment, Role, User};
use halogen::action::DeleteBulkAction;
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;

use crate::support::ActingAsStaff;
use crate::support::{draft, forge, pending_comment, staff};

const VIETNAMESE: &str = "vi-VN,vi;q=0.9,en;q=0.8";

#[laravel::test]
async fn a_vi_override_changes_the_toast(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let minh = create!(User::factory().has(User::publications, &forge).editor() { locale: "vi" }).await?;
    let linh = create!(User::factory().has(User::publications, &forge).editor() { locale: "en" }).await?;
    let section = |name: &str, slug: &str| FormData::new().set(Category::name, name).set(Category::slug, slug);

    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("Tin tức", "tin-tuc"))
        .acting_as_staff(&minh)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo category");
    app.halogen()
        .tenant(&forge)
        .update::<CategoryResource>("tin-tuc", section("Tin mới", "tin-tuc"))
        .acting_as_staff(&minh)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã lưu category");

    // The staff member's language wins over the browser's.
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("News", "news"))
        .acting_as_staff(&linh)
        .header("accept-language", VIETNAMESE)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Category created");
    Ok(())
}

#[laravel::test]
async fn a_bulk_delete_reports_its_counts_in_the_language(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = create!(User::factory().has(User::publications, &forge).moderator() { locale: "vi" }).await?;
    let post = draft(&staff(Role::Author).await?, "Bài viết").await?;
    let comments: Vec<Comment> = vec![pending_comment(&post).await?, pending_comment(&post).await?];
    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<CommentResource, DeleteBulkAction>(comments.iter().map(|comment| comment.id), ())
        .acting_as_staff(&moderator)
        .from("/admin/forge/comments")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã xóa 2.");
    Ok(())
}

#[laravel::test]
async fn a_page_shares_its_locale_and_catalog(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let minh = create!(User::factory().has(User::publications, &forge).admin() { locale: "vi" }).await?;
    let page = app
        .halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_staff(&minh)
        .await
        .assert_halogen();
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

    let linh = create!(User::factory().has(User::publications, &forge).admin() { locale: "en" }).await?;
    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_staff(&linh)
        .header("accept-language", VIETNAMESE)
        .await
        .assert_halogen()
        .equals("panel.locale", "en");
    Ok(())
}

#[laravel::test]
async fn a_guest_gets_the_browsers_language(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let html = app
        .get("/admin/login")
        .header("accept-language", VIETNAMESE)
        .await
        .text();
    assert!(html.contains(r#"<html lang="vi" dir="ltr""#), "{html}");
    let html = app.get("/admin/login").header("accept-language", "fr-FR").await.text();
    assert!(html.contains(r#"<html lang="en" dir="ltr""#), "{html}");
    let html = app.get("/admin/login").await.text();
    assert!(html.contains(r#"<html lang="en" dir="ltr""#), "{html}");

    let editor = User::factory()
        .has(User::publications, &forge)
        .role(Role::Editor)
        .create()
        .await?;
    let response = app
        .post("/admin/login")
        .header("accept-language", "vi")
        .json(json!({ "email": editor.email, "password": "wrong" }))
        .await;
    response.assert_unprocessable();
    assert_eq!(
        response.json()["errors"]["email"][0],
        "Thông tin đăng nhập không khớp với dữ liệu của chúng tôi."
    );
    Ok(())
}

#[laravel::test]
async fn a_sign_up_sheet_imported_in_vietnamese_reports_in_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = create!(User::factory().has(User::publications, &forge).moderator() { locale: "vi" }).await?;
    let notifications = notification::fake();

    app.halogen()
        .tenant(&forge)
        .import::<SubscriberResource>("Email,First name\r\nlan@example.com,Lan\r\n", ImportMapping::new())
        .acting_as_staff(&moderator)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("toasts.0.title", "Đã bắt đầu nhập")
        .flash(
            "toasts.0.body",
            "Đang nhập 1 dòng. Bạn sẽ nhận được thông báo khi hoàn tất.",
        );
    // Vietnamese has no plural, so one row reads as any other count does.
    notifications.assert_database_notification_sent::<Notification>(&moderator, |notification| {
        notification.title == "Đã nhập xong" && notification.body.as_deref() == Some("Đã nhập 1 dòng.")
    });
    Ok(())
}

/// Every message of Halogen's catalog has its Vietnamese, so that no Vietnamese persona reads a half-English panel.
/// Vietnamese counts with `other` alone, so a message's `one` form needs none.
#[test]
fn the_vietnamese_catalog_words_every_message_of_halogens() {
    let read = |json: &str| serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(json).unwrap();
    let english = read(include_str!("../../../../crates/halogen/resources/lang/en.json"));
    let vietnamese = read(include_str!("../../resources/lang/halogen/vi.json"));
    let missing: Vec<&String> = english
        .keys()
        .filter(|key| !vietnamese.contains_key(*key))
        .filter(|key| match key.strip_suffix(".one") {
            Some(base) => !vietnamese.contains_key(&format!("{base}.other")),
            None => true,
        })
        .collect();
    assert!(missing.is_empty(), "resources/lang/halogen/vi.json lacks {missing:?}");
    let unknown: Vec<&String> = vietnamese.keys().filter(|key| !english.contains_key(*key)).collect();
    assert!(
        unknown.is_empty(),
        "resources/lang/halogen/vi.json words messages Halogen doesn't have: {unknown:?}"
    );
}
