//! A title's profile, which its admins keep: the logo uploads for the profile's page, waits on the `public` disk,
//! and becomes the title's once the profile saves.

use std::io;

use app::admin::pages::{EditPublicationProfilePage, PublicationProfile};
use app::models::{Publication, Role};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::db::AfterCommitError;
use laravel::event::Event;
use laravel::http::client::Attachment;
use laravel::model::Updated;
use laravel::storage;
use laravel::stream::TryStreamExt;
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

fn with_a_listener_that_fails() -> Application {
    app::testing::configure()
        .with_events(|events, _| {
            events.listen(async |_: Event<Updated<Publication>>| -> laravel::Result<()> {
                Err(io::Error::other("the website's cache is down").into())
            });
        })
        .create()
}

#[laravel::test(app = with_a_listener_that_fails)]
async fn a_profile_whose_listener_fails_is_saved_with_its_logo(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (public, local) = (storage::fake("public")?, storage::fake("local")?);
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

    app.halogen()
        .tenant(&forge)
        .submit::<EditPublicationProfilePage>(
            FormData::new()
                .set(PublicationProfile::name, "The New Forge")
                .set(PublicationProfile::logo, &uploaded.assert_upload_token()),
        )
        .acting_as_past_challenge(&admin)
        .with_cookies_from(&uploaded)
        .follow_redirects()
        .await
        .assert_reported::<AfterCommitError>()
        .assert_halogen()
        .assert_notified(Status::Success, "Publication saved.");

    let saved = Publication::find_or_fail(forge.id).await?;
    assert_eq!(saved.name, "The New Forge");
    public.assert_exists(&saved.logo.expect("the title has a logo")).await;
    let waiting: Vec<String> = local.all_files("halogen-tmp").try_collect().await?;
    assert_eq!(waiting, [""; 0], "the save took the upload");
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
