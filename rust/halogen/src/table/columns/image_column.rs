use std::any::Any;
use std::collections::BTreeMap;
use std::marker::PhantomData;

use laravel::stream::{StreamExt, TryStreamExt, iter};
use serde_json::Value;

use super::{CellStates, Loader, related_loader};
use crate::entries::PrivateFiles;
use crate::file_details::openable_images;
use crate::form::{FileStorage, FileVisibility, List, RelatedValue};
use crate::i18n::Label;
use crate::model_column::{FilePath, Marker, ModelColumn};
use crate::resource::{Abilities, BoxFuture, ErasedRecord, RecordFn};
use crate::schema::{self, props::NamedImage};
use crate::table::{Column, ColumnSpec, Loaded, TableColumn, TableSpec, column, option_text};

/// Shows the image at a column's URL, or the images of a list of URLs. `V` is the column's value
/// type: an image's URL, or a JSON array of them (see [`FilePath`]). With [`disk`](Self::disk), the
/// column holds the paths of files on a disk, such as a [`FileUpload`](crate::form::FileUpload)'s.
///
/// Every image needs a text alternative, so `A` is whether the column has one: an image column is a
/// table's column only once [`alt`](Self::alt) describes its images or [`decorative`](Self::decorative)
/// says they need none (D37). A [`Loaded`] column's images come with their names, as in
/// [`related`](Self::related).
///
/// ```ignore
/// ImageColumn::new(User::avatar).alt("Avatar").circular().image_size(32)
/// ImageColumn::new(Post::cover).alt("Cover").image_width(48).image_height(32)
/// ImageColumn::new(Post::cover).decorative().default_url("/images/cover.png")
/// ImageColumn::new(Team::avatars).alt("Member").circular().stacked().ring(3).overlap(12).limit(3)
/// ImageColumn::new(Post::cover).alt("Cover").disk("local")
/// ```
pub struct ImageColumn<M, V, A = Undescribed> {
    spec: ImageColumnSpec,
    model: Marker<(M, V, A)>,
}

struct ImageColumnSpec {
    column: Column,
    builtin: schema::ImageColumn,
    alt: Option<Label>,
    loader: Option<Loader>,
    cells: CellStates,
}

impl<M, V, A> std::fmt::Debug for ImageColumn<M, V, A> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ImageColumn").finish_non_exhaustive()
    }
}

/// An [`ImageColumn`] whose images have no text alternative yet, which isn't a table's column.
#[derive(Debug)]
pub enum Undescribed {}

/// An [`ImageColumn`] made accessible by [`alt`](ImageColumn::alt) or
/// [`decorative`](ImageColumn::decorative).
#[derive(Debug)]
pub enum Described {}

/// An image column or entry over a column of the model, which the list may sort by and whose images may be files on a
/// disk.
pub trait StoredImages {}

impl StoredImages for Undescribed {}
impl StoredImages for Described {}

impl<M, V> ImageColumn<M, V> {
    /// A column of images that shows `column`, headed by the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: FilePath,
    {
        Self {
            spec: ImageColumnSpec {
                column: Column::new(column.name()),
                builtin: schema::ImageColumn::default(),
                alt: None,
                loader: None,
                cells: CellStates::default(),
            },
            model: PhantomData,
        }
    }

    /// Describes each image with `alt`, the text that assistive technology reads in its place.
    pub fn alt(mut self, alt: impl Into<Label>) -> ImageColumn<M, V, Described> {
        self.spec.alt = Some(alt.into());
        self.described()
    }

    /// Marks the images as decorative: they add nothing that the row doesn't say, so assistive
    /// technology skips them.
    ///
    /// # Panics
    ///
    /// When [`url_with`](Self::url_with) links them, so that the panel fails to boot: a link needs a name.
    #[track_caller]
    pub fn decorative(mut self) -> ImageColumn<M, V, Described> {
        self.spec.builtin.decorative = true;
        self.spec.check_link();
        self.described()
    }

    fn described(self) -> ImageColumn<M, V, Described> {
        ImageColumn {
            spec: self.spec,
            model: PhantomData,
        }
    }
}

