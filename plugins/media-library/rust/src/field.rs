use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::File;
use std::io::{Seek, SeekFrom};

use halogen::NamedImage;
use halogen::custom::{CustomField, HostField};
use halogen::form::{Change, Check, FormValue, Read, RelatedOption, RelatedValue, Save, Upload};
use halogen::i18n::Label;
use laravel::lang;
use laravel::model::Model;
use laravel::stream::TryStreamExt;
use laravel::validation::{Field, InputValue, InvalidInput, Message, Rule, RuleError, ValidationRule};
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use spatie_medialibrary::{Error, ExactFileRemover, FileRemover, Manipulation, Media, MediaLibrary, ModelRef};
use tokio::io::AsyncWriteExt;

use crate::links::Links;
use crate::texts::{MediaLanguage, MediaPropertyProps, Sent, Texts, properties_schema, shown};
use crate::{MediaCollection, MediaProperty};

/// The field of one collection of a record's media, a custom element of the plugin's module: it uploads files through
/// the panel's upload route, and reorders, renames, describes, crops and deletes the media.
///
/// ```ignore
/// MediaUpload::related("photos", MediaCollection::new(photos()).preview("thumb").reorderable())
///     .label("Photos")
/// ```
pub struct MediaUpload;

impl CustomField for MediaUpload {
    const COMPONENT: &'static str = "MediaUpload";
    type Props = MediaUploadProps;
    type Value = Vec<MediaItem>;
}

impl MediaUpload {
    /// The field `name` of `collection`'s media, which a record's form holds in no column of the model. Its props and
    /// its uploads' rules come from the collection, and it has every setter of a field.
    #[track_caller]
    pub fn related<M: Model>(name: &'static str, collection: MediaCollection<M>) -> HostField<M, Vec<MediaItem>> {
        let props = collection.props(&Texts::new(collection.properties.clone(), Vec::new()));
        let rules = collection.rules();
        let limit = collection.limit();
        // Whether the user may choose, and the panel's content languages, come with each request.
        let asking = (collection.existing || !collection.properties.is_empty()).then(|| collection.clone());
        let mut field = <Self as CustomField>::related(name, props, collection).uploads(rules);
        if let Some(collection) = asking {
            field = field.props_with(move || {
                let collection = collection.clone();
                async move {
                    let existing = collection.may_choose().await?;
                    Ok(MediaUploadProps {
                        existing,
                        ..collection.props(&collection.texts().await?)
                    })
                }
            });
        }
        match limit {
            Some(limit) => field.rule(Rule::custom(HoldsAtMost(limit))),
            None => field,
        }
    }
}

/// The collection's limit as a rule of the field, so that the panel names the field by its label in the message.
struct HoldsAtMost(u32);

impl ValidationRule for HoldsAtMost {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let count = field.value.and_then(InputValue::as_array).map_or(0, <[_]>::len);
        if count <= usize::try_from(self.0).unwrap_or(usize::MAX) {
            return Ok(());
        }
        let message = if self.0 == 1 {
            Message::new("The :attribute field holds at most one file.")
        } else {
            Message::new("The :attribute field holds at most :count files.").with("count", self.0.to_string())
        };
        Err(field.reject(message))
    }
}

/// What `MediaUpload` receives as `props`, which `resources/js/halogen/media-upload.schema.json` describes.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaUploadProps {
    /// The collection's name.
    pub collection: String,
    /// How many media the collection holds at most, kept and new together.
    pub max_files: Option<u32>,
    /// The MIME types that the collection takes, any when empty.
    pub accepted_file_types: Vec<String>,
    /// The largest file, in kilobytes.
    pub max_size: Option<u32>,
    /// Whether the field draws its media as previews.
    pub image: bool,
    /// The conversion that previews a kept media once it exists.
    pub preview: Option<String>,
    /// Whether the user reorders the media.
    pub reorderable: bool,
    /// Whether the image editor crops an image.
    pub editable: bool,
    /// Whether the user may choose among the files of every record.
    pub existing: bool,
    /// The texts that the user gives each media, in their order.
    pub properties: Vec<MediaPropertyProps>,
    /// The languages of a text that has several, the main one first.
    pub languages: Vec<MediaLanguage>,
    /// The field's words.
    pub labels: MediaUploadLabels,
}

