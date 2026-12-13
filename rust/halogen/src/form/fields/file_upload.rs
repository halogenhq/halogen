//! [`FileUpload`], one field end to end: where its files are stored and who may read them, the
//! upload that waits for a save, the rules each file passes, and the save that stores the record's
//! files and deletes those it no longer holds. It stays one file because each part follows the same
//! upload.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::http::UploadedFile;
use laravel::storage::{self, Disk};
use laravel::stream::TryStreamExt;
use laravel::time::ToSpan;
use laravel::validation::{self, InputValue, InvalidInput, Message, Rule, RuleError, ValidationRule};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::repeater::{item_fields, located};
use super::repeater_relationship::ItemKeys;
use super::rich_editor::Content;
use crate::broadcast::key_text;
use crate::collaboration::sync::Attachment;
use crate::form::{Field, FieldAccess, Form, FormValue, List, Operation, RuleKind, field};
use crate::model_column::{FileNames, FilePath, ModelColumn};
use crate::resource::BoxFuture;
use crate::schema::{self, AspectRatio, ImageDimensions, PanelLayout};

/// Where uploads wait on the panel's files disk until a save stores them, as Livewire's `livewire-tmp`.
pub(crate) const TEMPORARY_DIRECTORY: &str = "halogen-tmp";

/// How long an upload waits for a save: a token older than this is stale, and `halogen:prune` deletes
/// its file.
pub(crate) const UPLOAD_LIFETIME_HOURS: i64 = 24;

/// How long the URL of a private file's preview lasts, as Filament's.
const PREVIEW_LIFETIME_MINUTES: i64 = 30;

/// The size that an avatar's image is cropped and scaled to, in pixels, as Filament's.
const AVATAR_SIZE: u32 = 500;

/// Who may download a stored file: anyone with its URL, or only the holders of a signed URL that
/// expires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileVisibility {
    /// On the public disk, at a URL that anyone may open.
    Public,
    /// On a private disk, at a signed URL that expires.
    Private,
}

/// The disk that holds a field's or a column's files, and whether their URLs are public.
#[derive(Debug, Clone, Default)]
pub(crate) struct FileStorage {
    disk: Option<String>,
    visibility: Option<FileVisibility>,
}

impl FileStorage {
    pub(crate) fn set_disk(&mut self, disk: String) {
        self.disk = Some(disk);
    }

    pub(crate) fn set_visibility(&mut self, visibility: FileVisibility) {
        self.visibility = Some(visibility);
    }

    /// Whether the files have public URLs: as `visibility` says, or else when the disk is the one
    /// named `public`, as in Filament.
    pub(crate) fn is_public(&self) -> bool {
        match self.visibility {
            Some(visibility) => visibility == FileVisibility::Public,
            None => self.disk.as_deref() == Some("public"),
        }
    }

    /// The disk, or the default disk when none is named.
    fn disk(&self) -> laravel::Result<Disk> {
        disk(self.disk.as_deref())
    }

    /// Whether the file at `path` is on the disk.
    pub(crate) async fn exists(&self, path: &str) -> laravel::Result<bool> {
        self.disk()?.exists(path).await
    }

    /// The URL of the file at `path`: its public URL, or for a private file, a signed URL that lasts
    /// 30 minutes.
    pub(crate) async fn url(&self, path: &str) -> laravel::Result<String> {
        let disk = self.disk()?;
        if self.is_public() {
            disk.url(path).await
        } else {
            disk.temporary_url(path, PREVIEW_LIFETIME_MINUTES.minutes()).await
        }
    }
}

/// What an upload is for: the form whose save, or the modal whose run, takes its token. A token binds
/// to its target and to its field's path within it, so that a token uploaded for a lenient field, or
/// for an action's modal, never fills another field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum UploadTarget {
    /// A resource's create or edit form, by the resource's slug.
    Resource(String),
    /// The modal of one of a resource's actions, by the resource's slug and the action's name.
    ResourceAction(String, String),
    /// A schema page's form, by the page's slug.
    Page(String),
    /// A record page's form on one record, by the page's path under the panel, as
    /// `posts/12/seo-preview`.
    RecordPage(String),
    /// The modal of one of a page's header actions, by the page's slug and the action's name.
    PageAction(String, String),
}

impl UploadTarget {
    /// What a token for the field at `path`, such as `cover` or a repeater item's `speakers.photo`,
    /// binds to.
    fn binding(&self, path: &str) -> String {
        let target = match self {
            Self::Resource(slug) => format!("resource:{slug}"),
            Self::ResourceAction(slug, action) => format!("resource:{slug}:action:{action}"),
            Self::Page(slug) => format!("page:{slug}"),
            Self::RecordPage(path) => format!("record-page:{path}"),
            Self::PageAction(slug, action) => format!("page:{slug}:action:{action}"),
        };
        format!("{target}:field:{path}")
    }
}

/// What a stored file is named after the name it had on the user's computer.
#[derive(Clone)]
pub(super) struct FileNameFn(Arc<dyn Fn(&str) -> String + Send + Sync>);

impl fmt::Debug for FileNameFn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileNameFn")
    }
}

/// What a file field uploads and where its saves store the files: a file upload's value, or the
/// attachments of a rich editor's content.
#[derive(Debug, Clone, Default)]
pub(crate) struct Upload {
    pub(super) storage: FileStorage,
    pub(super) directory: String,
    pub(super) rules: FileRules,
    /// How the rich content whose attachments are the files holds them, for a rich editor.
    pub(super) content: Option<Content>,
    /// The field that holds the names the files had on the user's computer.
    pub(super) names: Option<&'static str>,
    pub(super) file_name: Option<FileNameFn>,
}

impl Upload {
    pub(crate) fn rules(&self) -> &FileRules {
        &self.rules
    }

    /// The field that holds the names the files had on the user's computer, if any.
    pub(crate) fn names_field(&self) -> Option<&'static str> {
        self.names
    }

    /// The rich content whose attachments the files are, for an editor.
    pub(crate) fn content(&self) -> Option<&Content> {
        self.content.as_ref()
    }

    /// The URL of the disk's root, which Markdown holds its stored images under, as their URLs
    /// start with it; `None` for any other field.
    async fn base(&self) -> laravel::Result<Option<String>> {
        match &self.content {
            Some(content) if content.is_markdown() => {
                let url = self.storage.url("_").await?;
                Ok(Some(url.strip_suffix('_').unwrap_or(&url).to_owned()))
            }
            _ => Ok(None),
        }
    }

    /// The paths or tokens of the files that the field's JSON `value` holds, or `None` when it holds
    /// something else.
    fn items(&self, value: &Value, base: Option<&str>) -> Option<Vec<String>> {
        if let Some(content) = &self.content {
            return Some(content.attachment_ids(value, base));
        }
        match value {
            Value::Null => Some(Vec::new()),
            Value::String(item) => Some(vec![item.clone()]),
            Value::Array(items) => items.iter().map(|item| item.as_str().map(str::to_owned)).collect(),
            _ => None,
        }
    }

    /// The paths of the files that a stored record's `value` holds.
    fn paths(&self, value: &Value, base: Option<&str>) -> BTreeSet<String> {
        match &self.content {
            Some(content) => content.attachment_ids(value, base).into_iter().collect(),
            None => paths(value).into_iter().map(str::to_owned).collect(),
        }
    }

    /// Puts in `value` the path that `settled` gives each of its paths and tokens, and for rich
    /// content, the URL that `urls` gives each path.
    fn settle(
        &self,
        value: &mut Value,
        base: Option<&str>,
        settled: &BTreeMap<String, String>,
        urls: &BTreeMap<String, String>,
    ) {
        if let Some(content) = &self.content {
            content.attach(value, base, |id| {
                settled.get(id).map(|path| (path.clone(), urls.get(path).cloned()))
            });
            return;
        }
        let settle = |item: &mut Value| {
            if let Some(path) = item.as_str().and_then(|item| settled.get(item)) {
                *item = Value::String(path.clone());
            }
        };
        match value {
            Value::Array(items) => items.iter_mut().for_each(settle),
            item => settle(item),
        }
    }

    /// Where a save stores the upload named `name` on the user's computer, which waits at
    /// `temporary`: in the field's directory, under a random name of its own with the upload's
    /// extension, or with `file_name_with`, under the name it gives in a random directory of its
    /// own. Each save that takes the upload stores its own copy, so that two saves that take one
    /// token, side by side, never share a file, which replacing one record's file or rolling back
    /// the other save would delete.
    fn destination(&self, name: &str, temporary: &str) -> String {
        let file = match &self.file_name {
            Some(FileNameFn(file_name)) => format!(
                "{}/{}",
                laravel::str::random(40),
                safe_name(&file_name(&safe_name(name)))
            ),
            None => {
                let stored = temporary.rsplit('/').next().unwrap_or(temporary);
                match stored.rsplit_once('.') {
                    Some((_, extension)) if !extension.is_empty() => {
                        format!("{}.{extension}", laravel::str::random(40))
                    }
                    _ => laravel::str::random(40),
                }
            }
        };
        match self.directory.as_str() {
            "" => file,
            directory => format!("{directory}/{file}"),
        }
    }
}

