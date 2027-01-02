// One file, since each part follows the same upload.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::marker::PhantomData;
use std::pin::Pin;
use std::sync::Arc;

use laravel::context;
use laravel::db::{self, AfterCommitError, TransactionObserver, TransactionOutcome};
use laravel::http::UploadedFile;
use laravel::storage::{self, DeleteFailed, Disk};
use laravel::stream::TryStreamExt;
use laravel::validation::{self, InputValue, InvalidInput, Message, Rule, RuleError, ValidationRule};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::repeater::{RelatedKey, item_fields, item_form_fields, located};
use super::repeater_relationship::ItemKeys;
use super::rich_editor::Content;
use crate::broadcast::key_text;
use crate::collaboration::sync::Attachment;
use crate::file_details::{all_file_details, link_end};
use crate::form::with_attribute;
use crate::form::{Field, FieldAccess, FormSpec, FormValue, List, Operation, RuleKind, Wording, field, fields_of_page};
use crate::model_column::{FileNames, FilePath, ModelColumn};
use crate::resource::BoxFuture;
use crate::resource::engine::record_files::FileHolders;
use crate::schema::props::{FileDetailsByPath, FileUrls};
use crate::schema::{self, AspectRatio, ImageDimensions, PanelLayout};

pub(crate) const TEMPORARY_DIRECTORY: &str = "halogen-tmp";

pub(crate) const UPLOAD_LIFETIME_HOURS: i64 = 24;

const AVATAR_SIZE: u32 = 500;

const STORED_NAME_LENGTH: usize = 40;

/// Who may download a stored file: anyone with its URL, or only the holders of a signed URL that
/// expires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileVisibility {
    /// On the public disk, at a URL that anyone may open.
    Public,
    /// On a private disk, at a signed URL that expires.
    Private,
}

#[derive(Debug, Clone, Default)]
pub struct FileStorage {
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

    pub(crate) fn is_public(&self) -> bool {
        match self.visibility {
            Some(visibility) => visibility == FileVisibility::Public,
            None => self.disk.as_deref() == Some("public"),
        }
    }

    /// The name of the disk, or none for the application's default.
    pub(crate) fn named(&self) -> Option<&str> {
        self.disk.as_deref()
    }

    pub(crate) fn disk(&self) -> laravel::Result<Disk> {
        disk(self.disk.as_deref())
    }

    pub(crate) fn disk_name(&self) -> String {
        match &self.disk {
            Some(name) => name.clone(),
            None => laravel::config().filesystems.default.clone(),
        }
    }

    pub(crate) async fn exists(&self, path: &str) -> laravel::Result<bool> {
        self.disk()?.exists(path).await
    }

    pub(crate) async fn url(&self, path: &str) -> laravel::Result<String> {
        let disk = self.disk()?;
        if self.is_public() {
            disk.url(path).await
        } else {
            disk.temporary_url(path, link_end()?).await
        }
    }

    async fn download_url(&self, path: &str, name: Option<&str>) -> laravel::Result<String> {
        let mut download = self.disk()?.download(path)?;
        if let Some(name) = name {
            download = download.name(name);
        }
        download.temporary_url(link_end()?).await
    }
}

// A token binds to its target and its field's path, so that one uploaded for a lenient field, or for an action's modal,
// never fills another field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum UploadTarget {
    Resource(String),
    ResourceAction(String, String),
    Page(String),
    RecordPage(String),
    PageAction(String, String),
}

impl UploadTarget {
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

#[derive(Clone)]
pub(super) struct FileNameFn(Arc<dyn Fn(&str) -> String + Send + Sync>);

impl fmt::Debug for FileNameFn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileNameFn")
    }
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Upload {
    pub(super) storage: FileStorage,
    pub(super) directory: String,
    pub(super) rules: FileRules,
    pub(super) content: Option<Content>,
    pub(super) names: Option<&'static str>,
    pub(super) downloadable: bool,
    pub(super) openable: bool,
    pub(super) file_name: Option<FileNameFn>,
    // Whether the column holds a JSON list of paths.
    pub(super) list: bool,
    pub(super) without_deleting_with_record: bool,
}

impl Upload {
    pub(crate) fn rules(&self) -> &FileRules {
        &self.rules
    }

    pub(crate) fn names_field(&self) -> Option<&'static str> {
        self.names
    }

    pub(crate) fn content(&self) -> Option<&Content> {
        self.content.as_ref()
    }

    pub(crate) fn storage(&self) -> &FileStorage {
        &self.storage
    }

    pub(crate) fn directory(&self) -> &str {
        &self.directory
    }

    pub(crate) fn is_list(&self) -> bool {
        self.list
    }

    async fn base(&self) -> laravel::Result<Option<String>> {
        match &self.content {
            Some(content) if content.is_markdown() => {
                let url = self.storage.url("_").await?;
                Ok(Some(url.strip_suffix('_').unwrap_or(&url).to_owned()))
            }
            _ => Ok(None),
        }
    }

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

    fn paths(&self, value: &Value, base: Option<&str>) -> BTreeSet<String> {
        match &self.content {
            Some(content) => content.attachment_ids(value, base).into_iter().collect(),
            None => paths(value).into_iter().map(str::to_owned).collect(),
        }
    }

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

    // Each save stores its own copy, so that two saves that take one token never share a file, which replacing one
    // record's file or rolling back the other save would delete.
    fn destination(&self, name: &str, temporary: &str) -> String {
        let file = match &self.file_name {
            Some(FileNameFn(file_name)) => format!(
                "{}/{}",
                laravel::str::random(STORED_NAME_LENGTH),
                safe_name(&file_name(&safe_name(name)))
            ),
            None => {
                let stored = temporary.rsplit('/').next().unwrap_or(temporary);
                match stored.rsplit_once('.') {
                    Some((_, extension)) if !extension.is_empty() => {
                        format!("{}.{extension}", laravel::str::random(STORED_NAME_LENGTH))
                    }
                    _ => laravel::str::random(STORED_NAME_LENGTH),
                }
            }
        };
        match self.directory.as_str() {
            "" => file,
            directory => format!("{directory}/{file}"),
        }
    }

    // The random part of `path`, when `destination` gave it. Any other path, such as a default image's that the host
    // put there, or one that reached the column past the field, names a file that isn't the field's.
    pub(crate) fn stored_name<'p>(&self, path: &'p str) -> Option<&'p str> {
        let file = match self.directory.as_str() {
            "" => path,
            directory => path.strip_prefix(directory)?.strip_prefix('/')?,
        };
        let (name, rest) = file.split_at(file.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(file.len()));
        let is_file = match rest.split_at_checked(1) {
            None => true,
            Some((".", extension)) => !extension.contains(['/', '\\']),
            Some(("/", given)) => !given.is_empty() && safe_name(given) == given,
            Some(_) => false,
        };
        (name.len() == STORED_NAME_LENGTH && is_file).then_some(name)
    }
}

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
    #[serde(default)]
    pub(super) label: Option<String>,
}

impl FileRules {
    /// Rules that take any file, which the setters narrow, for a field whose value keeps its files elsewhere, as
    /// [`HostField::uploads`](crate::custom::HostField::uploads) takes them.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes images alone, as [`FileUpload::image`] does.
    #[must_use]
    pub fn image(mut self) -> Self {
        self.image = true;
        self
    }

