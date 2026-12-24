use std::marker::PhantomData;

use serde_json::Value;

use super::{EntryBase, EntrySpec, entry, entry_component};
use crate::file_details::openable_images;
use crate::form::{FileStorage, FileVisibility, List};
use crate::i18n::Label;
use crate::model_column::{FilePath, Marker, ModelColumn};
use crate::resource::BoxFuture;
use crate::schema;
use crate::table::{Described, Undescribed};

/// Shows the image at the record's URL in a column, or the images of a list of URLs, as an
/// [`ImageColumn`](crate::table::ImageColumn) does. `V` is the column's value type: an image's URL,
/// or a JSON array of them (see [`FilePath`]). With [`disk`](Self::disk), the column holds the paths
/// of files on a disk, such as a [`FileUpload`](crate::form::FileUpload)'s.
///
/// Every image needs a text alternative, so `A` is whether the entry has one: an image entry is a
/// component of an infolist only once [`alt`](Self::alt) describes its images or
/// [`decorative`](Self::decorative) says they need none (D37). It shows on the View page, so a form
/// holds none: its [`FileUpload`](crate::form::FileUpload) shows the images there.
///
/// ```ignore
/// ImageEntry::new(Post::cover).alt("Cover").disk("local")
/// ImageEntry::new(Team::avatars).alt("Member").circular().stacked().limit(3)
/// ```
pub struct ImageEntry<M, V, A = Undescribed> {
    spec: ImageEntrySpec,
    model: Marker<(M, V, A)>,
}

struct ImageEntrySpec {
    entry: EntryBase,
    builtin: schema::ImageEntry,
    alt: Option<Label>,
    storage: Option<FileStorage>,
    checks_file_existence: bool,
}

impl<M, V, A> std::fmt::Debug for ImageEntry<M, V, A> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ImageEntry").finish_non_exhaustive()
    }
}

impl<M, V> ImageEntry<M, V> {
    /// An entry that shows `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: FilePath,
    {
        Self {
            spec: ImageEntrySpec {
                entry: EntryBase::new(column.name()),
                builtin: schema::ImageEntry::default(),
                alt: None,
                storage: None,
                checks_file_existence: false,
            },
            model: PhantomData,
        }
    }

    /// Describes each image with `alt`, the text that assistive technology reads in its place.
    pub fn alt(mut self, alt: impl Into<Label>) -> ImageEntry<M, V, Described> {
        self.spec.alt = Some(alt.into());
        self.described()
    }

    /// Marks the images as decorative: they add nothing that the page doesn't say, so assistive
    /// technology skips them.
    pub fn decorative(mut self) -> ImageEntry<M, V, Described> {
        self.spec.builtin.decorative = true;
        self.described()
    }

    fn described(self) -> ImageEntry<M, V, Described> {
        ImageEntry {
            spec: self.spec,
            model: PhantomData,
        }
    }
}

impl<M, V, A> ImageEntry<M, V, A> {
    /// Crops the images to circles.
    pub fn circular(mut self) -> Self {
        self.spec.builtin.circular = true;
        self
    }

    /// Crops the images to squares.
    pub fn square(mut self) -> Self {
        self.spec.builtin.square = true;
        self
    }

    /// Sets the height of each image, in CSS pixels. It defaults to 128.
    pub fn size(mut self, pixels: u16) -> Self {
        self.spec.builtin.size = Some(pixels);
        self
    }

    /// Sets the width of each image, in CSS pixels. Without one, an image keeps its aspect ratio at
    /// its height.
    pub fn image_width(mut self, pixels: u16) -> Self {
        self.spec.builtin.image_width = Some(pixels);
        self
    }

    /// Reads the images from the disk named `disk`: the column holds their paths, which the View page
    /// shows by their URLs. The files of the disk named `public` have public URLs, and any other
    /// disk's have signed URLs that last 30 minutes, unless [`visibility`](Self::visibility) says
    /// otherwise.
    pub fn disk(mut self, disk: impl Into<String>) -> Self {
        self.spec.storage.get_or_insert_default().set_disk(disk.into());
        self
    }