/// `name` as one segment of a path: its last segment, or a random name when nothing of it is left.
fn safe_name(name: &str) -> String {
    let name = name.rsplit(['/', '\\']).next().unwrap_or_default().trim();
    if name.is_empty() || name == "." || name == ".." {
        laravel::str::random(40)
    } else {
        name.to_owned()
    }
}

/// The checks of each upload of a file field, which the upload request validates the file with, and
/// which a save checks again on the file that waits for it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FileRules {
    pub(super) image: bool,
    pub(super) accepted_file_types: Vec<String>,
    pub(super) min_size: Option<u32>,
    pub(super) max_size: Option<u32>,
    pub(super) dimensions: Option<ImageDimensions>,
    pub(super) aspect_ratio: Option<AspectRatio>,
    /// What the upload's messages call the field, as its save's do, where they'd name the request's `file`.
    #[serde(default)]
    pub(super) label: Option<String>,
}

impl FileRules {
    /// What the upload's messages call the field that the rules check.
    pub(crate) fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    pub(crate) fn rules(&self) -> Vec<Rule> {
        let mut rules = Vec::new();
        if self.image {
            rules.push(Rule::image());
        }
        if !self.accepted_file_types.is_empty() {
            rules.push(Rule::mimes(self.accepted_file_types.iter().cloned()));
        }
        if let Some(min) = self.min_size {
            rules.push(Rule::min_kilobytes(min as usize));
        }
        if let Some(max) = self.max_size {
            rules.push(Rule::max_kilobytes(max as usize));
        }
        if let Some(shape) = self.shape() {
            rules.push(Rule::custom(shape));
        }
        rules
    }

    fn shape(&self) -> Option<ImageShape> {
        (self.dimensions.is_some() || self.aspect_ratio.is_some()).then_some(ImageShape {
            dimensions: self.dimensions.unwrap_or_default(),
            aspect_ratio: self.aspect_ratio,
        })
    }

    /// Why the upload that waits at `path` of `disk` no longer passes the rules, which a save checks
    /// again in case they changed since the upload: its size, or its image's shape.
    async fn problem(&self, disk: &Disk, path: &str) -> laravel::Result<Option<Problem>> {
        let size = disk.size(path).await?;
        if let Some(min) = self.min_size.filter(|&min| size < u64::from(min) * 1024) {
            return Ok(Some(Problem::MinSize(min)));
        }
        if let Some(max) = self.max_size.filter(|&max| size > u64::from(max) * 1024) {
            return Ok(Some(Problem::MaxSize(max)));
        }
        let Some(shape) = self.shape() else {
            return Ok(None);
        };
        Ok(shape.problem(&disk.get(path).await?))
    }
}

/// Why a file fails a rule, which an upload's rule rejects it with, and a save, which checks it again,
/// words for its field. Validation messages are English until laravel-rust translates them (U7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Problem {
    MinSize(u32),
    MaxSize(u32),
    NotImage,
    MinWidth(u32),
    MaxWidth(u32),
    MinHeight(u32),
    MaxHeight(u32),
    /// The width's and the height's shares of the shape that the image must have.
    AspectRatio(u32, u32),
}

impl Problem {
    /// The message that the upload's rule rejects the file with.
    fn message(self) -> Message {
        match self {
            Self::MinSize(min) => {
                Message::new("The :attribute field must be at least :min kilobytes.").with("min", min.to_string())
            }
            Self::MaxSize(max) => Message::new("The :attribute field must not be greater than :max kilobytes.")
                .with("max", max.to_string()),
            Self::NotImage => Message::new("The :attribute field must be an image."),
            Self::MinWidth(pixels) => Message::new("The :attribute field must be at least :pixels pixels wide.")
                .with("pixels", pixels.to_string()),
            Self::MaxWidth(pixels) => Message::new("The :attribute field must be at most :pixels pixels wide.")
                .with("pixels", pixels.to_string()),
            Self::MinHeight(pixels) => Message::new("The :attribute field must be at least :pixels pixels tall.")
                .with("pixels", pixels.to_string()),
            Self::MaxHeight(pixels) => Message::new("The :attribute field must be at most :pixels pixels tall.")
                .with("pixels", pixels.to_string()),
            Self::AspectRatio(w, h) => Message::new("The :attribute field must have an aspect ratio of :ratio.")
                .with("ratio", format!("{w}:{h}")),
        }
    }

    /// Adds the message for the field labelled `name` to `errors`, under `key`.
    fn add(self, errors: &mut InvalidInput, key: &str, name: &str) {
        match self {
            Self::MinSize(min) => errors.add(key, format!("The {name} field must be at least {min} kilobytes.")),
            Self::MaxSize(n) => errors.add(key, format!("The {name} field must not be greater than {n} kilobytes.")),
            Self::NotImage => errors.add(key, format!("The {name} field must be an image.")),
            Self::MinWidth(px) => errors.add(key, format!("The {name} field must be at least {px} pixels wide.")),
            Self::MaxWidth(px) => errors.add(key, format!("The {name} field must be at most {px} pixels wide.")),
            Self::MinHeight(px) => errors.add(key, format!("The {name} field must be at least {px} pixels tall.")),
            Self::MaxHeight(px) => errors.add(key, format!("The {name} field must be at most {px} pixels tall.")),
            Self::AspectRatio(w, h) => {
                errors.add(key, format!("The {name} field must have an aspect ratio of {w}:{h}."))
            }
        };
    }
}

/// The bounds of an image's width, height and shape, which a file field's `image_dimensions` and
/// `image_aspect_ratio` set, checked on the image's header.
#[derive(Debug, Clone, Copy)]
struct ImageShape {
    dimensions: ImageDimensions,
    aspect_ratio: Option<AspectRatio>,
}

impl ImageShape {
    /// Why the image whose file starts with `bytes` is out of bounds, if it is.
    fn problem(&self, bytes: &[u8]) -> Option<Problem> {
        let Ok(size) = imagesize::blob_size(bytes) else {
            return Some(Problem::NotImage);
        };
        let (width, height) = (size.width as u64, size.height as u64);
        let bounds = &self.dimensions;
        if let Some(min) = bounds.min_width.filter(|&min| width < u64::from(min)) {
            return Some(Problem::MinWidth(min));
        }
        if let Some(max) = bounds.max_width.filter(|&max| width > u64::from(max)) {
            return Some(Problem::MaxWidth(max));
        }
        if let Some(min) = bounds.min_height.filter(|&min| height < u64::from(min)) {
            return Some(Problem::MinHeight(min));
        }
        if let Some(max) = bounds.max_height.filter(|&max| height > u64::from(max)) {
            return Some(Problem::MaxHeight(max));
        }
        let ratio = self.aspect_ratio?;
        // Laravel's `dimensions` rule allows an image a pixel of rounding.
        let wanted = f64::from(ratio.width) / f64::from(ratio.height);
        let tolerance = 1.0 / (width.min(height) as f64 + 1.0);
        ((wanted - width as f64 / height.max(1) as f64).abs() > tolerance)
            .then_some(Problem::AspectRatio(ratio.width, ratio.height))
    }
}

impl ValidationRule for ImageShape {
    async fn validate(&self, field: &validation::Field<'_>) -> Result<(), RuleError> {
        let Some(file) = field.value.and_then(InputValue::as_file) else {
            return Ok(());
        };
        match self.problem(&file.bytes().await?) {
            Some(problem) => Err(field.reject(problem.message())),
            None => Ok(()),
        }
    }
}

/// What a file field shows and does in the browser, beyond its rules.
#[derive(Debug, Clone, Default)]
struct Display {
    avatar: bool,
    image_editor: bool,
    image_editor_aspect_ratios: Vec<AspectRatio>,
    circle_cropper: bool,
    automatically_crop_to: Option<AspectRatio>,
    automatically_resize_to_width: Option<u32>,
    min_files: Option<u32>,
    max_files: Option<u32>,
    downloadable: bool,
    openable: bool,
    without_previews: bool,
    without_deleting: bool,
    without_pasting: bool,
    panel_layout: Option<PanelLayout>,
    append_files: bool,
    max_parallel_uploads: Option<u32>,
}