    /// Takes the MIME types or extensions of `types` alone, as [`FileUpload::accepted_file_types`] does.
    #[must_use]
    pub fn accepted_file_types<S: Into<String>>(mut self, types: impl IntoIterator<Item = S>) -> Self {
        self.accepted_file_types = types.into_iter().map(Into::into).collect();
        self
    }

    /// Takes files of at least `kilobytes`.
    #[must_use]
    pub fn min_size(mut self, kilobytes: u32) -> Self {
        self.min_size = Some(kilobytes);
        self
    }

    /// Takes files of at most `kilobytes`.
    #[must_use]
    pub fn max_size(mut self, kilobytes: u32) -> Self {
        self.max_size = Some(kilobytes);
        self
    }

    pub(crate) fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    pub(crate) fn to_schema(&self) -> schema::CustomFieldUpload {
        schema::CustomFieldUpload {
            accepted_file_types: self.accepted_file_types.clone(),
            image: self.image,
            max_size: self.max_size,
            min_size: self.min_size,
        }
    }

    pub(crate) fn rules(&self, wording: &Wording) -> Vec<Rule> {
        let mut rules = Vec::new();
        if self.image {
            rules.push(wording.rule("validation.image", Rule::image()));
        }
        if !self.accepted_file_types.is_empty() {
            rules.push(wording.rule(
                "validation.mimes",
                Rule::mimes(self.accepted_file_types.iter().cloned()),
            ));
        }
        if let Some(min) = self.min_size {
            rules.push(wording.rule("validation.min.file", Rule::min_kilobytes(min as usize)));
        }
        if let Some(max) = self.max_size {
            rules.push(wording.rule("validation.max.file", Rule::max_kilobytes(max as usize)));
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

    // Checked again at the save, in case the rules changed since the upload.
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Problem {
    MinSize(u32),
    MaxSize(u32),
    NotImage,
    MinWidth(u32),
    MaxWidth(u32),
    MinHeight(u32),
    MaxHeight(u32),
    AspectRatio(u32, u32),
}

impl Problem {
    // The key of core's catalog that words the problem, with the values of its places.
    fn wording(self) -> (&'static str, Option<(&'static str, String)>) {
        match self {
            Self::MinSize(min) => ("validation.min.file", Some(("min", min.to_string()))),
            Self::MaxSize(max) => ("validation.max.file", Some(("max", max.to_string()))),
            Self::NotImage => ("validation.image", None),
            Self::MinWidth(pixels) => ("validation.dimensions.min_width", Some(("pixels", pixels.to_string()))),
            Self::MaxWidth(pixels) => ("validation.dimensions.max_width", Some(("pixels", pixels.to_string()))),
            Self::MinHeight(pixels) => ("validation.dimensions.min_height", Some(("pixels", pixels.to_string()))),
            Self::MaxHeight(pixels) => ("validation.dimensions.max_height", Some(("pixels", pixels.to_string()))),
            Self::AspectRatio(w, h) => ("validation.dimensions.ratio", Some(("ratio", format!("{w}:{h}")))),
        }
    }

    fn message(self, wording: &Wording) -> Message {
        let (key, place) = self.wording();
        let message = Message::new(wording.message(key));
        match place {
            Some((name, value)) => message.with(name, value),
            None => message,
        }
    }

    fn add(self, errors: &mut InvalidInput, key: &str, name: &str, wording: &Wording) {
        let (template, place) = self.wording();
        let mut message = with_attribute(&wording.message(template), name);
        if let Some((place, value)) = place {
            message = message.replace(&format!(":{place}"), &value);
        }
        errors.add(key, message);
    }
}

#[derive(Debug, Clone, Copy)]
struct ImageShape {
    dimensions: ImageDimensions,
    aspect_ratio: Option<AspectRatio>,
}

impl ImageShape {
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
            Some(problem) => Err(field.reject(problem.message(&Wording::current().await))),
            None => Ok(()),
        }
    }
}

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
/// FileUpload::new(Post::cover).image().disk("public").directory("covers").max_size(2048)
/// FileUpload::new(Post::attachments).accepted_file_types(["application/pdf"]).reorderable()
/// ```
pub struct FileUpload<M, V> {
    spec: FileUploadSpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct FileUploadSpec {
    field: Field,
    multiple: bool,
    reorderable: bool,
    without_reordering_buttons: bool,
    display: Display,
}

impl<M, V> std::fmt::Debug for FileUpload<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FileUpload")
            .field("multiple", &self.spec.multiple)
            .field("reorderable", &self.spec.reorderable)
            .field("without_reordering_buttons", &self.spec.without_reordering_buttons)
            .finish_non_exhaustive()
    }
}

