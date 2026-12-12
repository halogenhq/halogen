//! The portal's languages: Vietnamese, and English for a writer who chooses it in the user menu, which keeps the
//! choice on their account and in their browser, apart from the language they chose for the staff's panel.

use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::staff;

#[laravel::test]
async fn a_writer_reads_the_portal_in_the_language_they_choose(app: Application) -> laravel::Result<()> {
    let writer = staff(Role::Contributor).await?;
    app.get("/write/forge/drafts")
        .acting_as(&writer)
        .await
        .assert_halogen()
        .equals("panel.locale", "vi")
        .equals("panel.locales", json!(["vi", "en"]));

    let switched = app
        .put("/write/forge/locale")
        .from("/write/forge/drafts/create")
        .acting_as(&writer)
        .json(json!({ "locale": "en" }))
        .await;
    switched
        .assert_redirect_to("/write/forge/drafts/create")
        .assert_cookie("halogen_locale", "en");
    let saved = User::find(writer.id).await?.expect("the writer");
    assert_eq!(saved.portal_locale.as_deref(), Some("en"));
    assert_eq!(saved.locale, writer.locale, "the staff panel keeps its own language");

    let english = app.get("/write/forge/drafts").acting_as(&saved).await;
    english.assert_halogen().equals("panel.locale", "en");
    assert!(english.text().contains(r#"<html lang="en""#));
    Ok(())
}

#[laravel::test]
async fn the_portal_offers_only_its_own_languages(app: Application) -> laravel::Result<()> {
    let writer = staff(Role::Contributor).await?;
    app.put("/write/forge/locale")
        .acting_as(&writer)
        .json(json!({ "locale": "fr" }))
        .await
        .assert_invalid(&["locale"]);
    let unchanged = User::find(writer.id).await?.expect("the writer");
    assert_eq!(unchanged.portal_locale, None);
    Ok(())
}

#[laravel::test]
async fn the_staff_panel_offers_no_choice_of_language(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    app.get("/admin/forge")
        .acting_as(&editor)
        .with_multi_factor_challenge_passed(&editor)
        .await
        .assert_halogen()
        .missing("panel.locales");
    Ok(())
}

/// The labels of the portal's top bar.
fn items(page: &AssertableHalogenPage) -> Vec<Value> {
    let groups = page.prop("panel.navigation").expect("the portal shares its navigation");
    let groups = groups.as_array().expect("the navigation is a list of groups");
    groups
        .iter()
        .flat_map(|group| group["items"].as_array().cloned().unwrap_or_default())
        .map(|item| item["label"].clone())
        .collect()
}

#[laravel::test]
async fn the_portals_labels_and_titles_follow_the_writers_language(app: Application) -> laravel::Result<()> {
    let writer = staff(Role::Contributor).await?;
    let drafts = app.get("/write/forge/drafts").acting_as(&writer).await.assert_halogen();
    drafts
        .equals("resource.modelLabel", "bài viết")
        .equals("resource.pluralModelLabel", "bài viết")
        .equals("resource.navigationLabel", "Bài của tôi");
    assert_eq!(items(&drafts), [json!("Bài của tôi"), json!("Gặp mặt")]);
    app.get("/write/forge/calendar")
        .acting_as(&writer)
        .await
        .assert_halogen()
        .equals("title", "Lịch gặp mặt");

    User::query()
        .filter(User::id.eq(writer.id))
        .update()
        .portal_locale("en".to_owned())
        .await?;
    let writer = User::find(writer.id).await?.expect("the writer");
    let drafts = app.get("/write/forge/drafts").acting_as(&writer).await.assert_halogen();
    drafts
        .equals("resource.modelLabel", "post")
        .equals("resource.pluralModelLabel", "posts")
        .equals("resource.navigationLabel", "My posts");
    assert_eq!(items(&drafts), [json!("My posts"), json!("Meetups")]);
    app.get("/write/forge/calendar")
        .acting_as(&writer)
        .await
        .assert_halogen()
        .equals("title", "Meetup calendar");

    // The staff's panel shows the page under its own title.
    let editor = staff(Role::Editor).await?;
    app.get("/admin/forge/calendar")
        .acting_as(&editor)
        .with_multi_factor_challenge_passed(&editor)
        .await
        .assert_halogen()
        .equals("title", "Calendar");
    Ok(())
}