/// The words that `MediaUpload` shows, labels that read in each request's locale. The element fills `:name`, `:size`,
/// `:position`, `:count` and `:property`, and picks the form of the count of `too_many`, `existing_newest` and
/// `existing_too_many`, whose forms a `|` separates.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaUploadLabels {
    pub drop: Label,
    pub browse: Label,
    pub max_size: Label,
    pub max_files: Label,
    pub rename: Label,
    pub uploading: Label,
    pub remove: Label,
    pub move_up: Label,
    pub move_down: Label,
    pub crop: Label,
    pub cropped: Label,
    pub crop_help: Label,
    pub crop_left: Label,
    pub crop_top: Label,
    pub crop_width: Label,
    pub crop_height: Label,
    pub crop_apply: Label,
    pub crop_remove: Label,
    pub close: Label,
    pub crop_cancel: Label,
    pub crop_loading: Label,
    pub crop_failed: Label,
    pub too_large: Label,
    pub wrong_type: Label,
    pub too_many: Label,
    pub failed: Label,
    pub uploaded: Label,
    pub removed: Label,
    pub moved: Label,
    pub existing: Label,
    pub existing_search: Label,
    pub existing_found: Label,
    pub existing_newest: Label,
    pub existing_too_many: Label,
    pub existing_none: Label,
    pub existing_failed: Label,
    pub existing_chosen: Label,
    pub existing_add: Label,
    pub existing_cancel: Label,
    pub existing_added: Label,
    pub decorative: Label,
    pub decorative_help: Label,
    pub not_editable: Label,
    pub details: Label,
    pub details_place: Label,
    pub details_previous: Label,
    pub details_next: Label,
    pub details_done: Label,
    pub details_cancel: Label,
    pub details_name: Label,
    pub details_for_all: Label,
    pub details_used_for_all: Label,
    pub no_alternative_text: Label,
    pub text_missing: Label,
}

impl MediaUploadLabels {
    /// The plugin's words, for a collection of one file when `single`.
    pub(crate) fn new(single: bool) -> Self {
        let (drop, max_size, existing) = if single {
            ("Drop a file here, or", "up to :size", "Choose an existing file")
        } else {
            ("Drop files here, or", "up to :size each", "Choose existing files")
        };
        Self {
            drop: drop.into(),
            browse: "browse".into(),
            max_size: max_size.into(),
            max_files: "up to :count files".into(),
            rename: "Name of :name".into(),
            uploading: "Uploading :name".into(),
            remove: "Remove :name".into(),
            move_up: "Move :name up".into(),
            move_down: "Move :name down".into(),
            crop: "Crop :name".into(),
            cropped: "Cropped".into(),
            crop_help: "Drag the selection or its corners, or give its place in pixels of the original.".into(),
            crop_left: "Left".into(),
            crop_top: "Top".into(),
            crop_width: "Width".into(),
            crop_height: "Height".into(),
            crop_apply: "Apply".into(),
            crop_remove: "Remove the crop".into(),
            close: "Close".into(),
            crop_cancel: "Cancel".into(),
            crop_loading: "Loading the image".into(),
            crop_failed: "The image couldn't be read.".into(),
            too_large: "The file is larger than :size.".into(),
            wrong_type: "The collection doesn't take this type of file.".into(),
            too_many: "The collection holds up to :count file.|The collection holds up to :count files.".into(),
            failed: "The file couldn't be uploaded.".into(),
            uploaded: ":name uploaded.".into(),
            removed: ":name removed.".into(),
            moved: ":name moved to place :position of :count.".into(),
            existing: existing.into(),
            existing_search: "Search by name".into(),
            existing_found: "Files found: :count".into(),
            existing_newest:
                "The newest :count file. Search for older ones.|The newest :count files. Search for older ones.".into(),
            existing_too_many: "Choose up to :count file.|Choose up to :count files.".into(),
            existing_none: "No files match.".into(),
            existing_failed: "The files couldn't be loaded.".into(),
            existing_chosen: "Chosen: :count".into(),
            existing_add: "Add".into(),
            existing_cancel: "Cancel".into(),
            existing_added: ":name added.".into(),
            decorative: "Decorative image".into(),
            decorative_help: "A screen reader skips it.".into(),
            not_editable: "The application keeps this text in another form, so it can't be edited here.".into(),
            details: "Edit details of :name".into(),
            details_place: ":name, file :position of :count".into(),
            details_previous: "Previous".into(),
            details_next: "Next".into(),
            details_done: "Done".into(),
            details_cancel: "Cancel".into(),
            details_name: "Name".into(),
            details_for_all: "Use for all :count files".into(),
            details_used_for_all: ":property used for all :count files.".into(),
            no_alternative_text: "No alternative text".into(),
            text_missing: ":property is missing".into(),
        }
    }
}

