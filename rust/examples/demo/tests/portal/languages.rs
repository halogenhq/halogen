//! The portal's languages: Vietnamese, and English for a writer who chooses it in the user menu, which keeps the
//! choice on their account and in their browser, apart from the language they chose for the staff's panel.

use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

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
    app.get("/admin")
        .acting_as(&editor)
        .with_multi_factor_challenge_passed(&editor)
        .await
        .assert_halogen()
        .missing("panel.locales");
    Ok(())
}
