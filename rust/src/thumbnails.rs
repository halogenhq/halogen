use halogen::custom::{CustomColumn, CustomEntry, HostColumn, HostEntry};
use halogen::form::{Change, Read, RelatedValue, Save};
use halogen::table::Loaded;
use laravel::model::Model;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use spatie_medialibrary::ModelRef;

use crate::links::Links;
use crate::{MediaCollection, MediaItem};

/// A record's media of one collection as thumbnails, a custom element of the plugin's module, in a list's column or on
/// a View page.
pub struct MediaThumbnails;

/// What `MediaThumbnails` receives as `props`, which `resources/js/halogen/media-thumbnails.schema.json` describes:
/// nothing of its own.
#[derive(Clone, Debug, Default, Serialize)]
pub struct MediaThumbnailsProps {}

/// A thumbnail of a list's column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Thumbnail {
    /// The collection's preview conversion once it exists, else the original for an image that the browser draws,
    /// else none, for a file's icon.
    pub url: Option<String>,
    /// The media's name, the thumbnail's alternative text.
    pub name: String,
}

impl CustomColumn for MediaThumbnails {
    const COMPONENT: &'static str = "MediaThumbnails";
    type Props = MediaThumbnailsProps;
    type Value = Vec<Thumbnail>;
}

// The entry shows the value that the record's `MediaUpload` field loads, whose kept media carry their `url` and `name`.
impl CustomEntry for MediaThumbnails {
    const COMPONENT: &'static str = "MediaThumbnails";
    type Props = MediaThumbnailsProps;
    type Value = Vec<MediaItem>;
}

impl MediaThumbnails {
    /// The View page's thumbnails of the media that the form's `MediaUpload` field `field` keeps, which the page loads
    /// through the field, for a user who sees the field.
    #[track_caller]
    pub fn entry<M: Model>(field: &'static str) -> HostEntry<M> {
        <Self as CustomEntry>::related::<MediaCollection<M>, M>(field, MediaThumbnailsProps {})
    }

    /// A list's column of `thumbnails`, which reads a page's records with one query, under `name`, which also gives the
    /// default label. It is lazy, as Halogen's related columns are, so give it the field's `visible_for`.
    #[track_caller]
    pub fn column<M: Model>(name: &'static str, thumbnails: Thumbnails<M>) -> HostColumn<M, Vec<Thumbnail>, Loaded> {
        <Self as CustomColumn>::related(name, MediaThumbnailsProps {}, thumbnails)
    }
}

/// The thumbnails of a record's media of one collection, which a list's column reads for a page's records with one
/// query, through Spatie's `get_media_for_owners`.
pub struct Thumbnails<M> {
    collection: MediaCollection<M>,
    limit: Option<usize>,
}

impl<M> Thumbnails<M> {
    /// The thumbnails of `collection`'s media, with its preview conversion.
    pub fn new(collection: MediaCollection<M>) -> Self {
        Self {
            collection,
            limit: None,
        }
    }

    /// Shows a record's first `count` media alone.
    pub fn limit(mut self, count: usize) -> Self {
        self.limit = Some(count);
        self
    }
}

impl<M> std::fmt::Debug for Thumbnails<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Thumbnails")
            .field("collection", &self.collection)
            .field("limit", &self.limit)
            .finish()
    }
}

impl<M: Model> RelatedValue<M> for Thumbnails<M> {
    type Value = Vec<Thumbnail>;

    async fn load(&self, records: &[&M], _read: &Read) -> laravel::Result<Vec<Vec<Thumbnail>>> {
        let library = self.collection.library().await?;
        let owners = records
            .iter()
            .map(|record| ModelRef::from_model(*record))
            .collect::<Result<Vec<_>, _>>()?;
        let found = library.get_media_for_owners(&owners, self.collection.name()).await?;
        let links = Links::new(&library, self.collection.visibility_setting());
        let mut values = Vec::with_capacity(found.len());
        for media in found {
            let shown = media.into_iter().take(self.limit.unwrap_or(usize::MAX));
            let mut thumbnails = Vec::new();
            for media in shown {
                thumbnails.push(Thumbnail {
                    url: links.preview(&media, self.collection.preview.as_deref()).await?,
                    name: media.name,
                });
            }
            values.push(thumbnails);
        }
        Ok(values)
    }

    // A column writes nothing.
    async fn save(&self, _record: &M, _value: Vec<Thumbnail>, _save: &Save<'_>) -> laravel::Result<Option<Change>> {
        Ok(None)
    }
}
