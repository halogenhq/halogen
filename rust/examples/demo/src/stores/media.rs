//! The Media library's images: the pictures that writers attach to their articles in the post's rich
//! editor, which keeps them in the private `local` disk's `posts/` folder, as it keeps a post's licensed
//! cover beside them in `covers/`. No table lists them: the folder is the library, which editors browse
//! by name, size and date, and whose images they rename and delete through laravel-rust's storage, as
//! when they clear out the pictures of an article that never ran.

use std::cmp::Ordering;

use halogen::form::FormData;
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SortDirection, SourcePage, SourceQuery, TableSource};
use laravel::container::singleton;
use laravel::model::update;
use laravel::storage::{self, Disk};
use laravel::stream::TryStreamExt;
use laravel::time::{Timestamp, ToSpan};
use laravel::validation::InvalidInput;
use laravel::{cache, db};
use serde::Serialize;

use crate::models::{Post, User};

/// The private disk that the rich editor stores the articles' images on, which the editor and the
/// post's preview show through signed URLs.
const DISK: &str = "local";

/// The folder of the disk that the rich editor stores the images in, and the library lists.
const FOLDER: &str = "posts";

/// The extensions of the images that the rich editor takes, which the library lists alone.
const IMAGES: [&str; 4] = ["jpg", "jpeg", "png", "webp"];

/// An image of the library, named by its file name in the folder.
#[derive(Debug, Clone, PartialEq, Serialize, halogen::Row)]
pub struct MediaFile {
    /// The file's name, such as `hanoi-meetup.jpg`: a random one as the rich editor stores it, until an
    /// editor names it for what it shows.
    #[row(key)]
    pub name: String,
    /// The file's path on the disk, which the library shows as the picture.
    pub image: String,
    /// The file's size, in bytes.
    pub size: i64,
    /// When the file was last written.
    pub modified_at: Timestamp,
}

impl MediaFile {
    /// Whether an article shows the image, which the library then keeps: its delete would leave a hole
    /// in the article.
    pub async fn is_shown(&self) -> laravel::Result<bool> {
        Post::query()
            .filter(Post::content.contains(reference(&self.name)))
            .exists()
            .await
    }
}

/// The images of the `local` disk's `posts/` folder, which every member of staff who may open the
/// library sees alike, under either title: the publisher's one photo desk keeps them for both, so the
/// store reads no tenant, and an image that an article of either title shows stays.
#[derive(Debug, Default)]
pub struct MediaStore;

#[singleton]
async fn media_store() -> laravel::Result<MediaStore> {
    Ok(MediaStore)
}

impl MediaStore {
    /// Every image of the folder.
    async fn images(&self) -> laravel::Result<Vec<MediaFile>> {
        let disk = storage::disk(DISK)?;
        let paths: Vec<String> = disk.files(FOLDER).try_collect().await?;
        let mut images = Vec::with_capacity(paths.len());
        for path in paths {
            let name = path.strip_prefix(&format!("{FOLDER}/")).unwrap_or(&path);
            if let Some(image) = image(&disk, name).await? {
                images.push(image);
            }
        }
        Ok(images)
    }

    /// Renames the image, keeping its extension, unless another image of the library has that name, and
    /// follows it into the articles that show it, whose save from an edit page opened before the rename
    /// is then a stale one.
    async fn rename(
        &self,
        key: &str,
        version: Option<&str>,
        data: FormData<MediaFile>,
    ) -> laravel::Result<Stored<MediaFile>> {
        let disk = storage::disk(DISK)?;
        let current = image(&disk, key).await?.ok_or_else(|| laravel::abort(404))?;
        if version.is_some_and(|version| Some(version) != self.version(&current).as_deref()) {
            return Ok(Stored::Stale(current));
        }
        let name = data.get(MediaFile::name).map(|name| name.trim().to_owned());
        let Some(name) = name.filter(|name| *name != current.name) else {
            return Ok(Stored::Saved(current));
        };
        let mut errors = InvalidInput::new();
        if !is_image_name(&name) || extension(&name) != extension(&current.name) {
            errors.add(
                "name",
                "Give the image a file name without slashes that keeps its extension.",
            );
        } else if disk.exists(&path(&name)).await? {
            errors.add("name", "Another image of the library has this name.");
        }
        if !errors.is_empty() {
            return Err(errors.into());
        }
        disk.move_to(&path(&current.name), &path(&name)).await?;
        if let Err(error) = follow(&current.name, &name).await {
            // The articles still show the image by its old name, which it gets back.
            disk.move_to(&path(&name), &path(&current.name)).await?;
            return Err(error);
        }
        let renamed = image(&disk, &name).await?.ok_or_else(|| laravel::abort(404))?;
        Ok(Stored::Saved(renamed))
    }
}

/// How long a change holds the library at most, and another waits for it.
const LIBRARY_LOCK_SECONDS: i64 = 30;

/// Runs `change` alone on the library, by a lock in the application's cache, which its servers share.
async fn locked<T, F, Fut>(change: F) -> laravel::Result<T>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = laravel::Result<T>>,
{
    cache::lock("forge.media-library", LIBRARY_LOCK_SECONDS.seconds())?
        .block(LIBRARY_LOCK_SECONDS.seconds())
        .get(change)
        .await
}