impl<M, V> FileUpload<M, V> {
    /// A field for one file, or for a list column, as many files as the user picks. It stores them
    /// on the default disk, which is private, at its root.
    #[track_caller]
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
        field.set_upload(Upload {
            list: V::LIST,
            ..Upload::default()
        });
        Self {
            spec: FileUploadSpec {
                field,
                multiple: V::LIST,
                reorderable: false,
                without_reordering_buttons: false,
                display: Display::default(),
            },
            model: PhantomData,
        }
    }

    /// Stores the files on the disk named `disk`, as `config/filesystems` configures it. The files
    /// of the disk named `public` have public URLs, and any other disk's previews use signed URLs
    /// that expire, unless [`visibility`](Self::visibility) says otherwise.
    pub fn disk(mut self, disk: impl Into<String>) -> Self {
        self.spec.upload_mut().storage.set_disk(disk.into());
        self
    }

    /// Stores the files in `directory` of the disk, such as `"covers"`.
    pub fn directory(mut self, directory: &str) -> Self {
        self.spec.upload_mut().directory = directory.trim_matches('/').to_owned();
        self
    }

    /// Whether the previews use the files' public URLs, or signed URLs that last 30 minutes.
    pub fn visibility(mut self, visibility: FileVisibility) -> Self {
        self.spec.upload_mut().storage.set_visibility(visibility);
        self
    }

    /// Takes only images, as the `image` rule checks them by their content, and previews them.
    pub fn image(mut self) -> Self {
        self.spec.upload_mut().rules.image = true;
        self
    }

    /// A round portrait, such as a person's photo: one square image, which the browser crops about
    /// its middle and scales to 500 pixels before it uploads, shown in a circle.
    pub fn avatar(mut self) -> Self {
        self.spec.display.avatar = true;
        self.image()
            .image_aspect_ratio(AspectRatio::SQUARE)
            .automatically_crop_to(AspectRatio::SQUARE)
            .automatically_resize_to_width(AVATAR_SIZE)
    }

    /// Opens each image the user picks in an editor first, where they crop, turn and flip it before
    /// it uploads. The crop keeps the field's [`image_aspect_ratio`](Self::image_aspect_ratio), or
    /// else is free.
    pub fn image_editor(mut self) -> Self {
        self.spec.display.image_editor = true;
        self.image()
    }

    /// Offers these shapes in the image editor, which opens with the first, as in
    /// `image_editor_aspect_ratios([AspectRatio::new(16, 9), AspectRatio::SQUARE])`.
    pub fn image_editor_aspect_ratios(mut self, ratios: impl IntoIterator<Item = AspectRatio>) -> Self {
        self.spec.display.image_editor_aspect_ratios = ratios.into_iter().collect();
        self.image_editor()
    }

    /// Crops a circle in the image editor, square, which leaves the image's corners transparent.
    pub fn circle_cropper(mut self) -> Self {
        self.spec.display.circle_cropper = true;
        self.image_editor()
    }

    /// Crops each image to `ratio` about its middle, in the browser, before it uploads.
    pub fn automatically_crop_to(mut self, ratio: AspectRatio) -> Self {
        self.spec.display.automatically_crop_to = Some(ratio);
        self.image()
    }

    /// Scales each image wider than `pixels` down to that width, in the browser, before it uploads.
    pub fn automatically_resize_to_width(mut self, pixels: u32) -> Self {
        self.spec.display.automatically_resize_to_width = Some(pixels);
        self.image()
    }

    /// Takes only files of these types: MIME types such as `application/pdf` or `image/*`, or
    /// extensions such as `pdf`, which the `mimes` rule checks by the file's content.
    pub fn accepted_file_types<S: Into<String>>(mut self, types: impl IntoIterator<Item = S>) -> Self {
        self.spec.upload_mut().rules.accepted_file_types = types.into_iter().map(Into::into).collect();
        self
    }

    /// Takes files of at least `kilobytes` kilobytes of 1,024 bytes.
    pub fn min_size(mut self, kilobytes: u32) -> Self {
        self.spec.upload_mut().rules.min_size = Some(kilobytes);
        self
    }

    /// Takes files of at most `kilobytes` kilobytes of 1,024 bytes. More than Laravel's
    /// upload limit of 16 MB raises that limit for the panel's uploads.
    pub fn max_size(mut self, kilobytes: u32) -> Self {
        self.spec.upload_mut().rules.max_size = Some(kilobytes);
        self
    }

    /// Takes only images within `dimensions`, in pixels, as in
    /// `image_dimensions(ImageDimensions::new().min_width(1200))`.
    pub fn image_dimensions(mut self, dimensions: ImageDimensions) -> Self {
        self.spec.upload_mut().rules.dimensions = Some(dimensions);
        self.image()
    }

    /// Takes only images of the shape `ratio`, within a pixel of rounding, as in
    /// `image_aspect_ratio(AspectRatio::new(16, 9))`. The image editor keeps it.
    pub fn image_aspect_ratio(mut self, ratio: AspectRatio) -> Self {
        self.spec.upload_mut().rules.aspect_ratio = Some(ratio);
        self.image()
    }

    /// Requires at least `count` files in the list.
    pub fn min_files(mut self, count: u32) -> Self
    where
        V: List,
    {
        self.spec.display.min_files = Some(count);
        self.spec.field.rules_mut().add_with_keyword(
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
        self.spec.display.max_files = Some(count);
        self.spec.field.rules_mut().add_with_keyword(
            RuleKind::MaxItems,
            Rule::max_items(count as usize),
            "maxItems",
            count.into(),
        );
        self
    }

    /// Lets the user reorder the files of a list, which the column then holds in their order: by
    /// dragging a file's handle, from the keyboard, with Space on the handle, the arrow keys and
    /// Space again, or with the buttons that move it up and down.
    pub fn reorderable(mut self) -> Self
    where
        V: List,
    {
        self.spec.reorderable = true;
        self
    }

    /// Leaves out the buttons that move each file of a [`reorderable`](Self::reorderable) list up and
    /// down, so that its handle alone moves it.
    pub fn without_reordering_buttons(mut self) -> Self
    where
        V: List,
    {
        self.spec.without_reordering_buttons = true;
        self
    }

    /// Adds new files to the end of a list rather than its start.
    pub fn append_files(mut self) -> Self
    where
        V: List,
    {
        self.spec.display.append_files = true;
        self
    }

    /// Uploads at most `count` of the files that the user picks at once, and the others as those
    /// end. Any upload still waits for a save in flight to end first.
    pub fn max_parallel_uploads(mut self, count: u32) -> Self {
        self.spec.display.max_parallel_uploads = Some(count.max(1));
        self
    }

    /// Offers a link that downloads each stored file, under the name it had on the user's computer
    /// with [`store_file_names_in`](Self::store_file_names_in). The link is signed, and a private
    /// file's shows only to a user that the policy lets `view` the record.
    pub fn downloadable(mut self) -> Self {
        self.spec.upload_mut().downloadable = true;
        self
    }

    /// Offers a button that opens each stored file over the page: an image, a PDF, audio or video, which
    /// the server tells by the file's first bytes. Any other file downloads. The buttons show for the
    /// files that a [`downloadable`](Self::downloadable) field's links do, and each shown file costs a
    /// read of its disk.
    pub fn openable(mut self) -> Self {
        self.spec.upload_mut().openable = true;
        self
    }

    /// Shows the files by name alone, without an image's preview.
    pub fn without_previews(mut self) -> Self {
        self.spec.display.without_previews = true;
        self
    }

    /// Keeps the user from removing a file once it is chosen: they replace one, or add others.
    pub fn without_deleting(mut self) -> Self {
        self.spec.display.without_deleting = true;
        self
    }

    /// Keeps the files on their disk when their record is deleted for good, such as files that another
    /// panel, a custom page or a table of the application's own names. Without it they go with the
    /// record, once its delete commits, unless a file field of the panel's resources still holds them.
    pub fn without_deleting_files_with_record(mut self) -> Self {
        self.spec.upload_mut().without_deleting_with_record = true;
        self
    }

    /// Leaves a file pasted into the drop zone alone, rather than uploading it.
    pub fn without_pasting(mut self) -> Self {
        self.spec.display.without_pasting = true;
        self
    }

    /// Lays out the files as `layout` says, such as `PanelLayout::Grid` for photos side by side.
    pub fn panel_layout(mut self, layout: PanelLayout) -> Self {
        self.spec.display.panel_layout = Some(layout);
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
            self.spec.field.name(),
            if V::LIST { "a list of files" } else { "one file" },
            column.name(),
            if N::LIST { "the names of a list" } else { "one name" },
        );
        self.spec.upload_mut().names = Some(column.name());
        self
    }

    /// Stores each file under the name that `name` gives it from the name it had on the user's
    /// computer, rather than a random name, in a random directory of its own within
    /// [`directory`](Self::directory), so that two files of one name never meet. `name` receives the last segment of
    /// the file's name, without any directory, and only the last segment of what it gives counts.
    pub fn file_name_with(mut self, name: impl Fn(&str) -> String + Send + Sync + 'static) -> Self {
        self.spec.upload_mut().file_name = Some(FileNameFn(Arc::new(name)));
        self
    }
}