/// A drop zone that uploads files as the user picks them, drops them or pastes them, for a column
/// that holds a file's path, or with a list column, such as `Json<Vec<String>>`, the paths of several
/// files. It works in a resource's form, in an action's modal, on a schema page and in a repeater's
/// items.
///
/// Each file uploads on its own to `POST {panel}/uploads`, which validates it, keeps it on the
/// panel's files disk for a day, and answers a token that the form submits in its place. The token
/// binds to the form or the modal that the field belongs to and to the field's path in it. A save
/// takes only the tokens that this session uploaded for the field, and the paths that the record being
/// edited already holds: any other value, such as another record's path, is a `422`, as Filament 6
/// rejects tampered paths. The save copies each upload to the field's disk and directory within its
/// transaction, under a random name of its own, and once it commits, deletes the upload and the files
/// the record no longer holds.
///
/// An image may pass through the browser before it uploads: turned upright by its EXIF orientation,
/// cropped by the user in the [image editor](Self::image_editor) or to
/// [`automatically_crop_to`](Self::automatically_crop_to), and scaled down to
/// [`automatically_resize_to_width`](Self::automatically_resize_to_width). The rules of each file,
/// such as [`image_dimensions`](Self::image_dimensions), are checked at upload and again on the save
/// that takes it.
///
/// ```ignore
/// FileUpload::new(Post::cover).image().disk("public").directory("covers").max_size_kb(2048)
/// FileUpload::new(Post::attachments).accepted_file_types(["application/pdf"]).reorderable()
/// ```
pub struct FileUpload<M, V> {
    field: Field,
    multiple: bool,
    reorderable: bool,
    reorderable_with_buttons: bool,
    display: Display,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> std::fmt::Debug for FileUpload<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FileUpload")
            .field("multiple", &self.multiple)
            .field("reorderable", &self.reorderable)
            .field("reorderable_with_buttons", &self.reorderable_with_buttons)
            .finish_non_exhaustive()
    }
}

impl<M, V> FileUpload<M, V> {
    /// A field for one file, or for a list column, as many files as the user picks. It stores them
    /// on the default disk, which is private, at its root.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: FilePath + FormValue,
    {
        let mut field = Field::of(&column, V::NULLABLE);
        field.set_json_schema(V::json_schema);
        if V::LIST {
            field.set_default(Value::Array(Vec::new()));
        }
        field.set_upload(Upload::default());
        Self {
            field,
            multiple: V::LIST,
            reorderable: false,
            reorderable_with_buttons: false,
            display: Display::default(),
            model: PhantomData,
        }
    }

    /// Stores the files on the disk named `disk`, as `config/filesystems` configures it. The files
    /// of the disk named `public` have public URLs, and any other disk's previews use signed URLs
    /// that expire, unless [`visibility`](Self::visibility) says otherwise.
    pub fn disk(mut self, disk: impl Into<String>) -> Self {
        self.upload_mut().storage.set_disk(disk.into());
        self
    }

    /// Stores the files in `directory` of the disk, such as `"covers"`.
    pub fn directory(mut self, directory: &str) -> Self {
        self.upload_mut().directory = directory.trim_matches('/').to_owned();
        self
    }

    /// Whether the previews use the files' public URLs, or signed URLs that last 30 minutes.
    pub fn visibility(mut self, visibility: FileVisibility) -> Self {
        self.upload_mut().storage.set_visibility(visibility);
        self
    }

    /// Takes only images, as the `image` rule checks them by their content, and previews them.
    pub fn image(mut self) -> Self {
        self.upload_mut().rules.image = true;
        self
    }

    /// A round portrait, such as a person's photo: one square image, which the browser crops about
    /// its middle and scales to 500 pixels before it uploads, shown in a circle.
    pub fn avatar(mut self) -> Self {
        self.display.avatar = true;
        self.image()
            .image_aspect_ratio(AspectRatio::SQUARE)
            .automatically_crop_to(AspectRatio::SQUARE)
            .automatically_resize_to_width(AVATAR_SIZE)
    }

    /// Opens each image the user picks in an editor first, where they crop, turn and flip it before
    /// it uploads. The crop keeps the field's [`image_aspect_ratio`](Self::image_aspect_ratio), or
    /// else is free.
    pub fn image_editor(mut self) -> Self {
        self.display.image_editor = true;
        self.image()
    }

    /// Offers these shapes in the image editor, which opens with the first, as in
    /// `image_editor_aspect_ratios([AspectRatio::new(16, 9), AspectRatio::SQUARE])`.
    pub fn image_editor_aspect_ratios(mut self, ratios: impl IntoIterator<Item = AspectRatio>) -> Self {
        self.display.image_editor_aspect_ratios = ratios.into_iter().collect();
        self.image_editor()
    }

    /// Crops a circle in the image editor, square, which leaves the image's corners transparent.
    pub fn circle_cropper(mut self) -> Self {
        self.display.circle_cropper = true;
        self.image_editor()
    }

    /// Crops each image to `ratio` about its middle, in the browser, before it uploads.
    pub fn automatically_crop_to(mut self, ratio: AspectRatio) -> Self {
        self.display.automatically_crop_to = Some(ratio);
        self.image()
    }

    /// Scales each image wider than `pixels` down to that width, in the browser, before it uploads.
    pub fn automatically_resize_to_width(mut self, pixels: u32) -> Self {
        self.display.automatically_resize_to_width = Some(pixels);
        self.image()
    }

    /// Takes only files of these types: MIME types such as `application/pdf` or `image/*`, or
    /// extensions such as `pdf`, which the `mimes` rule checks by the file's content.
    pub fn accepted_file_types<S: Into<String>>(mut self, types: impl IntoIterator<Item = S>) -> Self {
        self.upload_mut().rules.accepted_file_types = types.into_iter().map(Into::into).collect();
        self
    }

    /// Takes files of at least `kilobytes` kilobytes of 1,024 bytes.
    pub fn min_size_kb(mut self, kilobytes: u32) -> Self {
        self.upload_mut().rules.min_size = Some(kilobytes);
        self
    }

    /// Takes files of at most `kilobytes` kilobytes of 1,024 bytes. An upload request also stays
    /// under the server's upload limit, 16 MB unless `LimitUploads` raises it.
    pub fn max_size_kb(mut self, kilobytes: u32) -> Self {
        self.upload_mut().rules.max_size = Some(kilobytes);
        self
    }

    /// Takes only images within `dimensions`, in pixels, as in
    /// `image_dimensions(ImageDimensions::new().min_width(1200))`.
    pub fn image_dimensions(mut self, dimensions: ImageDimensions) -> Self {
        self.upload_mut().rules.dimensions = Some(dimensions);
        self.image()
    }

    /// Takes only images of the shape `ratio`, within a pixel of rounding, as in
    /// `image_aspect_ratio(AspectRatio::new(16, 9))`. The image editor keeps it.
    pub fn image_aspect_ratio(mut self, ratio: AspectRatio) -> Self {
        self.upload_mut().rules.aspect_ratio = Some(ratio);
        self.image()
    }

    /// Requires at least `count` files in the list.
    pub fn min_files(mut self, count: u32) -> Self
    where
        V: List,
    {
        self.display.min_files = Some(count);
        self.field.rules_mut().add_with_keyword(
            RuleKind::MinItems,
            Rule::min_items(count as usize),
            "minItems",
            count.into(),
        );
        self
    }

    /// Takes at most `count` files in the list: the drop zone takes no more once it holds them.
    pub fn max_files(mut self, count: u32) -> Self
    where
        V: List,
    {
        self.display.max_files = Some(count);
        self.field.rules_mut().add_with_keyword(
            RuleKind::MaxItems,
            Rule::max_items(count as usize),
            "maxItems",
            count.into(),
        );
        self
    }

    /// Adds buttons that move each file of a reorderable list up and down, beside its handle.
    pub fn reorderable_with_buttons(mut self) -> Self
    where
        V: List,
    {
        self.reorderable_with_buttons = true;
        self.reorderable()
    }

    /// Lets the user reorder the files of a list, which the column then holds in their order: by
    /// dragging a file's handle, or from the keyboard, with Space on the handle, the arrow keys and
    /// Space again.
    pub fn reorderable(mut self) -> Self
    where
        V: List,
    {
        self.reorderable = true;
        self
    }

    /// Adds new files to the end of a list rather than its start.
    pub fn append_files(mut self) -> Self
    where
        V: List,
    {
        self.display.append_files = true;
        self
    }

    /// Uploads at most `count` of the files that the user picks at once, and the others as those
    /// end. Any upload still waits for a save in flight to end first.
    pub fn max_parallel_uploads(mut self, count: u32) -> Self {
        self.display.max_parallel_uploads = Some(count.max(1));
        self
    }

    /// Offers a link that downloads each stored file, under the name it had on the user's computer
    /// with [`store_file_names_in`](Self::store_file_names_in). A private file's link is signed, and
    /// shows only to a user that the policy lets `view` the record.
    pub fn downloadable(mut self) -> Self {
        self.display.downloadable = true;
        self
    }

    /// Offers a link that opens each stored file in a new tab, signed as a download's is.
    pub fn openable(mut self) -> Self {
        self.display.openable = true;
        self
    }

