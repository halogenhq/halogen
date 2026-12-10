//! A writer's own pitches and drafts in the portal, under the title they write for: neither a colleague's posts nor
//! their own published ones, nor those they write for The Anvil, and the pitch they start is theirs and the title's,
//! in the portal's Vietnamese words.

use app::models::{Post, Role, Stage};
use app::write::{DraftResource, Write};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{anvil, forge, staff};

#[laravel::test]
async fn a_writer_finds_their_own_unpublished_posts_under_the_title(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let writer = staff(Role::Contributor).await?;
    let colleague = staff(Role::Contributor).await?;
    anvil.users().attach(&writer).await?;
    let pitch = create!(Post::factory().stage(Stage::Pitch) { publication: &forge, user: &writer, title: "Rust in the kernel" })
        .await?;
    let in_review =
        create!(Post::factory().stage(Stage::InReview) { publication: &forge, user: &writer, title: "Embassy" })
            .await?;
    let published =
        create!(Post::factory().published() { publication: &forge, user: &writer, title: "Async closures" }).await?;
    let theirs = create!(Post::factory() { publication: &forge, user: &colleague, title: "Their draft" }).await?;
    let for_the_anvil =
        create!(Post::factory() { publication: &anvil, user: &writer, title: "Rust on the RP2350" }).await?;

    app.halogen()
        .panel::<Write>()
        .tenant(&forge)
        .index::<DraftResource>()
        .acting_as(&writer)
        .await
        .assert_halogen()
        .equals("panel.locale", "vi")
        .assert_can_see_table_records([pitch.id, in_review.id])
        .assert_can_not_see_table_records([published.id, theirs.id, for_the_anvil.id]);
    for hidden in [&published, &theirs, &for_the_anvil] {
        app.halogen()
            .panel::<Write>()
            .tenant(&forge)
            .edit::<DraftResource>(hidden.id)
            .acting_as(&writer)
            .await
            .assert_not_found();
    }
    Ok(())
}

#[laravel::test]
async fn a_writer_pitches_an_idea_to_the_title_they_work_under(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let writer = staff(Role::Contributor).await?;
    let portal = app.halogen().panel::<Write>().tenant(&forge);

    let create = portal.create::<DraftResource>().acting_as(&writer).await;
    let create = create.assert_halogen();
    assert_eq!(create.form_field("title")["label"], "Tiêu đề");
    assert_eq!(create.form_field("stage")["label"], "Giai đoạn");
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