impl FileUploadSpec {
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
            without_reordering_buttons: self.without_reordering_buttons,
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
            downloadable: upload.is_some_and(|upload| upload.downloadable),
            openable: upload.is_some_and(|upload| upload.openable),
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

field!(FileUpload<V>, FileUploadSpec);

#[derive(Debug, Serialize, Deserialize)]
struct Token {
    disk: Option<String>,
    path: String,
    binding: String,
    name: String,
    holder: Holder,
    expires: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Holder {
    Session(String),
    Document(String),
}

impl Token {
    fn is_of_document(&self) -> bool {
        matches!(self.holder, Holder::Document(_))
    }
}

pub(crate) fn disk(name: Option<&str>) -> laravel::Result<Disk> {
    match name {
        Some(name) => storage::disk(name),
        None => storage::default_disk(),
    }
}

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

/// A file that the upload route kept for a field, which a related value's save takes.
#[derive(Debug, Clone)]
pub(crate) struct KeptUpload {
    pub(crate) disk: Option<String>,
    pub(crate) path: String,
    pub(crate) name: String,
}

/// The upload that `token` names, when the upload route kept it for the field `field` of `target`'s form, in this
/// session, and it waits still, within `rules`.
pub(crate) async fn kept_upload(
    target: &UploadTarget,
    field: &str,
    token: &str,
    rules: Option<&FileRules>,
) -> laravel::Result<Option<KeptUpload>> {
    let session = laravel::session::csrf_token().ok();
    let binding = target.binding(field);
    let token = laravel::crypt::decrypt::<Token>(token).ok().filter(|token| {
        token.binding == binding
            && matches!(&token.holder, Holder::Session(holder) if session.as_ref() == Some(holder))
            && token.expires >= now()
    });
    let Some(token) = token else {
        return Ok(None);
    };
    let waiting = disk(token.disk.as_deref())?;
    if !waiting.exists(&token.path).await? {
        return Ok(None);
    }
    // Checked again, as a file field's upload is, in case the rules changed since the upload.
    if let Some(rules) = rules
        && rules.problem(&waiting, &token.path).await?.is_some()
    {
        return Ok(None);
    }
    Ok(Some(KeptUpload {
        disk: token.disk,
        path: token.path,
        name: token.name,
    }))
}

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

/// The files that a save or an action's run stored, which [`settle`](Self::settle) ends as the write that names them
/// ended.
#[derive(Default)]
#[must_use = "a write settles the files it stored"]
pub struct StoredFiles {
    uploads: Vec<WaitingUpload>,
    stored: Vec<(FileStorage, String)>,
    replaced: Vec<RecordFile>,
    // Where another record may hold a replaced file, which then stays.
    holders: Option<FileHolders>,
    attached: Vec<Attached>,
    // What a related value wrote outside the save's transaction, such as a media's file, undoes once it rolls back.
    rollbacks: Vec<Rollback>,
    // The write's, which tells what became of the copies whatever the write answered.
    transaction: Option<TransactionObserver>,
}

/// Work that a related value's save leaves for its transaction's rollback, as [`Save::on_rollback`](crate::form::Save::on_rollback)
/// takes it.
pub(crate) type Rollback = Pin<Box<dyn Future<Output = ()> + Send>>;

impl fmt::Debug for StoredFiles {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StoredFiles")
            .field("uploads", &self.uploads)
            .field("stored", &self.stored)
            .field("replaced", &self.replaced)
            .field("attached", &self.attached)
            .field("rollbacks", &self.rollbacks.len())
            .finish_non_exhaustive()
    }
}

/// An upload's disk and path, where it waits for a save.
pub(crate) type WaitingUpload = (Option<String>, String);

#[derive(Debug)]
struct Attached {
    field: &'static str,
    storage: FileStorage,
    files: BTreeMap<String, AttachedFile>,
}

#[derive(Debug)]
struct AttachedFile {
    path: String,
    // The document's own upload, which its draft names until it settles.
    upload: Option<WaitingUpload>,
}

impl StoredFiles {
    /// Ends the files as the write that `written` is the outcome of. Once its transaction commits, the uploads that it
    /// took and the files that the record no longer holds go; once it rolls back, the copies go, and the uploads stay
    /// for the user to save again. A transaction around the write may still roll it back, so the files then wait for
    /// the request or the job to finish.
    ///
    /// They all stay where nothing tells whether the record names them: after a commit whose reply was lost, or after
    /// a write that failed outside a transaction.
    ///
    /// A write that succeeded hands the attachments of the collaborative editors, with the URLs that show them, to the
    /// update that settles them in their drafts. Their uploads go once the drafts hold the stored paths.
    pub fn settle<T>(self, written: &laravel::Result<T>) -> Pin<Box<dyn Future<Output = ()> + Send>> {
        // The host's own transaction may have committed while the work that waited for the commit failed.
        let saved = written
            .as_ref()
            .err()
            .is_none_or(|error| error.is::<AfterCommitError>());
        Box::pin(self.settle_as(saved))
    }

    async fn settle_as(mut self, saved: bool) {
        if saved {
            attach(std::mem::take(&mut self.attached)).await;
        }
        let Some(transaction) = self.transaction.take() else {
            if saved {
                self.end(TransactionOutcome::Committed).await;
            }
            return;
        };
        if let Some(outcome) = transaction.outcome() {
            self.end(outcome).await;
        } else if !self.is_empty() {
            context::on_finish(async move || {
                if let Some(outcome) = transaction.outcome() {
                    self.end(outcome).await;
                }
                Ok(())
            });
        }
    }

    /// Adds what the related values of the save left: the uploads that they took, which go once the save commits, and
    /// the work that undoes what they wrote, once it rolls back, in the transaction that `transaction` observes, the
    /// save's.
    pub(crate) fn add_related(
        &mut self,
        uploads: Vec<KeptUpload>,
        rollbacks: Vec<Rollback>,
        transaction: Option<TransactionObserver>,
    ) {
        if uploads.is_empty() && rollbacks.is_empty() {
            return;
        }
        self.uploads
            .extend(uploads.into_iter().map(|upload| (upload.disk, upload.path)));
        self.rollbacks.extend(rollbacks);
        if self.transaction.is_none() {
            self.transaction = transaction;
        }
    }

    /// Keeps the files that the save replaced and that a row of `holders` still holds.
    pub(crate) fn keep_held(&mut self, holders: FileHolders) {
        self.holders = Some(holders);
    }

    /// Deletes the files that the save stored, as it wrote nothing. The uploads stay, so that the user
    /// can save again.
    pub(crate) async fn discard(self) {
        self.end(TransactionOutcome::RolledBack).await;
    }

    fn is_empty(&self) -> bool {
        self.uploads.is_empty() && self.stored.is_empty() && self.replaced.is_empty() && self.rollbacks.is_empty()
    }