    /// Shows the files by name alone, without an image's preview.
    pub fn without_previews(mut self) -> Self {
        self.display.without_previews = true;
        self
    }

    /// Keeps the user from removing a file once it is chosen: they replace one, or add others.
    pub fn without_deleting(mut self) -> Self {
        self.display.without_deleting = true;
        self
    }

    /// Leaves a file pasted into the drop zone alone, rather than uploading it.
    pub fn without_pasting(mut self) -> Self {
        self.display.without_pasting = true;
        self
    }

    /// Lays out the files as `layout` says, such as `PanelLayout::Grid` for photos side by side.
    pub fn panel_layout(mut self, layout: PanelLayout) -> Self {
        self.display.panel_layout = Some(layout);
        self
    }

    /// Keeps the names that the files had on the user's computer in `column`, a field of the same
    /// form, such as `Hidden::new(Meetup::slide_names)`: a list's names by path in a JSON object, or
    /// one file's name. The save writes them from the uploads it takes, whatever the input holds for
    /// the column, and the field shows and downloads the files under them. The stored files keep
    /// their generated names.
    ///
    /// # Panics
    ///
    /// When `column` holds one name and the field a list, or the other way round.
    #[track_caller]
    pub fn store_file_names_in<C, N>(mut self, column: C) -> Self
    where
        C: ModelColumn<M, Value = N>,
        N: FileNames,
        V: FormValue,
    {
        assert!(
            N::LIST == V::LIST,
            "`{}` holds {} but `{}` {}",
            self.field.name(),
            if V::LIST { "a list of files" } else { "one file" },
            column.name(),
            if N::LIST { "the names of a list" } else { "one name" },
        );
        self.upload_mut().names = Some(column.name());
        self
    }

    /// Stores each file under the name that `name` gives it from the name it had on the user's
    /// computer, rather than a random name, in a random directory of its own within
    /// [`directory`](Self::directory), so that two files of one name never meet. `name` receives the last segment of
    /// the file's name, without any directory, and only the last segment of what it gives counts.
    pub fn file_name_with(mut self, name: impl Fn(&str) -> String + Send + Sync + 'static) -> Self {
        self.upload_mut().file_name = Some(FileNameFn(Arc::new(name)));
        self
    }

    fn upload_mut(&mut self) -> &mut Upload {
        self.field.upload_mut().expect("`new` sets the field's upload")
    }

    fn to_builtin(&self) -> schema::FileUpload {
        let upload = self.field.upload();
        let rules = upload.map(Upload::rules).cloned().unwrap_or_default();
        let display = self.display.clone();
        schema::FileUpload {
            field: self.field.base(),
            multiple: self.multiple,
            reorderable: self.reorderable,
            reorderable_with_buttons: self.reorderable_with_buttons,
            image: rules.image,
            avatar: display.avatar,
            accepted_file_types: rules.accepted_file_types,
            min_size: rules.min_size,
            max_size: rules.max_size,
            min_files: display.min_files,
            max_files: display.max_files,
            image_dimensions: rules.dimensions,
            image_aspect_ratio: rules.aspect_ratio,
            image_editor: display.image_editor,
            image_editor_aspect_ratios: display.image_editor_aspect_ratios,
            circle_cropper: display.circle_cropper,
            automatically_crop_to: display.automatically_crop_to,
            automatically_resize_to_width: display.automatically_resize_to_width,
            downloadable: display.downloadable,
            openable: display.openable,
            without_previews: display.without_previews,
            without_deleting: display.without_deleting,
            without_pasting: display.without_pasting,
            panel_layout: display.panel_layout,
            append_files: display.append_files,
            max_parallel_uploads: display.max_parallel_uploads,
            file_names_field: upload.and_then(Upload::names_field).map(str::to_owned),
        }
    }
}

field!(FileUpload<V>);

/// What an upload's token holds: the files disk and the path where the upload waits, what it binds
/// to (see [`UploadTarget`]), the name it had on the user's computer, whose saves take it, and until
/// when, in seconds since the epoch.
#[derive(Debug, Serialize, Deserialize)]
struct Token {
    disk: Option<String>,
    path: String,
    binding: String,
    name: String,
    holder: Holder,
    expires: i64,
}

/// Whose saves take an upload's token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Holder {
    /// The saves of the session it was uploaded in, by its CSRF token.
    Session(String),
    /// The saves of the record whose collaborative document the upload is an attachment of, by the
    /// record's primary key, whoever makes them: the document is the field's value in each open form.
    Document(String),
}

/// The disk named `name`, or the default disk.
pub(crate) fn disk(name: Option<&str>) -> laravel::Result<Disk> {
    match name {
        Some(name) => storage::disk(name),
        None => storage::default_disk(),
    }
}

/// Keeps `file`, uploaded by the user `owner` for the field at `path` of `target`, in that user's own
/// directory of the files disk `files` until a save stores it, and returns the token that the form
/// submits in its place: the upload's details, encrypted with the application's key, bound to the
/// session through its CSRF token, or with `document`, the primary key of the record whose
/// collaborative document the file is attached to, to that record's saves. `halogen:prune` deletes
/// the uploads that no save took within a day.
pub(crate) async fn keep_upload(
    files: Option<&str>,
    owner: &str,
    target: &UploadTarget,
    path: &str,
    file: &UploadedFile,
    document: Option<String>,
) -> laravel::Result<String> {
    let holder = match document {
        Some(key) => Holder::Document(key),
        None => Holder::Session(laravel::session::csrf_token()?),
    };
    let waiting = disk(files)?
        .put_file(&format!("{TEMPORARY_DIRECTORY}/{owner}"), file)
        .await?;
    laravel::crypt::encrypt(Token {
        disk: files.map(str::to_owned),
        path: waiting,
        binding: target.binding(path),
        name: file.client_name().to_owned(),
        holder,
        expires: now() + UPLOAD_LIFETIME_HOURS * 3600,
    })
}

/// The bytes of the uploads of the user `owner` on the files disk `files` that no save has taken yet,
/// and that are still within their day.
pub(crate) async fn pending_upload_bytes(files: Option<&str>, owner: &str) -> laravel::Result<u64> {
    let disk = disk(files)?;
    let paths: Vec<String> = disk
        .files(&format!("{TEMPORARY_DIRECTORY}/{owner}"))
        .try_collect()
        .await?;
    let mut bytes = 0;
    for path in paths {
        if !is_older_than(&disk, &path, UPLOAD_LIFETIME_HOURS * 3600).await? {
            bytes += disk.size(&path).await?;
        }
    }
    Ok(bytes)
}

/// Whether the file at `path` was last written more than `seconds` ago.
pub(crate) async fn is_older_than(disk: &Disk, path: &str, seconds: i64) -> laravel::Result<bool> {
    let cutoff = now() - seconds;
    let modified = disk.last_modified(path).await?.and_then(|time| {
        let since = time.duration_since(std::time::UNIX_EPOCH).ok()?;
        i64::try_from(since.as_secs()).ok()
    });
    Ok(modified.is_some_and(|modified| modified < cutoff))
}

fn now() -> i64 {
    laravel::now().timestamp().as_second()
}

/// The files a save stored, which [`commit`](Self::commit) settles once it is written, and
/// [`discard`](Self::discard) deletes when it fails.
#[derive(Debug, Default)]
#[must_use = "a save commits or discards the files it stored"]
pub struct StoredFiles {
    /// The uploads, on their files disks, which the save copied to `stored`.
    uploads: Vec<(Option<String>, String)>,
    stored: Vec<(FileStorage, String)>,
    /// The files that the record no longer holds.
    replaced: Vec<(FileStorage, String)>,
    /// The attachments of the collaborative editors that the save stored, whose drafts then hold
    /// their paths in place of their tokens.
    attached: Vec<Attached>,
}

/// The uploads that a save stored for the collaborative editor `field`, on `storage`: each one's
/// path, by its token.
#[derive(Debug)]
struct Attached {
    field: &'static str,
    storage: FileStorage,
    paths: BTreeMap<String, String>,
}

impl StoredFiles {
    /// Deletes the uploads that the save stored and the files that the record no longer holds, and
    /// hands the attachments of the collaborative editors, with the URLs that show them, to the
    /// update that settles them in their drafts. A file that can't be deleted is reported, as the
    /// record is already saved.
    pub async fn commit(self) -> laravel::Result<()> {
        for (files, path) in &self.uploads {
            let deleted = match disk(files.as_deref()) {
                Ok(disk) => disk.delete(path).await,
                Err(error) => Err(error),
            };
            if let Err(error) = deleted {
                laravel::report(error);
            }
        }
        delete_all(self.replaced).await;
        let mut documents = BTreeMap::new();
        for Attached { field, storage, paths } in self.attached {
            let mut attachments = BTreeMap::new();
            for (token, path) in paths {
                // Without its URL, the image shows from the one that the edit page gives its path.
                let url = storage.url(&path).await.map_err(laravel::report).ok();
                attachments.insert(token, Attachment { path, url });
            }
            documents.insert(field.to_owned(), attachments);
        }
        crate::collaboration::sync::attached(documents);
        Ok(())
    }

