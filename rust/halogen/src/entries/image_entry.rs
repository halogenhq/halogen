use std::marker::PhantomData;

use serde_json::Value;

use super::{EntryBase, EntryKind, entry, entry_component};
use crate::form::{FileStorage, FileVisibility, List};
use crate::i18n::Label;
use crate::model_column::{FilePath, ModelColumn};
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
    entry: EntryBase<M>,
    builtin: schema::ImageEntry,
    alt: Option<Label>,
    storage: Option<FileStorage>,
    checks_file_existence: bool,
    value: PhantomData<fn() -> (V, A)>,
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
            entry: EntryBase::new(column.name()),
            builtin: schema::ImageEntry::default(),
            alt: None,
            storage: None,
            checks_file_existence: false,
            value: PhantomData,
        }
    }

    /// Describes each image with `alt`, the text that assistive technology reads in its place.
    pub fn alt(mut self, alt: impl Into<Label>) -> ImageEntry<M, V, Described> {
        self.alt = Some(alt.into());
        self.described()
    }

    /// Marks the images as decorative: they add nothing that the page doesn't say, so assistive
    /// technology skips them.
    pub fn decorative(mut self) -> ImageEntry<M, V, Described> {
        self.builtin.decorative = true;
        self.described()
    }

    fn described(self) -> ImageEntry<M, V, Described> {
        ImageEntry {
            entry: self.entry,
            builtin: self.builtin,
            alt: self.alt,
            storage: self.storage,
            checks_file_existence: self.checks_file_existence,
            value: PhantomData,
        }
    }
}

impl<M, V, A> ImageEntry<M, V, A> {
    /// Crops the images to circles.
    pub fn circular(mut self) -> Self {
        self.builtin.circular = true;
        self
    }

    /// Crops the images to squares.
    pub fn square(mut self) -> Self {
        self.builtin.square = true;
        self
    }

    /// Sets the height of each image, in CSS pixels. It defaults to 128.
    pub fn size(mut self, pixels: u16) -> Self {
        self.builtin.size = Some(pixels);
        self
    }

    /// Sets the width of each image, in CSS pixels. Without one, an image keeps its aspect ratio at
    /// its height.
    pub fn image_width(mut self, pixels: u16) -> Self {
        self.builtin.image_width = Some(pixels);
        self
    }

    /// Reads the images from the disk named `disk`: the column holds their paths, which the View page
    /// shows by their URLs. The files of the disk named `public` have public URLs, and any other
    /// disk's have signed URLs that last 30 minutes, unless [`visibility`](Self::visibility) says
    /// otherwise.
    pub fn disk(mut self, disk: impl Into<String>) -> Self {
        self.storage.get_or_insert_default().set_disk(disk.into());
        self
    }

    /// Whether the images' URLs are public, or signed URLs that last 30 minutes. An entry with a
    /// visibility and no [`disk`](Self::disk) reads the images from the default disk.
    pub fn visibility(mut self, visibility: FileVisibility) -> Self {
        self.storage.get_or_insert_default().set_visibility(visibility);
        self
    }

    /// Checks that each image's file is on the entry's [`disk`](Self::disk) before the View page
    /// shows it: a missing file shows as no image, which the [`default_url`](Self::default_url) or the
    /// placeholder stands in for, rather than as a broken one. Each check is a request to the disk.
    pub fn check_file_existence(mut self) -> Self {
        self.checks_file_existence = true;
        self
    }

    /// Shows the image at `url` when the record has no value.
    pub fn default_url(mut self, url: impl Into<String>) -> Self {
        self.builtin.default_url = Some(url.into());
        self
    }

    /// Overlaps the images of a list.
    pub fn stacked(mut self) -> Self
    where
        V: List,
    {
        self.builtin.stacked = true;
        self
    }

    /// Shows the first `images` images of a list, followed by how many more there are.
    pub fn limit(mut self, images: u32) -> Self
    where
        V: List,
    {
        self.builtin.limit = Some(images);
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
        self.builtin.ring = Some(pixels);
        self
    }

    /// Sets how far each stacked image overlaps the one before it, in CSS pixels. It defaults to 8.
    pub fn overlap(mut self, pixels: u8) -> Self
    where
        V: List,
    {
        self.builtin.overlap = Some(pixels);
        self
    }

    /// Wraps the images of a list onto more lines, rather than keeping them on one.
    pub fn wrap(mut self) -> Self
    where
        V: List,
    {
        self.builtin.wrap = true;
        self
    }
}

impl<M: 'static, V> EntryKind<M> for ImageEntry<M, V, Described> {
    fn base(&self) -> &EntryBase<M> {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase<M> {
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

    /// Puts the URLs of the images on the entry's disk in place of their paths, without the images
    /// whose files are missing when the entry checks them.
    fn resolve<'a>(&'a self, state: &'a mut Value) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let Some(storage) = &self.storage else {
                return Ok(());
            };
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
}

entry!([V, A] ImageEntry<M, V, A>);
entry_component!([V] ImageEntry<M, V, Described>);

#[cfg(test)]
mod tests {
    use serde_json::{Map, json};

    use super::*;
    use crate::entries::tests::ready;
    use crate::entries::{Entry, InfolistComponent};
    use crate::model_column::fixtures::Post;

    #[test]
    fn an_image_is_described_or_decorative() {
        let cover = ImageEntry::new(Post::BODY).alt("Cover").circular().size(96);
        assert_eq!(
            serde_json::to_value(cover.to_schema()).unwrap(),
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
        let tags = serde_json::to_value(tags.to_schema()).unwrap();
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
        let shaped = serde_json::to_value(shaped.to_schema()).unwrap();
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
        let cover = ImageEntry::new(Post::BODY).alt("Cover");
        let Value::Object(attributes) = json!({ "body": "https://example.com/cover.png" }) else {
            unreachable!()
        };
        let mut state = Entry::state(&cover, &Post, &attributes).unwrap();
        ready(Entry::resolve(&cover, &mut state)).unwrap();
        assert_eq!(state, json!("https://example.com/cover.png"));
        assert_eq!(Entry::state(&cover, &Post, &Map::new()).unwrap(), Value::Null);
    }
}