    // A file that can't be deleted is reported, as the write has ended already.
    async fn end(self, outcome: TransactionOutcome) {
        match outcome {
            TransactionOutcome::Committed => {
                delete_uploads(self.uploads).await;
                delete_replaced(&self.replaced, self.holders).await;
            }
            TransactionOutcome::RolledBack => {
                let stored = self.stored.iter();
                delete_files(stored.map(|(storage, path)| (storage.named(), path.as_str())).collect()).await;
                for rollback in self.rollbacks {
                    rollback.await;
                }
            }
            TransactionOutcome::Unknown => {}
        }
    }
}

async fn attach(attached: Vec<Attached>) {
    let mut documents = BTreeMap::new();
    for Attached { field, storage, files } in attached {
        let mut attachments = BTreeMap::new();
        for (token, AttachedFile { path, upload }) in files {
            // Without its URL, the image shows from the one that the edit page gives its path.
            let url = storage.url(&path).await.map_err(laravel::report).ok();
            attachments.insert(token, Attachment { path, url, upload });
        }
        documents.insert(field.to_owned(), attachments);
    }
    crate::collaboration::sync::attached(documents);
}

pub(crate) async fn delete_uploads(uploads: Vec<WaitingUpload>) {
    delete_files(
        uploads
            .iter()
            .map(|(files, path)| (files.as_deref(), path.as_str()))
            .collect(),
    )
    .await;
}

/// Deletes the files, each named by its disk and its path, and reports and returns those that it can't delete.
async fn delete_files<'f>(files: Vec<(Option<&'f str>, &'f str)>) -> BTreeSet<(Option<&'f str>, String)> {
    let mut disks: BTreeMap<Option<&str>, Vec<&str>> = BTreeMap::new();
    for (name, path) in files {
        disks.entry(name).or_default().push(path);
    }
    let mut kept = BTreeSet::new();
    for (name, paths) in disks {
        match disk(name) {
            Ok(disk) => {
                for (path, error) in delete_paths(&disk, &paths).await {
                    laravel::report(error);
                    kept.insert((name, path));
                }
            }
            Err(error) => {
                laravel::report(error);
                kept.extend(paths.into_iter().map(|path| (name, path.to_owned())));
            }
        }
    }
    kept
}

/// Deletes the files of `disk` at `paths`, and returns those that are left, each as `paths` names it.
pub(crate) async fn delete_paths(disk: &Disk, paths: &[&str]) -> Vec<(String, laravel::Error)> {
    let Err(error) = disk.delete_many(paths).await else {
        return Vec::new();
    };
    let mut left = Vec::new();
    if let Some(failed) = error.downcast_ref::<DeleteFailed>() {
        let given: BTreeMap<String, &str> = paths.iter().map(|path| (normalized(path), *path)).collect();
        for (path, error) in failed.failures() {
            let path = given.get(path).copied().unwrap_or(path);
            left.push((path.to_owned(), error.clone()));
        }
    } else {
        // The disk refuses every path when one is invalid.
        for path in paths {
            if let Err(error) = disk.delete(path).await {
                left.push(((*path).to_owned(), error));
            }
        }
    }
    left
}

/// `path` as a disk's errors name it.
fn normalized(path: &str) -> String {
    let segments: Vec<&str> = path
        .split('/')
        .filter(|segment| !matches!(*segment, "" | "."))
        .collect();
    segments.join("/")
}

async fn delete_replaced(replaced: &[RecordFile], holders: Option<FileHolders>) {
    let unheld = match holders {
        Some(holders) => holders.unheld(replaced).await,
        None => Ok(replaced.iter().collect()),
    };
    match unheld {
        Ok(unheld) => _ = delete_record_files(unheld).await,
        // Without an answer from the database, another record may hold them.
        Err(error) => laravel::report(error),
    }
}

struct Pending {
    storage: FileStorage,
    token: Token,
    destination: String,
}

struct Settling<'a> {
    target: &'a UploadTarget,
    session: Option<String>,
    document: Option<String>,
    errors: InvalidInput,
    pending: Vec<Pending>,
    replaced: Vec<RecordFile>,
    attached: Vec<Attached>,
}

impl Settling<'_> {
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
        let wording = Wording::current().await;
        let invalid = |errors: &mut InvalidInput, problem: Option<Problem>| {
            let label = field.field_rules().attribute(&field.label());
            match problem {
                Some(problem) => problem.add(errors, error_key, &label, &wording),
                None => _ = errors.add(error_key, with_attribute(&wording.message("validation.in"), &label)),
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
            let upload_of_document = token.is_of_document().then(|| (token.disk.clone(), token.path.clone()));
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
                attached.insert(
                    item.clone(),
                    AttachedFile {
                        path: destination.clone(),
                        upload: upload_of_document,
                    },
                );
            }
            settled.insert(item, destination);
        }
        if !attached.is_empty() && self.document.is_some() {
            self.attached.push(Attached {
                field: field.name(),
                storage: upload.storage.clone(),
                files: attached,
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

// Any value but `null`, the record's own stored paths and this session's tokens is a `422`, before anything is stored.
pub(crate) async fn store_files(
    form: &FormSpec,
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
    let operation = if record.is_some() {
        Operation::Edit
    } else {
        Operation::Create
    };
    let fields = fields_of_page(form.fields(), operation);
    for &field in &fields {
        let Some(upload) = field.upload() else {
            continue;
        };
        if let Some(column) = upload.names {
            // The names come from what the record held and from the uploads, never from the input.
            values.remove(column);
            if values.contains_key(field.name()) {
                let held = record.map_or(Value::Null, |record| record[column].clone());
                values.insert(column.to_owned(), held);
            }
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
            replace(&mut settling, upload, field.name(), stored, &kept);
        }
    }
    let lists: Vec<&Field> = fields
        .into_iter()
        .filter(|field| field.items().is_some() && values.contains_key(field.name()))
        .collect();
    let mut kept = BTreeMap::new();
    let held = match record.and_then(Value::as_object) {
        Some(record) => {
            keep_unwritten(lists.clone(), record, values, keys, "", &mut kept).await?;
            held_item_files(lists.iter().copied(), record, &ViewableFiles::all()).await?
        }
        None => BTreeMap::new(),
    };
    settle_items(&mut settling, lists, values, "", "", &held, &mut kept).await?;
    for (path, held) in held {
        let kept = kept.remove(&path).unwrap_or_default();
        replace(&mut settling, held.upload, &path, held.paths, &kept);
    }
    if !settling.errors.is_empty() {
        return Err(settling.errors.into());
    }
    let mut files = StoredFiles {
        replaced: settling.replaced,
        attached: settling.attached,
        transaction: db::observe_transaction(),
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
        // The draft names a document's upload until it settles.
        if !token.is_of_document() {
            files.uploads.push((token.disk, token.path));
        }
        files.stored.push((storage, destination));
    }
    Ok(files)
}

fn replace(
    settling: &mut Settling<'_>,
    upload: &Upload,
    field: &str,
    stored: BTreeSet<String>,
    kept: &BTreeSet<String>,
) {
    // A file that no save stored may belong to another part of the application.
    let replaced = stored
        .into_iter()
        .filter(|path| !kept.contains(path))
        .filter_map(|path| {
            let name = upload.stored_name(&path)?.to_owned();
            Some(record_file(upload, field, path, name))
        });
    settling.replaced.extend(replaced);
}

struct HeldFiles<'a> {
    upload: &'a Upload,
    paths: BTreeSet<String>,
    names: Map<String, Value>,
}

impl<'a> HeldFiles<'a> {
    fn new(upload: &'a Upload) -> Self {
        Self {
            upload,
            paths: BTreeSet::new(),
            names: Map::new(),
        }
    }

    // The files of `value`, with their names from `values`, which hold the names column beside it.
    async fn add(&mut self, value: &Value, values: &Map<String, Value>) -> laravel::Result<()> {
        let base = self.upload.base().await?;
        let paths = self.upload.paths(value, base.as_deref());
        if let Some(column) = self.upload.names {
            let retained: Vec<String> = paths.iter().cloned().collect();
            for (path, name) in stored_names(values.get(column).unwrap_or(&Value::Null), &retained) {
                self.names.insert(path, Value::String(name));
            }
        }
        self.paths.extend(paths);
        Ok(())
    }
}

async fn held_item_files<'a>(
    lists: impl IntoIterator<Item = &'a Field>,
    record: &'a Map<String, Value>,
    viewable: &ViewableFiles,
) -> laravel::Result<BTreeMap<String, HeldFiles<'a>>> {
    let mut held: BTreeMap<String, HeldFiles<'a>> = BTreeMap::new();
    for item in item_fields(lists, record) {
        // An item that the save rewrites in part holds only the values it keeps.
        let (Some(upload), Some(value)) = (item.field.upload(), item.values.get(item.field.name())) else {
            continue;
        };
        if !upload.storage.is_public() && !viewable.holds(item.related.as_ref()) {
            continue;
        }
        let files = held.entry(item.path).or_insert_with(|| HeldFiles::new(upload));
        files.add(value, item.values).await?;
    }
    Ok(held)
}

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
            let (Some(items), Some(records), Some(written)) =
                (list.items(), record.get(list.name()), values.get(list.name()))
            else {
                continue;
            };
            let (records, written) = (items.entries(records), items.entries(written));
            let (Some(has_many), Some(kind)) = (items.has_many(), items.kinds().into_iter().next()) else {
                continue;
            };
            let carried = keys.list(list.name());
            for stored in records.iter().filter_map(Value::as_object) {
                let stored_key = stored.get(has_many.key()).and_then(crate::table::option_text);
                // The values of a layout are its one record's, whether or not they carry its key.
                let carrier = if has_many.is_one() {
                    (!carried.is_empty()).then_some(0)
                } else {
                    stored_key
                        .as_deref()
                        .and_then(|stored_key| carried.iter().position(|item| item.key() == Some(stored_key)))
                };
                let unwritten = match carrier {
                    None if has_many.is_deletable() => continue,
                    None => stored.clone(),
                    Some(index) => {
                        let item = written.get(index).and_then(Value::as_object);
                        let writes = |name: &str| item.is_some_and(|item| item.contains_key(name));
                        if let Some(item) = item {
                            let nested = kind.form.fields().filter(|field| writes(field.name())).collect();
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
                let unwritten = Value::Object(unwritten);
                let held = if has_many.is_one() {
                    unwritten
                } else {
                    Value::Array(vec![unwritten])
                };
                let one = Map::from_iter([(list.name().to_owned(), held)]);
                for (field_path, held) in held_item_files([list], &one, &ViewableFiles::all()).await? {
                    kept.entry(format!("{path}{field_path}"))
                        .or_default()
                        .extend(held.paths);
                }
            }
        }
        Ok(())
    })
}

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
            let (Some(items), Some(entries)) = (list.items(), values.get_mut(list.name())) else {
                continue;
            };
            for (index, entry) in items.entries_mut(entries).iter_mut().enumerate() {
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
                let nested = kind.form.fields().filter(|field| field.items().is_some()).collect();
                settle_items(settling, nested, item, &kind_path, &format!("{item_key}."), held, kept).await?;
            }
        }
        Ok(())
    })
}