    /// Deletes the files that the save stored, as it wrote nothing. The uploads stay, so that the user
    /// can save again.
    pub async fn discard(self) {
        delete_all(self.stored).await;
    }

    /// Commits the files once `result`, the run that took them, succeeded, or discards them when it
    /// failed, and hands the result on.
    pub(crate) async fn settle<T>(self, result: laravel::Result<T>) -> laravel::Result<T> {
        match result {
            Ok(value) => {
                self.commit().await?;
                Ok(value)
            }
            Err(error) => {
                self.discard().await;
                Err(error)
            }
        }
    }
}

async fn delete_all(files: Vec<(FileStorage, String)>) {
    for (storage, path) in files {
        let deleted = match storage.disk() {
            Ok(disk) => disk.delete(&path).await,
            Err(error) => Err(error),
        };
        if let Err(error) = deleted {
            laravel::report(error);
        }
    }
}

/// One upload that a save copies: where it waits, and where the save stores it.
struct Pending {
    storage: FileStorage,
    token: Token,
    destination: String,
}

/// What the file fields of one save settle: the uploads it copies, the files the record no longer
/// holds, the collaborative editors' attachments among them, and the errors of the values it refuses.
struct Settling<'a> {
    target: &'a UploadTarget,
    /// The session's CSRF token, which binds its uploads; none outside a session, as in an import's
    /// job, which takes no upload.
    session: Option<String>,
    /// The primary key of the record being edited, as text, whose collaborative documents'
    /// attachments the save takes from whichever session uploaded them.
    document: Option<String>,
    errors: InvalidInput,
    pending: Vec<Pending>,
    replaced: Vec<(FileStorage, String)>,
    attached: Vec<Attached>,
}

impl Settling<'_> {
    /// Settles the value that `container` holds for `field`, at `path` within the form, such as
    /// `cover` or `speakers.photo`, whose errors go under `error_key`. `stored` holds the paths
    /// that the record being edited holds for the field, and `kept` gathers those that the save
    /// keeps.
    async fn field(
        &mut self,
        field: &Field,
        path: &str,
        error_key: &str,
        container: &mut Map<String, Value>,
        stored: &BTreeSet<String>,
        kept: &mut BTreeSet<String>,
    ) -> laravel::Result<()> {
        let Some(upload) = field.upload() else {
            return Ok(());
        };
        let Some(value) = container.get_mut(field.name()) else {
            return Ok(());
        };
        let invalid = |errors: &mut InvalidInput, problem: Option<Problem>| {
            let label = field.field_rules().attribute(&field.label());
            match problem {
                Some(problem) => problem.add(errors, error_key, &label),
                None => _ = errors.add(error_key, format!("The selected {label} is invalid.")),
            }
        };
        let base = upload.base().await?;
        let Some(items) = upload.items(value, base.as_deref()) else {
            invalid(&mut self.errors, None);
            return Ok(());
        };
        let binding = self.target.binding(path);
        // Only a field of the form itself, not one in a list's items, has a document of its own.
        let collaborative = path == field.name() && upload.content().is_some_and(Content::is_collaborative);
        let holds = |holder: &Holder| match holder {
            Holder::Session(session) => self.session.as_ref() == Some(session),
            Holder::Document(key) => collaborative && self.document.as_ref() == Some(key),
        };
        let mut settled = BTreeMap::new();
        let mut names = BTreeMap::new();
        let mut retained = Vec::new();
        let mut attached = BTreeMap::new();
        for item in items {
            if stored.contains(&item) {
                kept.insert(item.clone());
                retained.push(item.clone());
                settled.insert(item.clone(), item);
                continue;
            }
            let token = laravel::crypt::decrypt::<Token>(&item)
                .ok()
                .filter(|token| token.binding == binding && holds(&token.holder) && token.expires >= now());
            let Some(token) = token else {
                invalid(&mut self.errors, None);
                break;
            };
            let waiting = disk(token.disk.as_deref())?;
            if !waiting.exists(&token.path).await? {
                invalid(&mut self.errors, None);
                break;
            }
            let shared = self
                .pending
                .iter()
                .find(|other| other.token.disk == token.disk && other.token.path == token.path);
            let destination = match shared {
                Some(other) => other.destination.clone(),
                None => {
                    if let Some(problem) = upload.rules.problem(&waiting, &token.path).await? {
                        invalid(&mut self.errors, Some(problem));
                        break;
                    }
                    let destination = upload.destination(&token.name, &token.path);
                    names.insert(destination.clone(), token.name.clone());
                    self.pending.push(Pending {
                        storage: upload.storage.clone(),
                        token,
                        destination: destination.clone(),
                    });
                    destination
                }
            };
            if collaborative {
                attached.insert(item.clone(), destination.clone());
            }
            settled.insert(item, destination);
        }
        if !attached.is_empty() && self.document.is_some() {
            self.attached.push(Attached {
                field: field.name(),
                storage: upload.storage.clone(),
                paths: attached,
            });
        }
        // Rich content holds its public files by their URLs, as Filament stores them.
        let mut urls = BTreeMap::new();
        if upload.content.is_some() && upload.storage.is_public() {
            for path in settled.values() {
                urls.insert(path.clone(), upload.storage.url(path).await?);
            }
        }
        upload.settle(value, base.as_deref(), &settled, &urls);
        if let Some(column) = upload.names {
            let previous = container.get(column).cloned().unwrap_or(Value::Null);
            let settled = container.get(field.name()).cloned().unwrap_or(Value::Null);
            container.insert(
                column.to_owned(),
                file_names(&settled, &names, stored_names(&previous, &retained)),
            );
        }
        Ok(())
    }
}

/// The names that the names column of a record holds, by path: a list's object, or one file's name,
/// which belongs to the one path of `retained`, the stored paths that the save keeps.
fn stored_names(value: &Value, retained: &[String]) -> BTreeMap<String, String> {
    match (value, retained) {
        (Value::Object(names), _) => names
            .iter()
            .filter_map(|(path, name)| Some((path.clone(), name.as_str()?.to_owned())))
            .collect(),
        (Value::String(name), [path]) => BTreeMap::from([(path.clone(), name.clone())]),
        _ => BTreeMap::new(),
    }
}

/// What the names column holds once a save settles `value`, the field's paths: the name of each path
/// that `uploaded` names or `previous` held, as an object for a list, or one file's name.
fn file_names(value: &Value, uploaded: &BTreeMap<String, String>, previous: BTreeMap<String, String>) -> Value {
    let name = |path: &str| uploaded.get(path).or_else(|| previous.get(path)).cloned();
    match value {
        Value::Array(paths) => Value::Object(
            paths
                .iter()
                .filter_map(Value::as_str)
                .filter_map(|path| Some((path.to_owned(), Value::String(name(path)?))))
                .collect(),
        ),
        Value::String(path) => name(path).map_or(Value::Null, Value::String),
        _ => Value::Null,
    }
}