impl<M> ImageColumn<M, Vec<String>, Loaded> {
    /// Shows the images that the related value `value` loads for the records of a page, under `name`, which also gives
    /// the default label, with one `load` for the page, such as the media of a collection, which a plugin keeps in rows
    /// of its own. Each image's name is its text alternative, and a file without a picture shows as an icon:
    /// `ImageColumn::related("photos", photos()).square().limit(3)`.
    ///
    /// The column is lazy, as [`TextColumn::related`](crate::table::TextColumn::related)'s is, and loads the images
    /// itself, so give it the field's `visible_for`.
    #[track_caller]
    pub fn related<R>(name: &'static str, value: R) -> Self
    where
        M: Any + Clone + Send + Sync,
        R: RelatedValue<M>,
        R::Value: IntoIterator<Item: Into<NamedImage>>,
    {
        Self {
            spec: ImageColumnSpec {
                column: Column::computed(name),
                builtin: schema::ImageColumn {
                    lazy: true,
                    ..schema::ImageColumn::default()
                },
                alt: None,
                loader: Some(related_loader(value, named_images)),
                cells: CellStates::default(),
            },
            model: PhantomData,
        }
    }

    /// Marks the images as decorative, whose names then go unread, such as a portrait beside its name.
    ///
    /// # Panics
    ///
    /// When [`url_with`](Self::url_with) links them, so that the panel fails to boot: a link needs a name.
    #[track_caller]
    pub fn decorative(mut self) -> Self {
        self.spec.builtin.decorative = true;
        self.spec.check_link();
        self
    }
}

pub(crate) fn named_images<V: IntoIterator<Item: Into<NamedImage>>>(images: V) -> Vec<NamedImage> {
    images.into_iter().map(Into::into).collect()
}

impl<M, V, A: StoredImages> ImageColumn<M, V, A> {
    /// Lets users sort the table by this column.
    pub fn sortable(mut self) -> Self {
        self.spec.column.set_sortable();
        self
    }

    /// Reads the images from the disk named `disk`: the column holds their paths, which the list
    /// shows by their URLs. The files of the disk named `public` have public URLs, and any other
    /// disk's have signed URLs that last 30 minutes, for the records the user may view, unless
    /// [`visibility`](Self::visibility) says otherwise.
    pub fn disk(mut self, disk: impl Into<String>) -> Self {
        self.spec.column.storage_mut().set_disk(disk.into());
        self
    }

    /// Whether the images' URLs are public, or signed URLs that last 30 minutes. A column with a
    /// visibility and no [`disk`](Self::disk) reads the images from the default disk.
    pub fn visibility(mut self, visibility: FileVisibility) -> Self {
        self.spec.column.storage_mut().set_visibility(visibility);
        self
    }