/// Empties the file fields of `form` in `values`, and those of its lists' items, and takes the attached images out of
/// its content.
pub(crate) async fn detach_files(form: &FormSpec, values: &mut Map<String, Value>) -> laravel::Result<()> {
    detach_fields(form.fields().collect(), values).await
}

fn detach_fields<'a>(fields: Vec<&'a Field>, values: &'a mut Map<String, Value>) -> BoxFuture<'a, ()> {
    Box::pin(async move {
        for field in fields {
            let Some(value) = values.get_mut(field.name()) else {
                continue;
            };
            if let Some(upload) = field.upload() {
                match (&upload.content, &mut *value) {
                    (Some(content), value) => content.detach(value, upload.base().await?.as_deref()),
                    (None, Value::Array(paths)) => paths.clear(),
                    (None, value) => *value = Value::Null,
                }
            } else if let Some(items) = field.items() {
                for entry in items.entries_mut(value) {
                    if let Some((kind, item)) = items.kind_of_mut(entry) {
                        detach_fields(kind.form.fields().collect(), item).await?;
                    }
                }
            }
        }
        Ok(())
    })
}

/// A file that a save of a form stored, which a record holds.
#[derive(Debug, Clone)]
pub(crate) struct RecordFile {
    pub(crate) storage: FileStorage,
    pub(crate) directory: String,
    pub(crate) path: String,
    // The random part of the path, which names the file alone.
    pub(crate) name: String,
    // The field of the form that holds it, itself or in its items.
    pub(crate) field: String,
    pub(crate) stays: bool,
}

/// Deletes the files, and reports and returns those that it can't delete.
pub(crate) async fn delete_record_files(files: Vec<&RecordFile>) -> Vec<&RecordFile> {
    let kept = delete_files(
        files
            .iter()
            .map(|file| (file.storage.named(), file.path.as_str()))
            .collect(),
    )
    .await;
    files
        .into_iter()
        .filter(|file| kept.contains(&(file.storage.named(), file.path.clone())))
        .collect()
}

/// The files that a save of `form` stored, which `record` holds in its file fields, in the items of its lists and as
/// the attachments of its content.
pub(crate) async fn record_files(form: &FormSpec, record: &Value) -> laravel::Result<Vec<RecordFile>> {
    let mut files = Vec::new();
    for (field, HeldFiles { upload, paths, .. }) in held_files(form.fields(), record, &ViewableFiles::all()).await? {
        for path in paths {
            if let Some(name) = upload.stored_name(&path).map(str::to_owned) {
                files.push(record_file(upload, &field, path, name));
            }
        }
    }
    Ok(files)
}

fn record_file(upload: &Upload, field: &str, path: String, name: String) -> RecordFile {
    RecordFile {
        storage: upload.storage.clone(),
        directory: upload.directory.clone(),
        path,
        name,
        field: field.split('.').next().unwrap_or(field).to_owned(),
        stays: upload.without_deleting_with_record,
    }
}

pub(crate) fn has_uploads(form: &FormSpec) -> bool {
    form.fields().any(uploads)
}

/// Whether a field of `form` takes files, one that stores them or a custom field that hands them to its code.
pub(crate) fn takes_uploads(form: &FormSpec) -> bool {
    form.fields()
        .chain(item_form_fields(form.fields()).into_iter().map(|(_, field)| field))
        .any(|field| field.upload().is_some() || field.related_uploads().is_some())
}

/// The largest `max_size` of `fields` and of those in their items, in kilobytes.
pub(crate) fn largest_upload<'a>(fields: impl IntoIterator<Item = &'a Field>) -> Option<u32> {
    let fields: Vec<&Field> = fields.into_iter().collect();
    let items = item_form_fields(fields.iter().copied());
    fields
        .into_iter()
        .chain(items.into_iter().map(|(_, field)| field))
        .filter_map(|field| file_rules(field)?.max_size)
        .max()
}

fn file_rules(field: &Field) -> Option<&FileRules> {
    field.upload().map(Upload::rules).or(field.related_uploads())
}

pub(crate) fn uploads(field: &Field) -> bool {
    field.upload().is_some()
        || field
            .items()
            .is_some_and(|items| items.kinds().iter().any(|kind| kind.form.fields().any(uploads)))
}

