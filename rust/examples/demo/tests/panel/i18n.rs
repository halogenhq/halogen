//! A Hanoi newsroom with staff away from it: the panel speaks the staff member's language, or else
//! the browser's, with the demo's Vietnamese messages (`src/admin/mod.rs`,
//! `resources/lang/halogen/vi.json`), and shows times in Hanoi's zone or in the staff member's own,
//! which its pages share for the renderer to format them in.

use app::admin::resources::{CategoryResource, StaffResource, SubscriberResource};
use app::models::{Category, Role, User};
use halogen::testing::ImportMapping;
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::model::create;
use laravel::notification;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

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
        .acting_as_past_challenge(&minh)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo chuyên mục");
    app.halogen()
        .tenant(&forge)
        .update::<CategoryResource>("tin-tuc", section("Tin mới", "tin-tuc"))
        .acting_as_past_challenge(&minh)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã lưu chuyên mục");

    // The staff member's language wins over the browser's.
    app.halogen()
        .tenant(&forge)
        .store::<CategoryResource>(section("News", "news"))
        .acting_as_past_challenge(&linh)
        .header("accept-language", VIETNAMESE)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Category created");
    Ok(())
}

#[laravel::test]
async fn a_page_names_its_locale_and_the_module_of_its_messages(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let minh = create!(User::factory().has(User::publications, &forge).admin() { locale: "vi" }).await?;
    let page = app
        .halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(&minh)
        .await
        .assert_halogen();
    page.equals("panel.locale", "vi");
    let url = page
        .prop("panel.catalogUrl")
        .and_then(|url| url.as_str())
        .expect("a URL")
        .to_owned();
    assert!(url.starts_with("/admin/lang/vi.js?id="), "{url}");

    // Anyone loads it, and the browser keeps it until a message changes its hash.
    let module = app.get(&url).header("accept-encoding", "gzip, deflate, br").await;
    module
        .assert_ok()
        .assert_header("content-encoding", "br")
        .assert_header("cache-control", "public, max-age=31536000, immutable")
        .assert_header_missing("set-cookie");
    let module = app.get(&url).await.assert_ok().text();
    let messages = module
        .strip_prefix("export default ")
        .and_then(|rest| rest.strip_suffix(";\n"));
    let messages: serde_json::Value = serde_json::from_str(messages.expect("a default export"))?;
    assert_eq!(messages["resources.created"], "Đã tạo.");
    // A message that the Vietnamese catalog leaves out keeps its English one.
    assert_eq!(messages["table.filters.indicator"], ":label: :value");

    // Linh Tran reads English, in which a tenant is a publication too.
    let linh = create!(User::factory().has(User::publications, &forge).admin() { locale: "en" }).await?;
    let page = app
        .halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(&linh)
        .header("accept-language", VIETNAMESE)
        .await
        .assert_halogen();
    page.equals("panel.locale", "en");
    let url = page
        .prop("panel.catalogUrl")
        .and_then(|url| url.as_str())
        .expect("a URL");
    let module = app.get(url).await.assert_ok().text();
    let messages = module
        .strip_prefix("export default ")
        .and_then(|rest| rest.strip_suffix(";\n"));
    let messages: serde_json::Value = serde_json::from_str(messages.expect("a default export"))?;
    assert_eq!(
        messages["ai.tokens.all_tenants"],
        "Every publication of yours, now and later"
    );
    Ok(())
}

#[laravel::test]
async fn a_guest_gets_the_browsers_language(app: Application) -> laravel::Result<()> {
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

    let editor = staff(Role::Editor).await?;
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
        .acting_as_past_challenge(&moderator)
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
    let english = read(include_str!("../../../../../packages/core/lang/en.json"));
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
    // The attribute map names the Forge's own columns, which Halogen's catalog doesn't hold.
    let unknown: Vec<&String> = vietnamese
        .keys()
        .filter(|key| !english.contains_key(*key) && !key.starts_with("validation.attributes."))
        .collect();
    assert!(
        unknown.is_empty(),
        "resources/lang/halogen/vi.json words messages Halogen doesn't have: {unknown:?}"
    );
}

#[laravel::test]
async fn a_page_shares_the_newsrooms_zone_or_the_staff_members_own(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    for (zone, shared) in [
        (None, "Asia/Ho_Chi_Minh"),
        (Some("Europe/Berlin"), "Europe/Berlin"),
        // A zone that the database doesn't know, such as one written by hand, keeps the newsroom's.
        (Some("Mars/Olympus"), "Asia/Ho_Chi_Minh"),
    ] {
        let user = create!(User::factory().has(User::publications, &forge).admin() { timezone: zone }).await?;
        app.halogen()
            .tenant(&forge)
            .index::<StaffResource>()
            .acting_as_past_challenge(&user)
            .await
            .assert_halogen()
            .equals("panel.timezone", shared);
    }
    Ok(())
}

#[laravel::test]
async fn a_guest_gets_the_newsrooms_zone(app: Application) -> laravel::Result<()> {
    app.get("/admin/login")
        .await
        .assert_halogen()
        .equals("panel.timezone", "Asia/Ho_Chi_Minh");
    Ok(())
}