/// An item of a `MediaUpload` field's value: a media that the collection keeps, a file that it adds, or a file that it
/// copies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum MediaItem {
    /// A media of the collection, by its UUID.
    Kept(KeptMedia),
    /// A file that the field uploaded, by its upload's token.
    New(NewMedia),
    /// A file of any record, by the UUID of its media, which the save copies.
    Existing(ExistingMedia),
}

impl MediaItem {
    fn name(&self) -> &str {
        match self {
            Self::Kept(media) => &media.name,
            Self::New(media) => &media.name,
            Self::Existing(media) => &media.name,
        }
    }

    fn crop(&self) -> Option<Crop> {
        match self {
            Self::Kept(media) => media.crop,
            Self::New(media) => media.crop,
            Self::Existing(media) => media.crop,
        }
    }

    fn texts(&self) -> Sent<'_> {
        let (properties, decorative) = match self {
            Self::Kept(media) => (&media.properties, media.decorative),
            Self::New(media) => (&media.properties, media.decorative),
            Self::Existing(media) => (&media.properties, media.decorative),
        };
        Sent {
            properties: properties.as_ref(),
            decorative,
        }
    }
}

impl From<MediaItem> for NamedImage {
    fn from(item: MediaItem) -> Self {
        let sent = item.texts();
        let (name, caption) = shown(item.name(), sent.properties, sent.decorative);
        let url = match item {
            MediaItem::Kept(media) => media.url,
            MediaItem::New(_) | MediaItem::Existing(_) => None,
        };
        Self { name, url, caption }
    }
}

/// A media that the collection keeps. A save reads its UUID, its name, its crop and its texts, and ignores what the
/// field loads for showing it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KeptMedia {
    /// Spatie's UUID of the media.
    pub uuid: String,
    /// The media's name, which the user may change.
    pub name: String,
    /// The name of the media's file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// The media's MIME type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// The size of the media's file, in bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// What previews the media: the field's conversion once it exists, else the original for an image that the
    /// browser draws.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The original, for an image that the browser draws, which the image editor crops.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original: Option<String>,
    /// The part of the original that the media's conversions show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<Crop>,
    /// The media's texts by their keys. One that a write leaves out stays, and null removes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "properties_schema")]
    pub properties: Option<Map<String, Value>>,
    /// Whether the image needs no alternative text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decorative: Option<bool>,
}

/// A file that the collection adds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewMedia {
    /// The token that the panel's upload route answered for the file.
    pub upload: String,
    /// The media's name, at first the file's.
    pub name: String,
    /// The part of the image that its conversions show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<Crop>,
    /// The media's texts by their keys. One that a write leaves out stays, and null removes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "properties_schema")]
    pub properties: Option<Map<String, Value>>,
    /// Whether the image needs no alternative text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decorative: Option<bool>,
}

/// A file that the collection copies from a media of any record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExistingMedia {
    /// The UUID of the media.
    pub existing: String,
    /// The copy's name, at first the media's.
    pub name: String,
    /// The part of the image that the copy's conversions show, or else the part that the media's show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<Crop>,
    /// The media's texts by their keys. One that a write leaves out stays, and null removes one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "properties_schema")]
    pub properties: Option<Map<String, Value>>,
    /// Whether the image needs no alternative text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decorative: Option<bool>,
}