/// Stores the uploads that the file fields of `form`, and those of its lists' items, submit in
/// `values` for `target`, and puts their paths in place of their tokens. A file field may submit only
/// `null`, the paths that `record`, the record being edited as stored, holds for it, and tokens that
/// this session uploaded for it within a day, whose uploads still wait and still pass its rules: any
/// other value is a `422`, before anything is stored. A token binds to the field's path, so an item
/// field takes only the uploads made for that field of that list, as `speakers.headshot`, and a
/// builder's, for its type of block, as `sections.sponsor.logo`. A rich editor's files are the
/// attachments of its content, which take the same paths and tokens, and a collaborative editor's
/// also take the tokens that any participant of its document uploaded for the record whose primary
/// key is `key`. A field that keeps its files' names writes them into its names column.
///
/// A has-many repeater's items are related records, which `record` holds with their keys, and
/// `keys` holds the keys that the items of the input carried before validation dropped them. A
/// related record keeps its files where no item writes them: a record that no item carries, which a
/// repeater that is `without_deleting` keeps, and a field that the item carrying it doesn't write,
/// which the record's update leaves as it is.
pub(crate) async fn store_files<M: 'static>(
    form: &Form<M>,
    target: &UploadTarget,
    values: &mut Map<String, Value>,
    record: Option<&Value>,
    key: Option<&Value>,
    keys: &ItemKeys,
) -> laravel::Result<StoredFiles> {
    if !has_uploads(form) {
        return Ok(StoredFiles::default());
    }
    let mut settling = Settling {
        target,
        session: laravel::session::csrf_token().ok(),
        document: key.map(key_text),
        errors: InvalidInput::new(),
        pending: Vec::new(),
        replaced: Vec::new(),
        attached: Vec::new(),
    };
    for field in form.fields() {
        let Some(upload) = field.upload() else {
            continue;
        };
        if let Some(column) = upload.names {
            // The names come from what the record held and from the uploads, never from the input.
            let held = record.map_or(Value::Null, |record| record[column].clone());
            values.insert(column.to_owned(), held);
        }
        if values.contains_key(field.name()) {
            let base = upload.base().await?;
            let stored = record
                .map(|record| upload.paths(&record[field.name()], base.as_deref()))
                .unwrap_or_default();
            let mut kept = BTreeSet::new();
            settling
                .field(field, field.name(), field.name(), values, &stored, &mut kept)
                .await?;
            replace(&mut settling, upload, stored, &kept);
        }
    }
    let lists: Vec<&Field> = form
        .fields()
        .filter(|field| field.items().is_some() && values.contains_key(field.name()))
        .collect();
    let mut kept = BTreeMap::new();
    let held = match record.and_then(Value::as_object) {
        Some(record) => {
            keep_unwritten(lists.clone(), record, values, keys, "", &mut kept).await?;
            held_item_files(lists.iter().copied(), record).await?
        }
        None => BTreeMap::new(),
    };
    settle_items(&mut settling, lists, values, "", "", &held, &mut kept).await?;
    for (path, held) in held {
        let kept = kept.remove(&path).unwrap_or_default();
        replace(&mut settling, held.upload, held.paths, &kept);
    }
    if !settling.errors.is_empty() {
        return Err(settling.errors.into());
    }
    let mut files = StoredFiles {
        replaced: settling.replaced,
        attached: settling.attached,
        ..StoredFiles::default()
    };
    for Pending {
        storage,
        token,
        destination,
    } in settling.pending
    {
        let copied = match (disk(token.disk.as_deref()), storage.disk()) {
            (Ok(uploads), Ok(disk)) => uploads.copy_to_disk_as(&disk, &token.path, &destination).await,
            (Err(error), _) | (_, Err(error)) => Err(error),
        };
        if let Err(error) = copied {
            files.discard().await;
            return Err(error);
        }
        files.uploads.push((token.disk, token.path));
        files.stored.push((storage, destination));
    }
    Ok(files)
}

/// Adds the files of `stored` that the save doesn't keep to those it replaces.
fn replace(settling: &mut Settling<'_>, upload: &Upload, stored: BTreeSet<String>, kept: &BTreeSet<String>) {
    settling.replaced.extend(
        stored
            .into_iter()
            .filter(|path| !kept.contains(path))
            .map(|path| (upload.storage.clone(), path)),
    );
}

/// What the items of a record's lists hold for one file field of theirs: the field's upload, every
/// path the items hold, and the name of each, from the field's names column.
struct HeldFiles<'a> {
    upload: &'a Upload,
    paths: BTreeSet<String>,
    names: Map<String, Value>,
}

/// The files that the items of `lists`, as `record` holds them, hold, by the path of their field, as
/// `speakers.headshot`.
async fn held_item_files<'a>(
    lists: impl IntoIterator<Item = &'a Field>,
    record: &'a Map<String, Value>,
) -> laravel::Result<BTreeMap<String, HeldFiles<'a>>> {
    let mut held: BTreeMap<String, HeldFiles<'a>> = BTreeMap::new();
    for item in item_fields(lists, record) {
        // An item that the save rewrites in part holds only the values it keeps.
        let (Some(upload), Some(value)) = (item.field.upload(), item.values.get(item.field.name())) else {
            continue;
        };
        let base = upload.base().await?;
        let paths = upload.paths(value, base.as_deref());
        let entry = held.entry(item.path).or_insert_with(|| HeldFiles {
            upload,
            paths: BTreeSet::new(),
            names: Map::new(),
        });
        if let Some(column) = upload.names {
            let retained: Vec<String> = paths.iter().cloned().collect();
            for (path, name) in stored_names(item.values.get(column).unwrap_or(&Value::Null), &retained) {
                entry.names.insert(path, Value::String(name));
            }
        }
        entry.paths.extend(paths);
    }
    Ok(held)
}

/// Adds to `kept`, by the path of their field, the files that the related records of the has-many
/// repeaters among `lists`, as `record` holds them, keep without an item that writes them, the
/// lists inside them included. `values` is the save's validated input, whose items carried `keys`,
/// and the paths of the lists' fields start with `path`.
fn keep_unwritten<'a>(
    lists: Vec<&'a Field>,
    record: &'a Map<String, Value>,
    values: &'a Map<String, Value>,
    keys: &'a ItemKeys,
    path: &'a str,
    kept: &'a mut BTreeMap<String, BTreeSet<String>>,
) -> BoxFuture<'a, ()> {
    Box::pin(async move {
        for list in lists {
            let (Some(items), Some(Value::Array(records)), Some(Value::Array(written))) =
                (list.items(), record.get(list.name()), values.get(list.name()))
            else {
                continue;
            };
            let (Some(has_many), Some(kind)) = (items.has_many(), items.kinds().into_iter().next()) else {
                continue;
            };
            let carried = keys.list(list.name());
            for stored in records.iter().filter_map(Value::as_object) {
                let stored_key = stored.get(has_many.key()).and_then(crate::table::option_text);
                let carrier = stored_key
                    .as_deref()
                    .and_then(|stored_key| carried.iter().position(|item| item.key() == Some(stored_key)));
                let unwritten = match carrier {
                    None if has_many.is_deletable() => continue,
                    None => stored.clone(),
                    Some(index) => {
                        let item = written.get(index).and_then(Value::as_object);
                        let writes = |name: &str| item.is_some_and(|item| item.contains_key(name));
                        if let Some(item) = item {
                            let nested = kind
                                .form
                                .fields()
                                .into_iter()
                                .filter(|field| writes(field.name()))
                                .collect();
                            let nested_path = format!("{path}{}.", list.name());
                            keep_unwritten(nested, stored, item, &carried[index], &nested_path, kept).await?;
                        }
                        stored
                            .iter()
                            .filter(|(name, _)| !writes(name))
                            .map(|(name, value)| (name.clone(), value.clone()))
                            .collect()
                    }
                };
                let one = Map::from_iter([(list.name().to_owned(), Value::Array(vec![Value::Object(unwritten)]))]);
                for (field_path, held) in held_item_files([list], &one).await? {
                    kept.entry(format!("{path}{field_path}"))
                        .or_default()
                        .extend(held.paths);
                }
            }
        }
        Ok(())
    })
}

/// Settles the values of the file fields of the items of `lists` that `values` holds, whose paths
/// in the form start with `path` and whose errors' keys start with `key`, and of the lists within
/// those items. `held` holds what the record's items held, and `kept` gathers what the save keeps,
/// both by the path of their field.
fn settle_items<'a>(
    settling: &'a mut Settling<'_>,
    lists: Vec<&'a Field>,
    values: &'a mut Map<String, Value>,
    path: &'a str,
    key: &'a str,
    held: &'a BTreeMap<String, HeldFiles<'_>>,
    kept: &'a mut BTreeMap<String, BTreeSet<String>>,
) -> BoxFuture<'a, ()> {
    Box::pin(async move {
        for list in lists {
            let (Some(items), Some(Value::Array(entries))) = (list.items(), values.get_mut(list.name())) else {
                continue;
            };
            for (index, entry) in entries.iter_mut().enumerate() {
                let item_key = items.item_path(&format!("{key}{}", list.name()), index);
                let Some((kind, item)) = items.kind_of_mut(entry) else {
                    continue;
                };
                let kind_path = match kind.block {
                    Some(block) => format!("{path}{}.{block}.", list.name()),
                    None => format!("{path}{}.", list.name()),
                };
                for field in kind.form.fields() {
                    let Some(upload) = field.upload() else {
                        continue;
                    };
                    let field_path = format!("{kind_path}{}", field.name());
                    let held = held.get(&field_path);
                    if let Some(column) = upload.names {
                        // The names come from what the record's items held and from the uploads.
                        let names = held.map_or_else(Map::new, |held| held.names.clone());
                        item.insert(column.to_owned(), Value::Object(names));
                    }
                    let stored = held.map(|held| held.paths.clone()).unwrap_or_default();
                    let error_key = format!("{item_key}.{}", field.name());
                    let kept = kept.entry(field_path.clone()).or_default();
                    settling
                        .field(field, &field_path, &error_key, item, &stored, kept)
                        .await?;
                }
                let nested = kind
                    .form
                    .fields()
                    .into_iter()
                    .filter(|field| field.items().is_some())
                    .collect();
                settle_items(settling, nested, item, &kind_path, &format!("{item_key}."), held, kept).await?;
            }
        }
        Ok(())
    })
}