/// The image named `name` in the folder, or `None` when `name` isn't an image's name or names none.
async fn image(disk: &Disk, name: &str) -> laravel::Result<Option<MediaFile>> {
    if !is_image_name(name) || disk.missing(&path(name)).await? {
        return Ok(None);
    }
    let metadata = disk.metadata(&path(name)).await?;
    let modified_at = match metadata.last_modified {
        Some(modified) => Timestamp::try_from(modified)?,
        None => Timestamp::UNIX_EPOCH,
    };
    Ok(Some(MediaFile {
        name: name.to_owned(),
        image: path(name),
        size: i64::try_from(metadata.size)?,
        modified_at,
    }))
}

/// The path on the disk of the image named `name`.
fn path(name: &str) -> String {
    format!("{FOLDER}/{name}")
}

/// How an article's content holds the image named `name`: its path, in the `data-id` of its `<img>`.
fn reference(name: &str) -> String {
    format!(r#"data-id="{}""#, path(name))
}

/// Points the articles that show the image named `from` at its new name, `to`, all together or none.
/// The transaction locks them first, so a save of one of them waits for the rename and then finds
/// its version stale, rather than one of the two writes overwriting the other.
async fn follow(from: &str, to: &str) -> laravel::Result<()> {
    let (from, to) = (reference(from), reference(to));
    db::transaction(async |_| {
        let articles = Post::query()
            .filter(Post::content.contains(from.as_str()))
            .lock_for_update()
            .get()
            .await?;
        for mut post in articles {
            let content = post.content.as_deref().map(|content| content.replace(&from, &to));
            let lock_version = post.lock_version + 1;
            update!(post { content, lock_version }).await?;
        }
        Ok(())
    })
    .await
}

/// Whether `name` names an image directly in the folder: a file name with an image's extension,
/// which leaves the folder through no `/` and hides behind no leading dot.
fn is_image_name(name: &str) -> bool {
    !name.starts_with('.')
        && !name.contains(['/', '\\'])
        && !name.chars().any(char::is_control)
        && extension(name).is_some_and(|extension| IMAGES.contains(&extension.as_str()))
}

/// The extension of `name`, lowercased.
fn extension(name: &str) -> Option<String> {
    let (stem, extension) = name.rsplit_once('.')?;
    (!stem.is_empty()).then(|| extension.to_ascii_lowercase())
}

impl TableSource<User> for MediaStore {
    type Row = MediaFile;

    const SORTABLE: &'static [&'static str] = &["name", "size", "modified_at"];
    const SEARCHABLE: bool = true;

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<MediaFile>> {
        let mut images = self.images().await?;
        if let Some(search) = &query.search {
            let search = search.to_lowercase();
            images.retain(|image| image.name.to_lowercase().contains(&search));
        }
        images.sort_by(|a, b| {
            query
                .sort
                .iter()
                .fold(Ordering::Equal, |order, (field, direction)| {
                    let by = match *field {
                        "size" => a.size.cmp(&b.size),
                        "modified_at" => a.modified_at.cmp(&b.modified_at),
                        _ => a.name.cmp(&b.name),
                    };
                    order.then(if *direction == SortDirection::Desc {
                        by.reverse()
                    } else {
                        by
                    })
                })
                .then_with(|| a.name.cmp(&b.name))
        });
        let total = u64::try_from(images.len())?;
        let rows = images
            .into_iter()
            .skip(usize::try_from(query.offset())?)
            .take(usize::try_from(query.per_page)?)
            .collect();
        Ok(SourcePage {
            rows,
            total: Some(total),
        })
    }
}

impl RecordStore<User> for MediaStore {
    const CAPABILITIES: &'static [Capability] = &[
        Capability::Find,
        Capability::Update,
        Capability::Delete,
        Capability::Exists,
    ];

    /// When the file was last written, to the nanosecond, with its size: a save of the image's name
    /// from an edit page opened before someone replaced the image writes nothing.
    fn version(&self, image: &MediaFile) -> Option<String> {
        Some(format!("{}:{}", image.modified_at.as_nanosecond(), image.size))
    }

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<MediaFile>> {
        image(&storage::disk(DISK)?, key).await
    }

    /// Reads the image and the name it takes with the library locked, since the disk's move replaces a file at its
    /// destination: of two editors who give two images one name, the second learns that the name is taken.
    async fn update(
        &self,
        key: &str,
        version: Option<&str>,
        data: FormData<MediaFile>,
        _user: &User,
    ) -> laravel::Result<Stored<MediaFile>> {
        locked(|| self.rename(key, version, data)).await
    }

    /// Every editor finds every image, so one that `find` doesn't give is gone.
    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        Ok(image(&storage::disk(DISK)?, key).await?.is_some())
    }

    /// Locks the library, so that it never deletes an image that a rename gives the name to meanwhile.
    async fn delete(&self, key: &str, _user: &User) -> laravel::Result<()> {
        locked(|| async {
            let disk = storage::disk(DISK)?;
            if image(&disk, key).await?.is_none() {
                return Err(laravel::abort(404));
            }
            disk.delete(&path(key)).await
        })
        .await
    }
}