/// The part of an image that its conversions show, in pixels of the original, which Spatie keeps as the media's own
/// manipulation of every conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Crop {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Crop {
    fn of(media: &Media) -> Option<Self> {
        media
            .manipulations
            .get(EVERY_CONVERSION)?
            .iter()
            .find_map(|manipulation| match *manipulation {
                Manipulation::Crop { x, y, width, height } => Some(Self { x, y, width, height }),
                _ => None,
            })
    }

    fn manipulation(self) -> Manipulation {
        Manipulation::Crop {
            x: self.x,
            y: self.y,
            width: self.width,
            height: self.height,
        }
    }
}

// Spatie's key for the manipulations of every conversion of a media.
const EVERY_CONVERSION: &str = "*";
const LONGEST_NAME: usize = 255;
// The existing files that one save copies.
const MOST_COPIED: usize = 500;

/// An item of the JSON that the form sends, read as the plugin's value.
impl FormValue for MediaItem {
    type Input = Self;

    fn decode(value: Value) -> Option<Self> {
        serde_json::from_value(value).ok()
    }

    fn encode(input: Self) -> Value {
        serde_json::to_value(input).unwrap_or(Value::Null)
    }

    fn json_schema() -> Schema {
        SchemaGenerator::default().into_root_schema_for::<Self>()
    }
}

impl<M: Model> RelatedValue<M> for MediaCollection<M> {
    type Value = Vec<MediaItem>;

    async fn load(&self, records: &[&M], _read: &Read) -> laravel::Result<Vec<Vec<MediaItem>>> {
        let library = self.library().await?;
        let owners = records
            .iter()
            .map(|record| ModelRef::from_model(*record))
            .collect::<Result<Vec<_>, _>>()?;
        let found = library.get_media_for_owners(&owners, self.name()).await?;
        let links = Links::new(&library, self.visibility_setting());
        let texts = self.texts().await?;
        let mut values = Vec::with_capacity(found.len());
        for media in found {
            let mut items = Vec::with_capacity(media.len());
            for media in media {
                let (properties, decorative) = texts.of(&media.custom_properties, &media.mime_type);
                items.push(MediaItem::Kept(KeptMedia {
                    url: links.preview(&media, self.preview.as_deref()).await?,
                    original: links.original(&media).await?,
                    crop: Crop::of(&media),
                    uuid: media.uuid.to_string(),
                    file_name: Some(media.file_name),
                    mime_type: Some(media.mime_type),
                    size: Some(media.size),
                    name: media.name,
                    properties,
                    decorative,
                }));
            }
            values.push(items);
        }
        Ok(values)
    }

    async fn check(&self, record: Option<&M>, items: &Vec<MediaItem>, check: &Check<'_>) -> laravel::Result<()> {
        let field = check.field();
        let mut errors = InvalidInput::new();
        let copies = items.iter().filter(|item| matches!(item, MediaItem::Existing(_)));
        if copies.count() > MOST_COPIED {
            let problem = lang::get!("Choose at most :count existing files.", count = MOST_COPIED);
            errors.add(field, problem);
            return Err(errors.into());
        }
        let texts = self.texts().await?;
        let owned = self.owned(record, items).await?;
        let sources = self.sources(items).await?;
        let (mut kept, mut chosen) = (HashSet::new(), HashSet::new());
        for (place, item) in items.iter().enumerate() {
            let at = format!("{field}.{place}");
            if let Some(problem) = item_problem(item) {
                errors.add(at, problem);
                continue;
            }
            match item {
                MediaItem::Kept(media) => {
                    let found = uuid::Uuid::parse_str(&media.uuid)
                        .ok()
                        .and_then(|uuid| owned.get(&uuid));
                    match found.filter(|found| kept.insert(found.uuid)) {
                        Some(found) => {
                            if let Some(problem) = text_problem(&texts, found, item) {
                                errors.add(at, problem);
                            }
                        }
                        None => {
                            errors.add(at, lang::get!("The media isn't one of this record's collection."));
                        }
                    }
                }
                MediaItem::New(media) => match check.upload(&media.upload).await? {
                    Some(upload) if !texts.is_empty() => {
                        let mime_type = mime_type(&upload).await?;
                        let name = media.name.trim();
                        if let Some(problem) = texts.problem(&json!({}), &mime_type, item.texts(), name) {
                            errors.add(at, problem);
                        }
                    }
                    Some(_) => {}
                    None => {
                        errors.add(at, lang::get!("The file's upload is gone. Upload it again."));
                    }
                },
                MediaItem::Existing(media) => {
                    let uuid = uuid::Uuid::parse_str(&media.existing).ok();
                    let source = uuid.and_then(|uuid| sources.get(&uuid));
                    if uuid.is_some_and(|uuid| !chosen.insert(uuid)) {
                        errors.add(at, lang::get!("The file is chosen twice."));
                    } else if let Some(problem) = self.refusal(source).or_else(|| text_problem(&texts, source?, item)) {
                        errors.add(at, problem);
                    }
                }
            }
        }
        if errors.is_empty() { Ok(()) } else { Err(errors.into()) }
    }