/// Whether a field of `form`, or of its lists' items, uploads files.
pub(crate) fn has_uploads<M: 'static>(form: &Form<M>) -> bool {
    form.fields().any(uploads)
}

/// Whether `field`, or a field of its items, uploads files.
pub(super) fn uploads(field: &Field) -> bool {
    field.upload().is_some()
        || field.items().is_some_and(|items| {
            items
                .kinds()
                .iter()
                .any(|kind| kind.form.fields().into_iter().any(uploads))
        })
}

/// The rules of the file field at `path` among `fields`, such as `cover`, a repeater item's
/// `speakers.headshot` or a builder block's `sections.sponsor.logo`, for an upload on `operation` by
/// a user with `access`: a `404` for a path that names no file field, and a `403` for a field that
/// the user may not change.
pub(crate) fn upload_rules(
    fields: &[&Field],
    access: &FieldAccess,
    path: &str,
    operation: Operation,
) -> laravel::Result<FileRules> {
    let (field, locked) = located(fields.iter().copied(), access, path)
        .filter(|(field, _)| field.upload().is_some())
        .ok_or_else(|| laravel::abort(404))?;
    let name = path.split('.').next().unwrap_or(path);
    let owner = fields.iter().copied().find(|field| field.name() == name);
    let writable = |field: &Field| field.is_writable_on(operation);
    if locked || !owner.is_some_and(writable) || !writable(field) {
        return Err(laravel::abort(403));
    }
    let mut rules = field.upload().map(Upload::rules).cloned().unwrap_or_default();
    rules.label = Some(field.field_rules().attribute(&field.label()));
    Ok(rules)
}

/// The paths a file column's JSON `value` holds.
fn paths(value: &Value) -> BTreeSet<&str> {
    match value {
        Value::String(path) => BTreeSet::from([path.as_str()]),
        Value::Array(items) => items.iter().filter_map(Value::as_str).collect(),
        _ => BTreeSet::new(),
    }
}

/// The URLs of the files that `record` holds in the columns of its file `fields`, and in those of its
/// lists' items, by field path, such as `cover`, `speakers.headshot` or `sections.sponsor.logo`, and
/// then by path, which the edit and View pages preview them with. A private file has a URL only when
/// the user may `view` the record, as `can_view` says: the edit page requires only `update`.
pub(crate) async fn file_urls<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    record: &Value,
    can_view: bool,
) -> laravel::Result<Map<String, Value>> {
    let fields: Vec<&Field> = fields.into_iter().collect();
    let mut found: Vec<(String, &Upload, BTreeSet<String>)> = Vec::new();
    for field in &fields {
        if let Some(upload) = field.upload() {
            let base = upload.base().await?;
            found.push((
                field.name().to_owned(),
                upload,
                upload.paths(&record[field.name()], base.as_deref()),
            ));
        }
    }
    if let Some(record) = record.as_object() {
        let held = held_item_files(fields.iter().copied(), record).await?;
        found.extend(held.into_iter().map(|(path, held)| (path, held.upload, held.paths)));
    }
    let mut urls = Map::new();
    for (path, upload, paths) in found {
        if !(can_view || upload.storage.is_public()) {
            continue;
        }
        let mut by_path = Map::new();
        for stored in paths {
            let url = upload.storage.url(&stored).await?;
            by_path.insert(stored, Value::String(url));
        }
        if !by_path.is_empty() {
            urls.insert(path, Value::Object(by_path));
        }
    }
    Ok(urls)
}

#[cfg(test)]
mod tests {
    use laravel::db::Json;
    use serde_json::json;

    use serde::{Deserialize, Serialize};

    use super::*;
    use crate::Input;
    use crate::action::InputField;
    use crate::action::input::decode_input;
    use crate::form::{Form, FormComponent, Operation, Repeater, TextInput};
    use crate::model_column::fixtures::Post;