    /// Whether the images' URLs are public, or signed URLs that last 30 minutes. An entry with a
    /// visibility and no [`disk`](Self::disk) reads the images from the default disk.
    pub fn visibility(mut self, visibility: FileVisibility) -> Self {
        self.spec.storage.get_or_insert_default().set_visibility(visibility);
        self
    }

    /// Opens each image over the page, where the user zooms, walks through a
    /// list's images and downloads them. The server reads the first bytes of each file that shows, and
    /// one that is no PNG, JPEG, GIF, WebP or AVIF, such as an SVG, shows without opening. The panel
    /// refuses to boot when the entry names neither a [`disk`](Self::disk) nor a
    /// [`visibility`](Self::visibility).
    pub fn openable(mut self) -> Self {
        self.spec.builtin.openable = true;
        self
    }

    /// Checks that each image's file is on the entry's [`disk`](Self::disk) before the View page
    /// shows it: a missing file shows as no image, which the [`default_url`](Self::default_url) or the
    /// placeholder stands in for, rather than as a broken one. Each check is a request to the disk. The
    /// panel refuses to boot when the entry names neither a disk nor a [`visibility`](Self::visibility).
    pub fn check_file_existence(mut self) -> Self {
        self.spec.checks_file_existence = true;
        self
    }

    /// Shows the image at `url` when the record has no value.
    pub fn default_url(mut self, url: impl Into<String>) -> Self {
        self.spec.builtin.default_url = Some(url.into());
        self
    }

    /// Overlaps the images of a list.
    pub fn stacked(mut self) -> Self
    where
        V: List,
    {
        self.spec.builtin.stacked = true;
        self
    }

    /// Shows the first `images` images of a list, followed by how many more there are.
    pub fn limit(mut self, images: u32) -> Self
    where
        V: List,
    {
        self.spec.builtin.limit = Some(images);
        self
    }

    /// Sets the width of the ring that sets each stacked image apart from the one it overlaps, in CSS
    /// pixels, from 0 to 8. It defaults to 2.
    ///
    /// # Panics
    ///
    /// When `pixels` is over 8.
    #[track_caller]
    pub fn ring(mut self, pixels: u8) -> Self
    where
        V: List,
    {
        assert!(pixels <= 8, "a stacked image's ring is at most 8 pixels wide");
        self.spec.builtin.ring = Some(pixels);
        self
    }

    /// Sets how far each stacked image overlaps the one before it, in CSS pixels. It defaults to 8.
    pub fn overlap(mut self, pixels: u8) -> Self
    where
        V: List,
    {
        self.spec.builtin.overlap = Some(pixels);
        self
    }

    /// Wraps the images of a list onto more lines, rather than keeping them on one.
    pub fn wrap(mut self) -> Self
    where
        V: List,
    {
        self.spec.builtin.wrap = true;
        self
    }
}

impl EntrySpec for ImageEntrySpec {
    fn base(&self) -> &EntryBase {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        schema::ImageEntry {
            entry: self.entry.to_schema(),
            alt: self.alt.as_ref().map(Label::text),
            ..self.builtin.clone()
        }
        .into()
    }

    fn problems(&self) -> Vec<String> {
        let name = self.entry.name();
        let reads_none = |does: &str| {
            format!("the `{name}` entry {does} its images' files, which it reads from no disk: add `disk(..)`")
        };
        [(self.checks_file_existence, "checks"), (self.builtin.openable, "opens")]
            .into_iter()
            .filter(|(does, _)| *does && self.storage.is_none())
            .map(|(_, does)| reads_none(does))
            .chain(self.builtin.openable.then(|| self.entry.link_problem()).flatten())
            .collect()
    }

    fn opens_files(&self) -> bool {
        self.builtin.openable
    }

