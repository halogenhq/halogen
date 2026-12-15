//! A title's profile, which its admins keep: the logo uploads for the profile's page, waits on the `public` disk,
//! and becomes the title's once the profile saves.

use app::admin::pages::{EditPublicationProfilePage, PublicationProfile};
use app::models::{Publication, Role};
use halogen::testing::prelude::*;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

#[laravel::test]
async fn an_admin_gives_the_title_its_logo(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let admin = staff(Role::Admin).await?;

    let uploaded = app
        .halogen()
        .tenant(&forge)
        .page_upload::<EditPublicationProfilePage>(
            PublicationProfile::logo,
            Attachment::fake_image("forge.png", 256, 256),
        )
        .acting_as_past_challenge(&admin)
        .await;
    let logo = uploaded.assert_upload_token();

    app.halogen()
        .tenant(&forge)
        .submit::<EditPublicationProfilePage>(
            FormData::new()
                .set(PublicationProfile::name, &forge.name)
                .set(PublicationProfile::logo, &logo),
        )
        .acting_as_past_challenge(&admin)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect();
    let path = Publication::find_or_fail(forge.id)
        .await?
        .logo
        .expect("the title has a logo");
    assert!(path.starts_with("publications/"), "{path}");
    public.assert_exists(&path).await;
    Ok(())
}

#[laravel::test]
async fn an_editor_uploads_no_logo(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    storage::fake("public")?;
    let editor = staff(Role::Editor).await?;

    app.halogen()
        .tenant(&forge)
        .page_upload::<EditPublicationProfilePage>(
            PublicationProfile::logo,
            Attachment::fake_image("forge.png", 256, 256),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    Ok(())
}
