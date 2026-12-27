//! Tests of the samples of docs/resources/file-library.md.

use app::models::User;
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use resources_data::file_library::assets::AssetResource;
use resources_data::file_library::campaigns::CampaignResource;
use resources_data::file_library::folders::FolderResource;
use resources_data::file_library::models::{Asset, Campaign};

laravel::db::migrations!(fn migrations = "tests/library");

fn with_a_library() -> Application {
    let panel = Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<AssetResource>()
        .resource::<FolderResource>()
        .resource::<CampaignResource>();
    app::testing::configure(app::configure_with(panel))
        .with_migrations(migrations())
        .create()
}

#[laravel::test(app = with_a_library)]
async fn a_campaign_uploads_a_picture_that_others_choose_and_no_one_deletes(
    app: Application,
) -> laravel::Result<()> {
    let public = storage::fake("public")?;
    let admin = User::factory().create().await?;
    let upload = app
        .halogen::<User>()
        .upload::<AssetResource>(Asset::file, Attachment::fake_image("sale.png", 32, 24))
        .acting_as(&admin)
        .await;
    app.post("/admin/campaigns/fields/picture_id/option-form")
        .json(json!({ "title": "Summer sale", "file": upload.assert_upload_token(), "folder_id": null }))
        .acting_as(&admin)
        .with_cookies_from(&upload)
        .await
        .assert_redirect();
    let picture = Asset::first_where(Asset::title.eq("Summer sale"))
        .await?
        .expect("the picture");
    assert!(picture.file.starts_with("library/"), "{}", picture.file);

    let table = app
        .halogen::<User>()
        .select_table::<CampaignResource>(Campaign::picture_id)
        .acting_as(&admin)
        .await;
    assert_eq!(table.assert_select_table().options[0].label, "Summer sale");
    let answer = table.json();
    let shown = &answer["records"]["data"][0]["file"];
    assert!(
        shown
            .as_str()
            .is_some_and(|url| url.ends_with(&picture.file)),
        "{shown}"
    );

    app.halogen::<User>()
        .store_raw::<CampaignResource>(
            json!({ "name": "July letter", "picture_id": picture.id }),
        )
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.halogen::<User>()
        .call_action::<AssetResource, DeleteAction>(picture.id, ())
        .acting_as(&admin)
        .await;
    assert!(Asset::find(picture.id).await?.is_some());
    public.assert_exists(&picture.file).await;
    Ok(())
}