    /// Puts the URLs of the images on the entry's disk in place of their paths, without the images
    /// whose files are missing when the entry checks them.
    fn resolve<'a>(&'a self, state: &'a mut Value, private_files: bool) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let Some(storage) = &self.storage else {
                return Ok(());
            };
            if !private_files && !storage.is_public() {
                *state = Value::Null;
                return Ok(());
            }
            if self.builtin.openable {
                *state = openable_images(storage, state.take(), self.checks_file_existence).await?;
                return Ok(());
            }
            match state {
                Value::String(path) => {
                    *state = if self.checks_file_existence && !storage.exists(path).await? {
                        Value::Null
                    } else {
                        Value::String(storage.url(path).await?)
                    };
                }
                Value::Array(paths) => {
                    let mut urls = Vec::with_capacity(paths.len());
                    for path in paths.drain(..) {
                        match path {
                            Value::String(path) if self.checks_file_existence && !storage.exists(&path).await? => {}
                            Value::String(path) => urls.push(Value::String(storage.url(&path).await?)),
                            other => urls.push(other),
                        }
                    }
                    *paths = urls;
                }
                _ => {}
            }
            Ok(())
        })
    }

    fn has_private_files(&self) -> bool {
        self.storage.as_ref().is_some_and(|storage| !storage.is_public())
    }
}

entry!([V, A] ImageEntry<M, V, A>);
entry_component!([V] ImageEntry<M, V, Described>);

#[cfg(test)]
mod tests {
    use serde_json::{Map, json};

    use super::*;
    use crate::entries::tests::record;
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;

    #[test]
    fn an_image_is_described_or_decorative() {
        let cover = ImageEntry::new(Post::BODY).alt("Cover").circular().size(96);
        assert_eq!(
            serde_json::to_value(cover.spec.to_builtin()).unwrap(),
            json!({
                "component": "ImageEntry",
                "name": "body",
                "label": "Body",
                "alt": "Cover",
                "circular": true,
                "size": 96,
            })
        );
        let tags = ImageEntry::new(Post::TAGS)
            .stacked()
            .limit(2)
            .default_url("/tag.png")
            .decorative();
        let tags = serde_json::to_value(tags.spec.to_builtin()).unwrap();
        assert_eq!(
            (&tags["decorative"], &tags["stacked"], &tags["limit"]),
            (&json!(true), &json!(true), &json!(2))
        );
        assert_eq!(tags["defaultUrl"], json!("/tag.png"));
        let shaped = ImageEntry::new(Post::TAGS)
            .decorative()
            .square()
            .image_width(64)
            .stacked()
            .ring(4)
            .overlap(12)
            .wrap();
        let shaped = serde_json::to_value(shaped.spec.to_builtin()).unwrap();
        assert_eq!(
            (
                &shaped["square"],
                &shaped["imageWidth"],
                &shaped["ring"],
                &shaped["overlap"],
                &shaped["wrap"]
            ),
            (&json!(true), &json!(64), &json!(4), &json!(12), &json!(true))
        );
    }

    #[test]
    fn an_image_without_a_disk_shows_its_url_as_it_is() {
        let cover = ImageEntry::new(Post::BODY).alt("Cover").spec;
        let Value::Object(attributes) = json!({ "body": "https://example.com/cover.png" }) else {
            unreachable!()
        };
        let mut state = cover.state(&record(&Post), &attributes).unwrap();
        ready(cover.resolve(&mut state, true)).unwrap();
        assert_eq!(state, json!("https://example.com/cover.png"));
        assert_eq!(cover.state(&record(&Post), &Map::new()).unwrap(), Value::Null);
    }

    #[test]
    fn a_check_of_the_files_needs_the_disk_that_holds_them() {
        let cover = || ImageEntry::new(Post::BODY).alt("Cover").check_file_existence();
        assert_eq!(
            cover().spec.problems(),
            ["the `body` entry checks its images' files, which it reads from no disk: add `disk(..)`"]
        );
        assert!(cover().disk("local").spec.problems().is_empty());
    }
}
