//! `MediaStore` keeps the record store's contract over the rich editor's folder, and a rename keeps the
//! library's images apart and their kind as it is.

use app::models::Role;
use app::stores::{MediaFile, MediaStore};
use halogen::form::FormData;
use halogen::store::{RecordStore, Stored};
use halogen::testing::{StoreFixtures, assert_store_conforms};
use laravel::storage;
use laravel::testing::prelude::*;

use crate::support::staff;

/// A photo of the Hanoi meetup's room.
pub const ROOM: &[u8] = include_bytes!("../../../../../examples/forge/media/venues/hanoi-1.jpg");

/// A photo of the Saigon meetup's stage.
pub const STAGE: &[u8] = include_bytes!("../../../../../examples/forge/media/venues/saigon-1.jpg");

/// The folder as writers leave it: a photo attached twice under two names, which tie on their size,
/// another photo, and files that aren't the library's images, beside a licensed cover outside it.
pub async fn fill_the_folder() -> laravel::Result<storage::FakeDisk> {
    let local = storage::fake("local")?;
    local.put("posts/hanoi-room.jpg", ROOM).await?;
    local.put("posts/hanoi-room-copy.jpg", ROOM).await?;
    local.put("posts/saigon-stage.jpg", STAGE).await?;
    local
        .put("posts/notes.txt", "Ask the venue for a second projector.")
        .await?;
    local.put("posts/.hidden.jpg", ROOM).await?;
    local.put("covers/rust-release.jpg", ROOM).await?;
    Ok(local)
}

/// The form's data that renames an image to `name`.
pub fn renamed(name: &str) -> FormData<MediaFile> {
    let mut data = FormData::new();
    data.insert(MediaFile::name, name);
    data
}

#[laravel::test]
async fn the_media_store_conforms(app: Application) -> laravel::Result<()> {
    let local = fill_the_folder().await?;
    let editor = staff(Role::Editor).await?;

    let fixtures = StoreFixtures::new(&editor, ["hanoi-room.jpg", "hanoi-room-copy.jpg", "saigon-stage.jpg"])
        .search("HANOI", ["hanoi-room.jpg", "hanoi-room-copy.jpg"])
        .sort(MediaFile::size)
        .outside("../covers/rust-release.jpg")
        .update("hanoi-room-copy.jpg", renamed("hanoi-room-wide.jpg"));
    assert_store_conforms::<MediaStore, _>(&app, fixtures).await?;

    // The renamed copy was the one deleted last; the files that aren't the library's are untouched.
    local.assert_missing("posts/hanoi-room-copy.jpg").await;
    local.assert_missing("posts/hanoi-room-wide.jpg").await;
    local.assert_exists("posts/hanoi-room.jpg").await;
    local.assert_exists("posts/notes.txt").await;
    local.assert_exists("covers/rust-release.jpg").await;
    Ok(())
}

#[laravel::test]
async fn a_rename_keeps_the_images_apart_and_their_extension(app: Application) -> laravel::Result<()> {
    let local = fill_the_folder().await?;
    let editor = staff(Role::Editor).await?;
    let store = app.resolve::<MediaStore>().await;
    let room = store.find("hanoi-room.jpg", &editor).await?.expect("the room's photo");
    let version = store.version(&room);

    for name in [
        "saigon-stage.jpg",
        "hanoi-room.png",
        "../hanoi-room.jpg",
        ".hanoi-room.jpg",
    ] {
        let error = store
            .update("hanoi-room.jpg", version.as_deref(), renamed(name), &editor)
            .await
            .expect_err(name);
        assert_eq!(error.status(), 422, "{name}: {error}");
    }
    local.assert_contents("posts/saigon-stage.jpg", STAGE).await;

    let Stored::Saved(renamed) = store
        .update(
            "hanoi-room.jpg",
            version.as_deref(),
            renamed(" hanoi-room-2026.JPG "),
            &editor,
        )
        .await?
    else {
        panic!("the rename was refused");
    };
    assert_eq!(renamed.name, "hanoi-room-2026.JPG");
    local.assert_missing("posts/hanoi-room.jpg").await;
    local.assert_contents("posts/hanoi-room-2026.JPG", ROOM).await;
    Ok(())
}
