//! The post form offers the reviewers with their portraits beside their names.

use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::schema::SelectOption;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::forge;

#[laravel::test]
async fn the_reviewers_show_with_their_portraits(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor =
        create!(User::factory().has(User::publications, &forge) { name: "Eve Editor", email: "eve@editor.example", avatar: "avatars/eve.png" }).await?;
    let options = app
        .halogen()
        .tenant(&forge)
        .search("eve@")
        .options::<PostResource>(Post::reviewer_id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_options();
    assert_eq!(
        options,
        [SelectOption {
            value: editor.id.to_string(),
            label: "Eve Editor (eve@editor.example)".into(),
            image: Some("/storage/avatars/eve.png".into()),
            ..SelectOption::default()
        }]
    );
    Ok(())
}