    // The links that `load` gives are signed again on each read, so a save from the edit page compares the media alone.
    fn version(&self, items: &Vec<MediaItem>) -> Value {
        items
            .iter()
            .map(|item| {
                let file = match item {
                    MediaItem::Kept(media) => json!({ "uuid": media.uuid }),
                    MediaItem::New(media) => json!({ "upload": media.upload }),
                    MediaItem::Existing(media) => json!({ "existing": media.existing }),
                };
                let Sent { properties, decorative } = item.texts();
                json!([file, item.name(), item.crop(), properties, decorative])
            })
            .collect()
    }

    async fn save(&self, record: &M, items: Vec<MediaItem>, save: &Save<'_>) -> laravel::Result<Option<Change>> {
        let field = save.field();
        let library = self.library().await?;
        let owner = ModelRef::from_model(record)?;
        let existing = library.get_media(&owner, self.name()).await?;
        // Checked again, since another save may change the record's media after `check`.
        let kept = kept_media(field, &items, &existing)?;
        // Before the deletions, since a chosen file may be one that this save takes out of the collection.
        let sources = self.sources(&items).await?;
        let texts = self.texts().await?;
        let mut before: BTreeMap<uuid::Uuid, String> = BTreeMap::new();
        let mut after = Vec::with_capacity(items.len());
        let mut changed = false;
        // Deleted first, so that Spatie's own limit of the collection never takes a media that the value keeps.
        for media in existing.iter().filter(|media| !kept.contains_key(&media.uuid)) {
            library.delete_media(media.id).await?;
            changed = true;
        }
        for (place, item) in items.iter().enumerate() {
            let order = i64::try_from(place)? + 1;
            match item {
                MediaItem::Kept(_) => {
                    let old = &kept[&parse(item)?];
                    let mut media = old.clone();
                    if !texts.is_empty() {
                        media.custom_properties = texts.apply(&old.custom_properties, &old.mime_type, item.texts());
                    }
                    if arrange(&mut media, item, order) || media.custom_properties != old.custom_properties {
                        library.save(&mut media).await?;
                        changed = true;
                    }
                    before.insert(old.uuid, logged(old, &media, &texts));
                    after.push(logged(&media, old, &texts));
                    continue;
                }
                MediaItem::New(new) => {
                    let upload = save.upload(&new.upload).await?;
                    let media = self
                        .add(&library, &owner, &upload, new, order, &format!("{field}.{place}"))
                        .await?;
                    save.on_rollback(remove(media));
                    changed = true;
                }
                MediaItem::Existing(chosen) => {
                    let source = uuid::Uuid::parse_str(&chosen.existing)
                        .ok()
                        .and_then(|uuid| sources.get(&uuid));
                    let media = self
                        .copy(&library, &owner, source, chosen, order, &format!("{field}.{place}"))
                        .await?;
                    save.on_rollback(remove(media));
                    changed = true;
                }
            }
            after.push(item.name().to_owned());
        }
        if !changed {
            return Ok(None);
        }
        let before: Vec<String> = existing
            .iter()
            .map(|media| before.remove(&media.uuid).unwrap_or_else(|| media.name.clone()))
            .collect();
        Change::new(before, after).map(Some)
    }

    fn problems(&self) -> Vec<String> {
        MediaProperty::problems(&self.properties)
    }

    const SEARCHES: bool = true;

    async fn search(&self, search: &str, _read: &Read) -> laravel::Result<Vec<RelatedOption>> {
        self.found(search).await
    }

