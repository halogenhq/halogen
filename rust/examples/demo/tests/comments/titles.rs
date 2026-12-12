//! A comment's title, "Comment by Ada on Rust 2027", which names its reader and its post wherever the
//! queue names a comment, as its row and its edit page carry it.

use app::admin::resources::CommentResource;
use app::models::{Comment, Role};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::ActingAsStaff;
use crate::support::{draft, forge, staff};

#[laravel::test]
async fn a_comment_is_titled_by_its_reader_and_its_post(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let comment = create!(Comment::factory() { post: &post, author_name: "Ada" })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals("records.data.0.id", comment.id)
        .equals("records.data.0.$title", "Comment by Ada on Rust 2027");
    app.halogen()
        .tenant(&forge)
        .edit::<CommentResource>(comment.id)
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals("record.$title", "Comment by Ada on Rust 2027");
    Ok(())
}
