use std::collections::HashMap;

use halogen::form::RelatedOption;
use laravel::db::{self, Condition};
use laravel::lang;
use laravel::model::Model;
use laravel::storage;
use laravel::validation::InvalidInput;
use spatie_medialibrary::{Media, MediaLibrary, MediaRecord, ModelRef};
use uuid::Uuid;

use crate::field::{ExistingMedia, MediaItem, refused, set_crop, too_large};
use crate::links::Links;
use crate::texts::{MediaTextsValue, Sent};
use crate::{MediaCollection, MediaLibraryPlugin};

/// One more than the field's window shows, which then says that there are more.
const MOST_FOUND: u64 = 51;

impl<M: Model> MediaCollection<M> {
    /// Whether the request's user may choose among the files of every record, as on the Media page.
    pub(crate) async fn may_choose(&self) -> laravel::Result<bool> {
        if !self.existing {
            return Ok(false);
        }
        halogen::plugin::<MediaLibraryPlugin>().await?.opens_media_page().await
    }

    /// The newest files whose name or file name contains `search`.
    pub(crate) async fn found(&self, search: &str) -> laravel::Result<Vec<RelatedOption>> {
        self.choices((!search.is_empty()).then(|| {
            db::any([
                MediaRecord::data.path("name").contains(search),
                MediaRecord::data.path("file_name").contains(search),
            ])
        }))
        .await
    }

    /// The files whose media have the UUIDs `keys`.
    pub(crate) async fn named(&self, keys: &[String]) -> laravel::Result<Vec<RelatedOption>> {
        self.choices(Some(is_one_of(keys.iter().map(String::as_str)))).await
    }

    /// The newest files that `condition` keeps, of those that the collection takes, for a user who may choose them.
    async fn choices(&self, condition: Option<Condition>) -> laravel::Result<Vec<RelatedOption>> {
        if !self.may_choose().await? {
            return Ok(Vec::new());
        }
        let mut media = MediaRecord::query();
        if let Some(condition) = condition {
            media = media.filter(condition);
        }
        let types = &self.collection.mime_types;
        if !types.is_empty() {
            media = media.filter(MediaRecord::data.path("mime_type").is_in(types));
        }
        if let Some(kilobytes) = self.max_size {
            media = media.filter(MediaRecord::data.path("size").le(i64::from(kilobytes) * 1024));
        }
        let found = media.order_by(MediaRecord::id.desc()).limit(MOST_FOUND).get().await?;
        let library = self.library().await?;
        // Not the field's own visibility, since these are the files of other collections.
        let links = Links::new(&library, None);
        let texts = self.texts().await?;
        let mut options = Vec::with_capacity(found.len());
        for media in found.into_iter().map(|record| record.data) {
            let mut option = RelatedOption::new(media.uuid.to_string(), &media.name).description(&media.file_name);
            if let Some(preview) = links.preview(&media, self.preview.as_deref()).await? {
                option = option.image(preview);
            }
            if !texts.is_empty() {
                option = option.props(MediaTextsValue::of(&media, &texts))?;
            }
            options.push(option);
        }
        Ok(options)
    }

    /// The media that `items` copy, by their UUIDs, for a user who may choose them.
    pub(crate) async fn sources(&self, items: &[MediaItem]) -> laravel::Result<HashMap<Uuid, Media>> {
        let chosen: Vec<&str> = items
            .iter()
            .filter_map(|item| match item {
                MediaItem::Existing(media) => Some(media.existing.as_str()),
                _ => None,
            })
            .collect();
        if chosen.is_empty() || !self.may_choose().await? {
            return Ok(HashMap::new());
        }
        let found = MediaRecord::query().filter(is_one_of(chosen)).get().await?;
        Ok(found
            .into_iter()
            .map(|record| (record.data.uuid, record.data))
            .collect())
    }

    /// Why the collection doesn't take `source`. One that isn't found reads as one that the user may not choose.
    pub(crate) fn refusal(&self, source: Option<&Media>) -> Option<String> {
        let Some(source) = source else {
            return Some(gone());
        };
        let types = &self.collection.mime_types;
        if !types.is_empty() && !types.contains(&source.mime_type) {
            return Some(lang::get!("The collection doesn't take this type of file."));
        }
        if self.max_size.is_some_and(|size| source.size > u64::from(size) * 1024) {
            return Some(too_large());
        }
        None
    }

    /// Copies `source`'s file to the collection with its custom properties and its crop, unless `item` has its own, and
    /// the texts of `item`, and names one that can't be copied at `at`. Its conversions are the collection's, so Spatie
    /// makes them again.
    pub(crate) async fn copy(
        &self,
        library: &MediaLibrary,
        owner: &ModelRef,
        source: Option<&Media>,
        item: &ExistingMedia,
        order: i64,
        at: &str,
    ) -> laravel::Result<Media> {
        let source = match (source, self.refusal(source)) {
            (Some(source), None) => source,
            (_, problem) => return Err(InvalidInput::new().with(at, problem.unwrap_or_else(gone)).into()),
        };
        // Not the library's own copy, which reads the media again, and this save may have deleted it.
        let adder = match library
            .add_media_from_disk(owner, &source.disk, &source.original_path)
            .await
        {
            Ok(adder) => adder,
            Err(error) => {
                if is_missing(source).await? {
                    return Err(InvalidInput::new().with(at, gone()).into());
                }
                return Err(refused(at, error));
            }
        };
        let mut manipulations = source.manipulations.clone();
        if item.crop.is_some() {
            set_crop(&mut manipulations, item.crop);
        }
        let texts = self.texts().await?;
        let custom_properties = if texts.is_empty() {
            source.custom_properties.clone()
        } else {
            let sent = Sent {
                properties: item.properties.as_ref(),
                decorative: item.decorative,
            };
            texts.apply(&source.custom_properties, &source.mime_type, sent)
        };
        let mut adder = adder
            .preserving_original()
            .using_file_name(&source.file_name)
            .using_name(item.name.trim())
            .set_order(order)
            .with_custom_properties(custom_properties);
        for (conversion, manipulations) in manipulations {
            adder = adder.with_manipulations(conversion, manipulations);
        }
        adder
            .to_media_collection(self.name(), None)
            .await
            .map_err(|error| refused(at, error))
    }
}

fn is_one_of<'a>(uuids: impl IntoIterator<Item = &'a str>) -> Condition {
    let uuids = uuids
        .into_iter()
        .filter_map(|uuid| Uuid::parse_str(uuid).ok())
        .map(|uuid| uuid.to_string());
    MediaRecord::data.path("uuid").is_in(uuids)
}

fn gone() -> String {
    lang::get!("The file is gone, or isn't one that you may choose.")
}

/// Whether `source`'s file isn't on its disk, once reading it failed. Spatie's error doesn't tell. A disk that only the
/// application's own provider knows keeps the error.
async fn is_missing(source: &Media) -> laravel::Result<bool> {
    match storage::disk(&source.disk) {
        Ok(disk) => disk.missing(&source.original_path).await,
        Err(_) => Ok(false),
    }
}