    async fn labels(&self, keys: &[String], _read: &Read) -> laravel::Result<Vec<RelatedOption>> {
        self.named(keys).await
    }

    async fn replicate(&self, source: &M, copy: &M, save: &Save<'_>) -> laravel::Result<()> {
        let library = self.library().await?;
        let (from, to) = (ModelRef::from_model(source)?, ModelRef::from_model(copy)?);
        for media in library.get_media(&from, self.name()).await? {
            let copied = library.copy_to(media.id, &to, self.name(), None).await?;
            save.on_rollback(remove(copied));
        }
        Ok(())
    }
}

impl<M: Model> MediaCollection<M> {
    /// `record`'s media in the collection by their UUIDs, none on a create, read only when `items` keep a media.
    async fn owned(&self, record: Option<&M>, items: &[MediaItem]) -> laravel::Result<HashMap<uuid::Uuid, Media>> {
        let Some(record) = record else {
            return Ok(HashMap::new());
        };
        if !items.iter().any(|item| matches!(item, MediaItem::Kept(_))) {
            return Ok(HashMap::new());
        }
        let library = self.library().await?;
        let media = library.get_media(&ModelRef::from_model(record)?, self.name()).await?;
        Ok(media.into_iter().map(|media| (media.uuid, media)).collect())
    }

    /// Adds `upload` to the collection as Spatie stores a stream, with its name, its place, its crop and its texts, and
    /// names a file that the collection refuses at `at`.
    async fn add(
        &self,
        library: &MediaLibrary,
        owner: &ModelRef,
        upload: &Upload,
        new: &NewMedia,
        order: i64,
        at: &str,
    ) -> laravel::Result<Media> {
        let maximum = library.config.max_file_size;
        let Some(file) = spool(upload, maximum).await? else {
            return Err(InvalidInput::new().with(at, too_large()).into());
        };
        let mut adder = match library.add_media_from_stream(owner, upload.name(), file) {
            Ok(adder) => adder.using_name(new.name.trim()).set_order(order),
            Err(error) => return Err(refused(at, error)),
        };
        if let Some(crop) = new.crop {
            adder = adder.with_manipulations(EVERY_CONVERSION, vec![crop.manipulation()]);
        }
        let texts = self.texts().await?;
        if !texts.is_empty() {
            let sent = Sent {
                properties: new.properties.as_ref(),
                decorative: new.decorative,
            };
            adder = adder.with_custom_properties(texts.apply(&json!({}), &mime_type(upload).await?, sent));
        }
        adder
            .to_media_collection(self.name(), None)
            .await
            .map_err(|error| refused(at, error))
    }
}

/// The problem of an item that no record has: a blank or long name, or an empty crop.
fn item_problem(item: &MediaItem) -> Option<String> {
    let name = item.name().trim();
    if name.is_empty() {
        return Some(lang::get!("Give the media a name."));
    }
    if name.chars().count() > LONGEST_NAME {
        return Some(lang::get!(
            "The media's name is longer than :count characters.",
            count = LONGEST_NAME
        ));
    }
    if item.crop().is_some_and(|crop| crop.width == 0 || crop.height == 0) {
        return Some(lang::get!("The crop has no width or no height."));
    }
    None
}

fn text_problem(texts: &Texts, media: &Media, item: &MediaItem) -> Option<String> {
    texts.problem(
        &media.custom_properties,
        &media.mime_type,
        item.texts(),
        item.name().trim(),
    )
}

/// The MIME type of an upload, whose file has the extension of its contents.
async fn mime_type(upload: &Upload) -> laravel::Result<String> {
    Ok(upload.read().await?.metadata.content_type.unwrap_or_default())
}

/// `media` in the activity log, with its texts and its crop that `other` doesn't have.
fn logged(media: &Media, other: &Media, texts: &Texts) -> String {
    let mut changes = texts.changed(&media.custom_properties, &other.custom_properties, &media.mime_type);
    let crop = Crop::of(media);
    if let Some(Crop { x, y, width, height }) = crop
        && crop != Crop::of(other)
    {
        changes.push(format!("{}: {width} × {height}, {x}, {y}", lang::get!("Cropped")));
    }
    if changes.is_empty() {
        media.name.clone()
    } else {
        format!("{} ({})", media.name, changes.join("; "))
    }
}