pub(crate) fn upload_rules(
    fields: &[&Field],
    access: &FieldAccess,
    path: &str,
    operation: Operation,
) -> laravel::Result<FileRules> {
    let takes_files = |field: &Field| field.upload().is_some() || field.related_uploads().is_some();
    if located(fields.iter().copied(), access, path, operation, &takes_files).is_none() {
        return Err(laravel::abort(404));
    }
    let writable = fields.iter().copied().filter(|field| field.is_writable_on(operation));
    let (field, _) = located(writable, access, path, operation, &|field| {
        takes_files(field) && field.is_writable_on(operation)
    })
    .filter(|(_, locked)| !locked)
    .ok_or_else(|| laravel::abort(403))?;
    let mut rules = file_rules(field).cloned().unwrap_or_default();
    rules.label = Some(field.field_rules().attribute(&field.label()));
    Ok(rules)
}

impl FormSpec {
    pub(crate) async fn upload_rules<U: Send + Sync + 'static>(
        &self,
        user: &U,
        path: &str,
        operation: Operation,
    ) -> laravel::Result<FileRules> {
        let fields: Vec<_> = self.fields().collect();
        upload_rules(&fields, &self.field_access(user).await?, path, operation)
    }
}

fn paths(value: &Value) -> BTreeSet<&str> {
    match value {
        Value::String(path) => BTreeSet::from([path.as_str()]),
        Value::Array(items) => items.iter().filter_map(Value::as_str).collect(),
        _ => BTreeSet::new(),
    }
}

async fn held_files<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    record: &'a Value,
    viewable: &ViewableFiles,
) -> laravel::Result<BTreeMap<String, HeldFiles<'a>>> {
    let Some(record) = record.as_object() else {
        return Ok(BTreeMap::new());
    };
    let fields: Vec<&Field> = fields.into_iter().collect();
    let mut held = held_item_files(fields.iter().copied(), record, viewable).await?;
    for field in fields {
        if let (Some(upload), Some(value)) = (field.upload(), record.get(field.name())) {
            if !upload.storage.is_public() && !viewable.holds(None) {
                continue;
            }
            let mut files = HeldFiles::new(upload);
            files.add(value, record).await?;
            held.insert(field.name().to_owned(), files);
        }
    }
    held.retain(|_, files| !files.paths.is_empty());
    Ok(held)
}

/// Whose private files a page's form shows: those of its record, and those of each related record that a repeater or a
/// layout edits.
#[derive(Debug, Clone)]
pub(crate) struct ViewableFiles {
    record: bool,
    related: Option<BTreeMap<RelatedKey, bool>>,
}

impl ViewableFiles {
    /// Those of every record.
    pub(crate) fn all() -> Self {
        Self {
            record: true,
            related: None,
        }
    }

    pub(crate) fn new(record: bool, related: BTreeMap<RelatedKey, bool>) -> Self {
        Self {
            record,
            related: Some(related),
        }
    }

    /// Whether the user may view the record of `related`, or with none the page's own.
    pub(crate) fn holds(&self, related: Option<&RelatedKey>) -> bool {
        match (&self.related, related) {
            (Some(viewable), Some(record)) => viewable.get(record).copied().unwrap_or_default(),
            _ => self.record,
        }
    }
}

pub(crate) fn holds_private_files(field: &Field) -> bool {
    field.upload().is_some_and(|upload| !upload.storage.is_public())
        || field.items().is_some_and(|items| {
            items
                .kinds()
                .iter()
                .any(|kind| kind.form.fields().any(holds_private_files))
        })
}

/// The URLs that show the files that `record` holds, by field and path. A private file has one only when `viewable`
/// holds the files of its record.
pub(crate) async fn file_urls<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    record: &'a Value,
    viewable: &ViewableFiles,
) -> laravel::Result<FileUrls> {
    let mut urls = FileUrls::default();
    for (field, files) in held_files(fields, record, viewable).await? {
        let by_path = urls.0.entry(field).or_default();
        for path in files.paths {
            let url = files.upload.storage.url(&path).await?;
            by_path.insert(path, url);
        }
    }
    Ok(urls)
}

/// The signed URLs that download the files that the `downloadable` fields of `record` hold, as [`file_urls`] gives
/// the others.
pub(crate) async fn download_urls<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    record: &'a Value,
    viewable: &ViewableFiles,
) -> laravel::Result<FileUrls> {
    let mut urls = FileUrls::default();
    for (field, files) in held_files(fields, record, viewable).await? {
        if !files.upload.downloadable {
            continue;
        }
        let by_path = urls.0.entry(field).or_default();
        for path in files.paths {
            let name = files.names.get(&path).and_then(Value::as_str);
            let url = files.upload.storage.download_url(&path, name).await?;
            by_path.insert(path, url);
        }
    }
    Ok(urls)
}

pub(crate) fn opens_files(field: &Field) -> bool {
    field.upload().is_some_and(|upload| upload.openable)
        || field
            .items()
            .is_some_and(|items| items.kinds().iter().any(|kind| kind.form.fields().any(opens_files)))
}

