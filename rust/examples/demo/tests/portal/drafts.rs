//! A writer's pitch in the portal, under the title they write for: the pitch they start is theirs and the title's,
//! in the portal's Vietnamese words. Which drafts the portal lists is the HTTP case `tenancy/portal-drafts.json`.

use app::models::{Post, Role, Stage};
use app::write::{DraftResource, Write};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

use crate::support::{anvil, forge, staff};

#[laravel::test]
async fn a_writer_pitches_an_idea_to_the_title_they_work_under(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let writer = staff(Role::Contributor).await?;
    let portal = app.halogen().panel::<Write>().tenant(&forge);

    let create = portal.create::<DraftResource>().acting_as(&writer).await;
    let create = create.assert_halogen().resource::<DraftResource>();
    assert_eq!(create.form_field(Post::title)["label"], "Tiêu đề");
    assert_eq!(create.form_field(Post::stage)["label"], "Giai đoạn");
    portal
        .store::<DraftResource>(
            FormData::new()
                .set(Post::title, "Rust in the kernel")
                .set(Post::stage, Stage::Pitch)
                .set(Post::publication_id, anvil.id),
        )
        .acting_as(&writer)
        .await
        .assert_redirect();
    let pitch = Post::first_where(Post::title.eq("Rust in the kernel"))
        .await?
        .expect("pitched");
    assert_eq!(
        (pitch.user_id, pitch.publication_id, pitch.stage),
        (writer.id, forge.id, Stage::Pitch)
    );
    Ok(())
}