fn parse(item: &MediaItem) -> laravel::Result<uuid::Uuid> {
    match item {
        MediaItem::Kept(media) => Ok(uuid::Uuid::parse_str(&media.uuid)?),
        _ => Err(laravel::Error::msg("a new file has no UUID")),
    }
}

/// The record's media that `items` keeps, by UUID, or the field's errors at the places of those that aren't the
/// record's.
fn kept_media(field: &str, items: &[MediaItem], existing: &[Media]) -> laravel::Result<BTreeMap<uuid::Uuid, Media>> {
    let mut kept = BTreeMap::new();
    let mut errors = InvalidInput::new();
    for (place, item) in items.iter().enumerate() {
        let MediaItem::Kept(media) = item else {
            continue;
        };
        let found = uuid::Uuid::parse_str(&media.uuid)
            .ok()
            .and_then(|uuid| existing.iter().find(|media| media.uuid == uuid));
        match found {
            Some(media) if kept.insert(media.uuid, media.clone()).is_none() => {}
            _ => {
                errors.add(
                    format!("{field}.{place}"),
                    lang::get!("The media isn't one of this record's collection."),
                );
            }
        }
    }
    if errors.is_empty() {
        Ok(kept)
    } else {
        Err(errors.into())
    }
}

/// Gives `media` the place, the name and the crop that `item` holds, and says whether any changed.
fn arrange(media: &mut Media, item: &MediaItem, order: i64) -> bool {
    let mut changed = false;
    if media.order_column != order {
        media.order_column = order;
        changed = true;
    }
    let name = item.name().trim();
    if media.name != name {
        name.clone_into(&mut media.name);
        changed = true;
    }
    if Crop::of(media) != item.crop() {
        set_crop(&mut media.manipulations, item.crop());
        changed = true;
    }
    changed
}

/// Puts `crop` in the place of the one that `manipulations` hold, or takes that one out.
pub(crate) fn set_crop(manipulations: &mut BTreeMap<String, Vec<Manipulation>>, crop: Option<Crop>) {
    let every = manipulations.entry(EVERY_CONVERSION.to_owned()).or_default();
    every.retain(|manipulation| !matches!(manipulation, Manipulation::Crop { .. }));
    every.extend(crop.map(Crop::manipulation));
    if every.is_empty() {
        manipulations.remove(EVERY_CONVERSION);
    }
}

/// The upload's contents in a temporary file of their own, read from its stream a chunk at a time, which Spatie reads
/// as a `std::io::Read` without a runtime of its own. None when it holds more than `maximum` bytes.
async fn spool(upload: &Upload, maximum: u64) -> laravel::Result<Option<File>> {
    let mut contents = upload.read().await?.stream;
    let mut file = tempfile::tempfile()?;
    let mut writer = tokio::fs::File::from_std(file.try_clone()?);
    let mut size = 0u64;
    while let Some(chunk) = contents.try_next().await? {
        size = size.saturating_add(u64::try_from(chunk.len())?);
        if size > maximum {
            return Ok(None);
        }
        writer.write_all(&chunk).await?;
    }
    writer.flush().await?;
    drop(writer);
    file.seek(SeekFrom::Start(0))?;
    Ok(Some(file))
}

/// The field's error at `at` for a file that Spatie refuses, or the error itself for any other failure.
pub(crate) fn refused(at: &str, error: Error) -> laravel::Error {
    let message = match error {
        Error::Rejected(_) => lang::get!("The collection doesn't take this type of file."),
        Error::TooBig { .. } => too_large(),
        Error::Invalid(_) => lang::get!("The file's name isn't one that the collection takes."),
        other => return other.into(),
    };
    InvalidInput::new().with(at, message).into()
}

pub(crate) fn too_large() -> String {
    lang::get!("The file is larger than the media library takes.")
}

/// What a rolled-back save leaves on the disks: the file that Spatie wrote before the row that names it.
async fn remove(media: Media) {
    if let Err(error) = ExactFileRemover.remove(&media).await {
        tracing::warn!(%error, path = %media.original_path, "halogen-media-library: a rolled-back media's file stays");
    }
}