/// What the browser may open of the files that the `openable` fields of `record` hold, as [`file_urls`] gives the URLs,
/// or none without such a field.
pub(crate) async fn file_details<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    record: &'a Value,
    viewable: &ViewableFiles,
) -> laravel::Result<Option<FileDetailsByPath>> {
    let fields: Vec<&Field> = fields.into_iter().collect();
    if !fields.iter().copied().any(opens_files) {
        return Ok(None);
    }
    let mut details = FileDetailsByPath::default();
    for (field, files) in held_files(fields, record, viewable).await? {
        if !files.upload.openable {
            continue;
        }
        let name = |path: &String| files.names.get(path).and_then(Value::as_str);
        let named = files.paths.iter().map(|path| (path.as_str(), name(path)));
        let read = all_file_details(&files.upload.storage, named).await?;
        details.0.insert(field, files.paths.iter().cloned().zip(read).collect());
    }
    Ok(Some(details))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use laravel::db::Json;
    use serde_json::json;

    use serde::{Deserialize, Serialize};

    use super::*;
    use crate::Input;
    use crate::action::InputField;
    use crate::form::{Form, FormComponentSpec, Operation, Repeater, TextInput};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;

    fn schema<V: 'static>(field: FileUpload<Post, V>) -> Value {
        serde_json::to_value(field.spec.to_schema()).unwrap()
    }

    fn application() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    async fn a_file_that_the_disk_keeps_leaves_the_others_to_go(_app: laravel::Application) -> laravel::Result<()> {
        let covers = storage::fake("local")?;
        // The disk deletes no directory as a file.
        covers.put("covers/stuck.png/in-the-way", "").await?;
        let left = async |kept: &str| -> laravel::Result<Vec<String>> {
            covers.put("covers/gone.png", "png").await?;
            let left = delete_paths(&storage::disk("local")?, &[kept, "covers/gone.png"]).await;
            covers.assert_missing("covers/gone.png").await;
            Ok(left.into_iter().map(|(path, _)| path).collect())
        };

        assert_eq!(left("covers//stuck.png").await?, ["covers//stuck.png"]);
        assert_eq!(left("../secret.png").await?, ["../secret.png"]);
        Ok(())
    }

    #[test]
    fn a_path_is_the_fields_own_when_a_save_could_have_given_it() {
        let name = "a".repeat(STORED_NAME_LENGTH);
        let mut upload = Upload {
            directory: "covers".into(),
            ..Upload::default()
        };
        for path in [
            upload.destination("Cover.PNG", "halogen-tmp/1/x.png"),
            upload.destination("cover", "halogen-tmp/1/x"),
        ] {
            assert!(upload.stored_name(&path).is_some(), "{path}");
        }
        for path in [
            "covers/default.png".to_owned(),
            format!("{name}.png"),
            format!("avatars/{name}.png"),
            format!("covers/2027/{name}.png"),
            format!("covers/../covers/{name}.png"),
            format!("covers/{name}x.png"),
            format!("covers/{name}/"),
            format!("covers/{name}/.."),
            format!("covers/{name}/../../secret.txt"),
            format!("covers/{name}.png/../../secret.txt"),
        ] {
            assert_eq!(upload.stored_name(&path), None, "{path}");
        }

        upload.file_name = Some(FileNameFn(Arc::new(|name: &str| name.to_lowercase())));
        let path = upload.destination("Ảnh bìa.PNG", "halogen-tmp/1/x.png");
        assert!(upload.stored_name(&path).is_some(), "{path}");
        upload.directory = String::new();
        assert_eq!(upload.stored_name(&format!("{name}.png")), Some(name.as_str()));
        assert_eq!(upload.stored_name(&format!("covers/{name}.png")), None);
    }

    #[test]
    fn a_file_field_describes_its_uploads() {
        let cover = schema(
            FileUpload::new(Post::TITLE)
                .image()
                .accepted_file_types(["image/png", "image/webp"])
                .max_size(2048)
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
        assert_eq!(field.spec.field.default_value(), Some(&json!([])));
        let tags = schema(field);
        assert_eq!((&tags["multiple"], &tags["reorderable"]), (&json!(true), &json!(true)));
        const { assert!(<Json<Vec<String>> as FormValue>::LIST) };
    }

    #[test]
    fn an_optional_column_takes_null() {
        let field = FileUpload::new(Post::BODY);
        assert!(field.spec.field.is_nullable());
        assert!(field.spec.field.is_writable_on(Operation::Edit));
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
        let plain = FileUpload::new(Post::TAGS)
            .spec
            .field
            .field_rules()
            .rules(false, None, None, &[])
            .len();
        let limited = FileUpload::new(Post::TAGS).min_files(1).max_files(10).spec.field;
        assert_eq!(limited.field_rules().rules(false, None, None, &[]).len(), plain + 2);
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
        assert!(FileRules::default().rules(&Wording::english()).is_empty());
        let rules = FileRules {
            image: true,
            accepted_file_types: vec!["image/png".into()],
            min_size: Some(1),
            max_size: Some(512),
            dimensions: Some(ImageDimensions::new().min_width(1200)),
            aspect_ratio: None,
            label: None,
        };
        assert_eq!(rules.rules(&Wording::english()).len(), 5);
    }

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
        square.add(&mut errors, "cover", "cover", &Wording::english());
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

    #[derive(Serialize, Deserialize)]
    struct Photo {
        caption: String,
        image: Option<String>,
    }

    impl Photo {
        const CAPTION: InputField<Self, String> = InputField::new("caption");
        const IMAGE: InputField<Self, Option<String>> = InputField::new("image");
    }

    impl Input for Photo {}

    impl FormValue for Photo {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    struct Gallery;

    impl ModelColumn<Post> for Gallery {
        type Value = Json<Vec<Photo>>;

        fn name(&self) -> &'static str {
            "gallery"
        }
    }

    #[test]
    fn an_upload_takes_the_rules_of_its_pages_field() {
        let form = Form::<Post>::new().components((
            FileUpload::new(Post::BODY).hidden_on(Operation::Edit),
            FileUpload::new(Post::BODY).image().hidden_on(Operation::Create),
        ));
        let fields: Vec<&Field> = form.fields().collect();
        let is_image = |operation| {
            upload_rules(&fields, &FieldAccess::default(), "body", operation)
                .unwrap()
                .image
        };
        assert!(!is_image(Operation::Create));
        assert!(is_image(Operation::Edit));
    }

    #[test]
    fn a_repeater_items_file_field_uploads_by_its_path() {
        let form = Form::<Post>::new().components((
            FileUpload::new(Post::BODY),
            Repeater::new(Gallery).schema(|photo| {
                photo.components((TextInput::new(Photo::CAPTION), FileUpload::new(Photo::IMAGE).image()))
            }),
        ));
        assert!(has_uploads(&form.spec));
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
    fn the_largest_upload_may_be_an_items() {
        let form = Form::<Post>::new().components((
            FileUpload::new(Post::BODY).max_size(512),
            Repeater::new(Gallery)
                .schema(|photo| photo.components((FileUpload::new(Photo::IMAGE).image().max_size(20_480),))),
        ));
        assert_eq!(largest_upload(form.fields()), Some(20_480));
    }

    #[test]
    fn a_copy_leaves_the_files_out_of_the_fields_and_the_items() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            FileUpload::new(Post::BODY),
            Repeater::new(Gallery).schema(|photo| {
                photo.components((TextInput::new(Photo::CAPTION), FileUpload::new(Photo::IMAGE).image()))
            }),
        ));
        let mut values = json!({
            "title": "Notes",
            "body": "posts/a.pdf",
            "gallery": [{ "caption": "Lan", "image": "photos/lan.png" }],
        });
        ready(detach_files(&form.spec, values.as_object_mut().unwrap())).unwrap();
        assert_eq!(
            values,
            json!({ "title": "Notes", "body": null, "gallery": [{ "caption": "Lan", "image": null }] })
        );
    }

    #[test]
    fn a_file_column_holds_one_path_or_a_list() {
        assert_eq!(paths(&json!("a.png")), BTreeSet::from(["a.png"]));
        assert_eq!(paths(&json!(["a.png", "b.png"])), BTreeSet::from(["a.png", "b.png"]));
        assert!(paths(&Value::Null).is_empty());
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
            let keys = ItemKeys::of(&form.spec, input.as_object().unwrap());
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

    fn counted(runs: &Arc<AtomicUsize>) -> Rollback {
        let runs = Arc::clone(runs);
        Box::pin(async move {
            runs.fetch_add(1, Ordering::SeqCst);
        })
    }

    #[tokio::test]
    async fn a_related_values_rollback_work_runs_once_the_save_rolls_back_and_never_on_a_commit() {
        let runs = Arc::new(AtomicUsize::new(0));
        let mut rolled_back = StoredFiles::default();
        rolled_back.add_related(Vec::new(), vec![counted(&runs), counted(&runs)], None);
        rolled_back.end(TransactionOutcome::RolledBack).await;
        assert_eq!(runs.load(Ordering::SeqCst), 2);

        let mut committed = StoredFiles::default();
        committed.add_related(Vec::new(), vec![counted(&runs)], None);
        committed.end(TransactionOutcome::Committed).await;
        assert_eq!(runs.load(Ordering::SeqCst), 2);
    }
}