    /// Opens each image over the page, where the user zooms, walks through a
    /// list's images and downloads them. The server reads the first bytes of each file that shows, and
    /// one that is no PNG, JPEG, GIF, WebP or AVIF, such as an SVG, shows without opening. The panel
    /// refuses to boot when the column names neither a [`disk`](Self::disk) nor a
    /// [`visibility`](Self::visibility).
    ///
    /// # Panics
    ///
    /// When [`url_with`](Self::url_with) links the images, which a click then opens too, so that the
    /// panel fails to boot.
    #[track_caller]
    pub fn openable(mut self) -> Self {
        self.spec.builtin.openable = true;
        self.spec.check_link();
        self.spec.column.set_opens_images();
        self
    }
}

impl<M, V, A> ImageColumn<M, V, A> {
    /// Links each record's image to the URL that `url` gives it, or to its row's page for `None` or a
    /// URL that isn't safe to follow, as in `url_with(|book: &Book| Some(book.publisher_url.clone()))`.
    /// The list runs it on the server, for each row. A URL into the panel opens as a visit of the
    /// panel, and any other in place of it, unless [`open_url_in_new_tab`](Self::open_url_in_new_tab).
    ///
    /// # Panics
    ///
    /// When the images are openable, which a click then opens too, or decorative, which leaves the
    /// link without a name, so that the panel fails to boot.
    #[track_caller]
    pub fn url_with(mut self, url: impl Fn(&M) -> Option<String> + Send + Sync + 'static) -> Self
    where
        M: 'static,
    {
        self.spec.cells.url = Some(RecordFn::new(url));
        self.spec.check_link();
        self
    }

    /// Opens the URL of [`url_with`](Self::url_with) in a new tab.
    pub fn open_url_in_new_tab(mut self) -> Self {
        self.spec.builtin.open_url_in_new_tab = true;
        self
    }

    /// Shows the first image at the start of the record's card, beside its lines, as a portrait or a cover tells the
    /// record at a glance. The card shows where the table's container is too narrow for its rows. Without a column
    /// that takes a place on the card, the first image column that isn't hidden by default takes this one.
    pub fn card_image(mut self) -> Self {
        self.spec.column.set_card(crate::schema::CardRole::Image);
        self
    }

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

    /// Sets the height of each image, in CSS pixels. It defaults to 40.
    pub fn image_height(mut self, pixels: u16) -> Self {
        self.spec.builtin.size = Some(pixels);
        self
    }

    /// Sets the width of each image, in CSS pixels. Without one, an image keeps its aspect ratio at
    /// its height.
    pub fn image_width(mut self, pixels: u16) -> Self {
        self.spec.builtin.image_width = Some(pixels);
        self
    }

    /// Sets both the height and the width of each image, in CSS pixels.
    pub fn image_size(self, pixels: u16) -> Self {
        self.image_height(pixels).image_width(pixels)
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
        assert!(pixels <= 8, "`ring` takes 0 to 8 pixels, not {pixels}");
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

column!(ImageColumn<V, A>);

impl ImageColumnSpec {
    #[track_caller]
    fn check_link(&self) {
        if self.cells.url.is_none() {
            return;
        }
        let name = self.column.name();
        assert!(
            !self.builtin.openable,
            "the `{name}` column's images open over the page and link to a URL: drop `openable` or `url_with`"
        );
        assert!(
            !self.builtin.decorative,
            "the `{name}` column links images that are decorative, and a link needs a name: call `alt` in place of `decorative`"
        );
    }
}

impl ColumnSpec for ImageColumnSpec {
    fn to_schema(&self) -> schema::Column {
        schema::ImageColumn {
            column: self.column.base(),
            alt: self.alt.as_ref().map(Label::text),
            ..self.builtin.clone()
        }
        .into()
    }

    fn column(&self) -> &Column {
        &self.column
    }

    fn column_mut(&mut self) -> &mut Column {
        &mut self.column
    }

    fn is_lazy(&self) -> bool {
        self.loader.is_some()
    }

    fn cell_state(&self, record: &ErasedRecord<'_>) -> Option<schema::CellState> {
        self.cells.of(record)
    }

    fn load(&self, records: &[ErasedRecord<'_>]) -> Option<BoxFuture<'static, Vec<Value>>> {
        self.loader.as_ref().map(|load| load(records))
    }
}

impl<M: 'static, V: 'static> TableColumn<M> for ImageColumn<M, V, Described> {
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec> {
        Box::new(self.spec)
    }
}

impl<M: 'static> TableColumn<M> for ImageColumn<M, Vec<String>, Loaded> {
    fn into_spec(self: Box<Self>) -> Box<dyn ColumnSpec> {
        Box::new(self.spec)
    }
}

/// A column of a list that shows images from a disk.
#[derive(Debug)]
pub struct ListedImages<'a> {
    pub(crate) name: &'static str,
    pub(crate) storage: &'a FileStorage,
    /// Whether a column of the record holds their paths, rather than a related record or a function.
    pub(crate) is_own: bool,
}

// An openable image costs a read of its disk, so a list reads a few rows at once.
const CONCURRENT_ROWS: usize = 8;

/// Puts the URLs of the images in place of their paths in `records`, the list's paginator, for each
/// column of `table` that reads its images from a disk. A private image's URL is signed, and only
/// for a record whose abilities in `can`, by the route key in its attribute `route_key`, hold `view`:
/// any other record shows none. A program's list keeps the paths that `files` says.
pub async fn resolve_image_urls(
    table: &TableSpec,
    records: &mut Value,
    route_key: &str,
    can: &BTreeMap<String, Abilities>,
    files: PrivateFiles,
) -> laravel::Result<()> {
    let columns: Vec<_> = table
        .iter_columns()
        .filter_map(|column| Some((column.name(), column.storage()?, column.opens_images())))
        .collect();
    let Some(rows) = records.get_mut("data").and_then(Value::as_array_mut) else {
        return Ok(());
    };
    let rows: Vec<_> = rows
        .iter_mut()
        .map(|row| {
            let may_view = option_text(&row[route_key])
                .and_then(|key| can.get(&key))
                .is_some_and(|abilities| abilities.contains(&schema::props::RecordAbility::View));
            resolve_row_images(&columns, row, may_view, files)
        })
        .collect();
    iter(rows).buffered(CONCURRENT_ROWS).try_collect().await
}

async fn resolve_row_images(
    columns: &[(&str, &FileStorage, bool)],
    row: &mut Value,
    may_view: bool,
    files: PrivateFiles,
) -> laravel::Result<()> {
    for (name, storage, opens) in columns {
        let Some(value) = row.get_mut(*name) else { continue };
        if !storage.is_public() && !may_view {
            *value = Value::Null;
            continue;
        }
        if files.is_path(storage) {
            continue;
        }
        if *opens {
            *value = openable_images(storage, value.take(), false).await?;
            continue;
        }
        match value {
            Value::String(path) => *path = storage.url(path).await?,
            Value::Array(paths) => {
                for path in paths {
                    if let Value::String(path) = path {
                        *path = storage.url(path).await?;
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use schemars::JsonSchema;
    use serde::{Deserialize, Serialize};
    use serde_json::{Value, json};

    use super::*;
    use crate::entries::tests::record;
    use crate::form::{Change, Read, Save};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;

    #[derive(Debug, Serialize, Deserialize, JsonSchema)]
    pub struct Photo {
        file: String,
        media: u32,
    }

    impl From<Photo> for NamedImage {
        fn from(photo: Photo) -> Self {
            Self {
                name: photo.file,
                ..Self::default()
            }
        }
    }

    pub struct Photos;

    impl<M: Sync> RelatedValue<M> for Photos {
        type Value = Vec<Photo>;

        async fn load(&self, records: &[&M], _read: &Read) -> laravel::Result<Vec<Vec<Photo>>> {
            let photo = |media| Photo {
                file: "hall.png".into(),
                media,
            };
            Ok((0..records.len()).map(|_| vec![photo(1)]).collect())
        }

        async fn save(&self, _record: &M, _value: Vec<Photo>, _save: &Save<'_>) -> laravel::Result<Option<Change>> {
            Ok(None)
        }
    }

    #[derive(Clone)]
    struct Hall;

    #[test]
    fn a_related_value_shows_its_images_by_their_names() {
        let photos = ImageColumn::<Hall, _, _>::related("photos", Photos)
            .square()
            .limit(3)
            .spec;
        let shown = serde_json::to_value(photos.to_schema()).unwrap();
        assert_eq!((&shown["lazy"], &shown["limit"]), (&json!(true), &json!(3)));
        assert!(photos.is_lazy() && shown.get("alt").is_none());
        let loaded = ready(photos.load(&[ErasedRecord::new("halls", &Hall)]).unwrap()).unwrap();
        assert_eq!(loaded, [json!([{ "name": "hall.png" }])]);
    }

    fn schema<V: 'static>(column: ImageColumn<Post, V, Described>) -> Value {
        serde_json::to_value(column.spec.to_schema()).unwrap()
    }

    #[test]
    fn an_image_is_described_or_decorative() {
        let cover = schema(ImageColumn::new(Post::BODY).alt("Cover").circular().image_size(48));
        assert_eq!(cover["component"], json!("ImageColumn"));
        assert_eq!((&cover["alt"], &cover["circular"]), (&json!("Cover"), &json!(true)));
        assert_eq!((&cover["size"], &cover["imageWidth"]), (&json!(48), &json!(48)));
        assert!(cover.get("decorative").is_none());

        let cover = schema(ImageColumn::new(Post::TITLE).default_url("/cover.png").decorative());
        assert_eq!(cover["decorative"], json!(true));
        assert_eq!(cover["defaultUrl"], json!("/cover.png"));
        assert!(cover.get("alt").is_none());
    }

    #[test]
    fn a_list_of_images_stacks() {
        let tags = schema(ImageColumn::new(Post::TAGS).alt("Tag").stacked().limit(3).sortable());
        assert_eq!((&tags["stacked"], &tags["limit"]), (&json!(true), &json!(3)));
        assert_eq!(tags["sortable"], json!(true));

        let tags = schema(
            ImageColumn::new(Post::TAGS)
                .decorative()
                .square()
                .stacked()
                .ring(3)
                .overlap(12)
                .wrap(),
        );
        assert_eq!(
            [&tags["square"], &tags["ring"], &tags["overlap"], &tags["wrap"]],
            [&json!(true), &json!(3), &json!(12), &json!(true)]
        );
    }

    #[test]
    fn an_image_links_to_the_url_of_its_record() {
        let linked = |url: &'static str| {
            let cover = ImageColumn::new(Post::BODY)
                .alt("Cover")
                .url_with(move |_: &Post| Some(url.to_owned()))
                .open_url_in_new_tab();
            assert_eq!(
                serde_json::to_value(cover.spec.to_schema()).unwrap()["openUrlInNewTab"],
                json!(true)
            );
            cover.spec.cell_state(&record(&Post)).and_then(|cell| cell.url)
        };
        assert_eq!(linked("/covers/1").as_deref(), Some("/covers/1"));
        assert_eq!(linked("javascript:alert(1)"), None);
    }

    #[test]
    #[should_panic(expected = "drop `openable` or `url_with`")]
    fn an_image_opens_over_the_page_or_links() {
        let _ = ImageColumn::new(Post::BODY)
            .alt("Cover")
            .url_with(|_: &Post| None)
            .openable();
    }

    #[test]
    #[should_panic(expected = "a link needs a name")]
    fn a_decorative_image_links_nowhere() {
        let _ = ImageColumn::new(Post::BODY).decorative().url_with(|_: &Post| None);
    }

    #[test]
    #[should_panic(expected = "`ring` takes 0 to 8 pixels, not 9")]
    fn a_ring_is_at_most_eight_pixels_wide() {
        let _ = ImageColumn::new(Post::TAGS).decorative().stacked().ring(9);
    }
}