    fn schema<V: 'static>(field: FileUpload<Post, V>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&field)).unwrap()
    }

    #[test]
    fn a_file_field_describes_its_uploads() {
        let cover = schema(
            FileUpload::new(Post::TITLE)
                .image()
                .accepted_file_types(["image/png", "image/webp"])
                .max_size_kb(2048)
                .disk("public")
                .directory("/covers/"),
        );
        assert_eq!(cover["component"], json!("FileUpload"));
        assert_eq!(cover["image"], json!(true));
        assert_eq!(cover["acceptedFileTypes"], json!(["image/png", "image/webp"]));
        assert_eq!(cover["maxSize"], json!(2048));
        assert!(cover.get("multiple").is_none());
        assert!(cover.get("disk").is_none(), "the disk stays on the server");
    }

    #[test]
    fn a_list_column_takes_many_files() {
        let field = FileUpload::new(Post::TAGS).reorderable();
        assert_eq!(field.field.default_value(), Some(&json!([])));
        let tags = schema(field);
        assert_eq!((&tags["multiple"], &tags["reorderable"]), (&json!(true), &json!(true)));
        const { assert!(<Json<Vec<String>> as FormValue>::LIST) };
    }

    #[test]
    fn an_optional_column_takes_null() {
        let field = FileUpload::new(Post::BODY);
        assert!(field.field.is_nullable());
        assert!(field.field.is_writable_on(Operation::Edit));
    }

    #[test]
    fn an_avatar_is_a_square_image_that_the_browser_crops_and_scales() {
        let avatar = schema(FileUpload::new(Post::BODY).avatar().circle_cropper());
        assert_eq!(avatar["avatar"], json!(true));
        assert_eq!(avatar["image"], json!(true));
        assert_eq!(avatar["imageAspectRatio"], json!({ "width": 1, "height": 1 }));
        assert_eq!(avatar["automaticallyCropTo"], json!({ "width": 1, "height": 1 }));
        assert_eq!(avatar["automaticallyResizeToWidth"], json!(500));
        assert_eq!(
            (&avatar["imageEditor"], &avatar["circleCropper"]),
            (&json!(true), &json!(true))
        );
    }

    #[test]
    fn a_list_shows_its_files_as_it_is_told() {
        let photos = schema(
            FileUpload::new(Post::TAGS)
                .max_files(10)
                .min_files(1)
                .panel_layout(PanelLayout::Grid)
                .append_files()
                .max_parallel_uploads(0)
                .downloadable()
                .openable()
                .without_previews()
                .without_deleting()
                .without_pasting(),
        );
        assert_eq!((&photos["minFiles"], &photos["maxFiles"]), (&json!(1), &json!(10)));
        assert_eq!(photos["panelLayout"], json!("grid"));
        assert_eq!(photos["maxParallelUploads"], json!(1), "one upload at a time at least");
        for flag in [
            "appendFiles",
            "downloadable",
            "openable",
            "withoutPreviews",
            "withoutDeleting",
            "withoutPasting",
        ] {
            assert_eq!(photos[flag], json!(true), "{flag}");
        }
        let plain = FileUpload::new(Post::TAGS).field.field_rules().rules(false).len();
        let limited = FileUpload::new(Post::TAGS).min_files(1).max_files(10).field;
        assert_eq!(limited.field_rules().rules(false).len(), plain + 2);
    }

    #[test]
    fn each_save_stores_an_upload_in_the_directory_under_a_name_of_its_own() {
        let mut upload = Upload::default();
        let stored = upload.destination("Cover.png", "halogen-tmp/abc.png");
        assert!(stored.ends_with(".png") && !stored.contains('/'), "{stored}");
        upload.directory = "covers/2026".into();
        let [first, second] = [(); 2].map(|()| upload.destination("Cover.png", "halogen-tmp/abc.png"));
        assert!(first.starts_with("covers/2026/") && first.ends_with(".png"), "{first}");
        assert_ne!(first, second, "two saves of one upload store two files");
        assert!(!upload.destination("Cover", "halogen-tmp/abc").contains('.'));
    }

    #[test]
    fn a_name_that_the_host_gives_keeps_to_a_directory_of_its_own() {
        let mut upload = Upload {
            directory: "slides".into(),
            ..Upload::default()
        };
        upload.file_name = Some(FileNameFn(Arc::new(|name: &str| format!("deck-{name}"))));
        let stored = upload.destination("../../etc/Talk.pdf", "halogen-tmp/abc.pdf");
        let segments: Vec<&str> = stored.split('/').collect();
        assert_eq!(segments.len(), 3, "{stored}");
        assert_eq!((segments[0], segments[2]), ("slides", "deck-Talk.pdf"));
        upload.file_name = Some(FileNameFn(Arc::new(|_: &str| "..".into())));
        assert!(!upload.destination("x", "halogen-tmp/abc").ends_with(".."));
    }

    #[test]
    fn only_the_public_disk_is_public_by_default() {
        let mut storage = FileStorage::default();
        assert!(!storage.is_public());
        storage.set_disk("public".into());
        assert!(storage.is_public());
        storage.set_visibility(FileVisibility::Private);
        assert!(!storage.is_public());
        let mut storage = FileStorage::default();
        storage.set_disk("s3".into());
        storage.set_visibility(FileVisibility::Public);
        assert!(storage.is_public());
    }

    #[test]
    fn the_rules_check_each_upload() {
        assert!(FileRules::default().rules().is_empty());
        let rules = FileRules {
            image: true,
            accepted_file_types: vec!["image/png".into()],
            min_size: Some(1),
            max_size: Some(512),
            dimensions: Some(ImageDimensions::new().min_width(1200)),
            aspect_ratio: None,
            label: None,
        };
        assert_eq!(rules.rules().len(), 5);
    }

    /// The header of a PNG of `width` by `height` pixels, which is all that its shape reads.
    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend(width.to_be_bytes());
        bytes.extend(height.to_be_bytes());
        bytes.extend([8, 6, 0, 0, 0]);
        bytes
    }

    #[test]
    fn an_images_shape_is_checked_on_its_header() {
        let cover = ImageShape {
            dimensions: ImageDimensions::new().min_width(1200),
            aspect_ratio: Some(AspectRatio::new(16, 9)),
        };
        assert!(cover.problem(&png(1600, 900)).is_none());
        assert!(cover.problem(&png(1366, 768)).is_none(), "a pixel of rounding");
        assert_eq!(cover.problem(&png(800, 450)), Some(Problem::MinWidth(1200)));
        let square = cover.problem(&png(1600, 1600)).expect("not 16:9");
        let mut errors = InvalidInput::new();
        square.add(&mut errors, "cover", "cover");
        assert_eq!(
            errors,
            InvalidInput::new().with("cover", "The cover field must have an aspect ratio of 16:9.")
        );
        assert_eq!(cover.problem(b"not an image"), Some(Problem::NotImage));
        let tall = ImageShape {
            dimensions: ImageDimensions::new().max_height(100).min_height(10),
            aspect_ratio: None,
        };
        assert!(tall.problem(&png(10, 200)).is_some());
        assert!(tall.problem(&png(10, 5)).is_some());
    }

    #[test]
    fn a_token_binds_to_its_target_and_its_fields_path() {
        let bindings = [
            UploadTarget::Resource("meetups".into()).binding("slides"),
            UploadTarget::ResourceAction("meetups".into(), "upload-slides".into()).binding("slides"),
            UploadTarget::Page("profile".into()).binding("slides"),
            UploadTarget::PageAction("profile".into(), "upload-slides".into()).binding("slides"),
            UploadTarget::RecordPage("meetups/12/slides".into()).binding("slides"),
            UploadTarget::RecordPage("meetups/13/slides".into()).binding("slides"),
            UploadTarget::Resource("meetups".into()).binding("speakers.slides"),
        ];
        let distinct: BTreeSet<&String> = bindings.iter().collect();
        assert_eq!(distinct.len(), bindings.len(), "{bindings:?}");
    }

    #[test]
    fn the_names_column_follows_the_paths_that_a_save_keeps() {
        let uploaded = BTreeMap::from([("slides/b.pdf".to_owned(), "Rust.pdf".to_owned())]);
        let previous = BTreeMap::from([
            ("slides/a.pdf".to_owned(), "Intro.pdf".to_owned()),
            ("slides/gone.pdf".to_owned(), "Gone.pdf".to_owned()),
        ]);
        assert_eq!(
            file_names(&json!(["slides/a.pdf", "slides/b.pdf"]), &uploaded, previous),
            json!({ "slides/a.pdf": "Intro.pdf", "slides/b.pdf": "Rust.pdf" })
        );
        assert_eq!(
            file_names(&json!("slides/b.pdf"), &uploaded, BTreeMap::new()),
            json!("Rust.pdf")
        );
        assert_eq!(file_names(&Value::Null, &uploaded, BTreeMap::new()), Value::Null);
        assert_eq!(stored_names(&json!("Rust.pdf"), &[]), BTreeMap::new());
        let kept = ["slides/a.pdf".to_owned()];
        assert_eq!(
            file_names(
                &json!("slides/a.pdf"),
                &BTreeMap::new(),
                stored_names(&json!("Intro.pdf"), &kept)
            ),
            json!("Intro.pdf")
        );
    }

    /// A photo of a gallery, as `#[derive(halogen::Input)]` would make it an item.
    #[derive(Serialize, Deserialize)]
    struct Photo {
        caption: String,
        image: Option<String>,
    }

    impl Photo {
        const CAPTION: InputField<Self, String> = InputField::new("caption");
        const IMAGE: InputField<Self, Option<String>> = InputField::new("image");
    }

    impl Input for Photo {
        fn decode(values: Map<String, Value>) -> laravel::Result<Self> {
            decode_input(values, &[])
        }
    }

    impl FormValue for Photo {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    /// `Post::gallery`, a JSON list of photos.
    struct Gallery;

    impl ModelColumn<Post> for Gallery {
        type Value = Json<Vec<Photo>>;

        fn name(&self) -> &'static str {
            "gallery"
        }
    }

    #[test]
    fn a_repeater_items_file_field_uploads_by_its_path() {
        let form = Form::<Post>::new().components((
            FileUpload::new(Post::BODY),
            Repeater::new(Gallery).schema(|photo| {
                photo.components((TextInput::new(Photo::CAPTION), FileUpload::new(Photo::IMAGE).image()))
            }),
        ));
        assert!(has_uploads(&form));
        let fields: Vec<&Field> = form.fields().collect();
        let rules = |access: &FieldAccess, path: &str| upload_rules(&fields, access, path, Operation::Create);
        let anyone = FieldAccess::default();
        let image = rules(&anyone, "gallery.image").expect("the item's file field");
        assert!(image.image);
        assert_eq!(image.label(), Some("image"));
        assert!(rules(&anyone, "body").is_ok());
        for path in [
            "gallery",
            "gallery.caption",
            "gallery.missing",
            "gallery.image.more",
            "title",
        ] {
            assert_eq!(rules(&anyone, path).unwrap_err().status(), 404, "{path}");
        }
        let read_only = FieldAccess {
            read_only: vec!["gallery"],
            ..FieldAccess::default()
        };
        assert_eq!(rules(&read_only, "gallery.image").unwrap_err().status(), 403);
        assert!(rules(&read_only, "body").is_ok());
    }

    #[test]
    fn a_file_column_holds_one_path_or_a_list() {
        assert_eq!(paths(&json!("a.png")), BTreeSet::from(["a.png"]));
        assert_eq!(paths(&json!(["a.png", "b.png"])), BTreeSet::from(["a.png", "b.png"]));
        assert!(paths(&Value::Null).is_empty());
    }

    /// Runs a future that never waits, as settling files without storage doesn't.
    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = std::pin::pin!(future);
        let waker = std::task::Waker::noop();
        match future.as_mut().poll(&mut std::task::Context::from_waker(waker)) {
            std::task::Poll::Ready(output) => output,
            std::task::Poll::Pending => panic!("the future waited"),
        }
    }

    #[test]
    fn a_has_many_repeater_keeps_the_files_of_the_records_that_no_item_writes() {
        use crate::model_column::fixtures::Comment;

        let comments = || {
            Repeater::has_many(Post::comments)
                .schema(|item| item.components((TextInput::new(Comment::VOTES), FileUpload::new(Comment::PIN))))
        };
        let record = json!({ "comments": [
            { "id": 1, "votes": 1, "pin": "decks/a.pdf" },
            { "id": 2, "votes": 2, "pin": "decks/b.pdf" },
            { "id": 3, "votes": 3, "pin": "decks/c.pdf" },
        ] });
        let input = json!({ "comments": [{ "id": 1, "votes": 4 }, { "id": 2, "votes": 2, "pin": "decks/d.pdf" }] });
        let validated = json!({ "comments": [{ "votes": 4 }, { "votes": 2, "pin": "decks/d.pdf" }] });
        let kept = |form: Form<Post>| {
            let keys = ItemKeys::of(&form, input.as_object().unwrap());
            let mut kept = BTreeMap::new();
            let lists = form.fields().collect();
            let (record, values) = (record.as_object().unwrap(), validated.as_object().unwrap());
            ready(keep_unwritten(lists, record, values, &keys, "", &mut kept)).unwrap();
            kept.remove("comments.pin")
                .unwrap_or_default()
                .into_iter()
                .collect::<Vec<_>>()
        };
        assert_eq!(
            kept(Form::new().components((comments(),))),
            ["decks/a.pdf"],
            "the first item leaves its record's file as it is, the second replaces it, and the third record goes"
        );
        assert_eq!(
            kept(Form::new().components((comments().without_deleting(),))),
            ["decks/a.pdf", "decks/c.pdf"],
            "a record that no item carries stays, with its file"
        );
    }
}
