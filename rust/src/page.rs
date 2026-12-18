use halogen::action::{Actions, BulkActions, DeleteAction};
use halogen::form::{Form, TextInput};
use halogen::i18n::Catalog;
use halogen::store::{Capability, RecordStore};
use halogen::table::{
    FilterValue, ImageColumn, SelectFilter, SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn,
};
use halogen::{Action, ActionDefinition, ActionResult, HasColor, HasOptions, Icon};
use laravel::auth::Access;
use laravel::container::Inject;
use laravel::db::{self, Condition, Json};
use laravel::http::Download;
use laravel::model::Column;
use laravel::queue::{Queueable, job};
use laravel::rate_limit::Limit;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use spatie_medialibrary::{Error, Media, MediaLibrary, MediaRecord, ModelKey};

use crate::links::Links;
use crate::text::MediaLibraryText;
use crate::{MediaLibraryPlugin, MediaPolicy, MediaUser, Placement};

/// What a media's MIME type says that it is.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, halogen::HasLabel, HasColor,
)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    #[color(Success)]
    #[label(MediaLibraryText::KindImage)]
    Image,
    #[color(Info)]
    #[label(MediaLibraryText::KindVideo)]
    Video,
    #[color(Warning)]
    #[label(MediaLibraryText::KindAudio)]
    Audio,
    #[color(Primary)]
    #[label(MediaLibraryText::KindDocument)]
    Document,
    #[color(Gray)]
    #[label(MediaLibraryText::KindOther)]
    Other,
}

// The prefixes of the documents' MIME types, office files included.
const DOCUMENTS: [&str; 5] = [
    "application/pdf",
    "text/",
    "application/msword",
    "application/vnd.",
    "application/rtf",
];

impl MediaKind {
    fn of(mime_type: &str) -> Self {
        if mime_type.starts_with("image/") {
            Self::Image
        } else if mime_type.starts_with("video/") {
            Self::Video
        } else if mime_type.starts_with("audio/") {
            Self::Audio
        } else if DOCUMENTS.iter().any(|prefix| mime_type.starts_with(prefix)) {
            Self::Document
        } else {
            Self::Other
        }
    }

    fn condition(self) -> Condition {
        let mime_type = || MediaRecord::data.path("mime_type");
        let documents = || db::any(DOCUMENTS.map(|prefix| mime_type().starts_with(prefix)));
        match self {
            Self::Image => mime_type().starts_with("image/"),
            Self::Video => mime_type().starts_with("video/"),
            Self::Audio => mime_type().starts_with("audio/"),
            Self::Document => documents(),
            Self::Other => !db::any([
                mime_type().starts_with("image/"),
                mime_type().starts_with("video/"),
                mime_type().starts_with("audio/"),
                documents(),
            ]),
        }
    }
}

/// A media of any collection of any record, as the Media page lists it.
#[derive(halogen::Row, Serialize, Clone, Debug)]
pub struct MediaFile {
    #[row(key)]
    pub id: i64,
    pub name: String,
    pub file_name: String,
    /// The morph name of the record that owns it, such as `meetup`.
    pub owner_type: String,
    pub owner_id: String,
    pub collection: String,
    pub mime_type: String,
    pub kind: MediaKind,
    /// In bytes.
    pub size: i64,
    /// The names of the conversions that it has.
    pub conversions: Json<Vec<String>>,
    /// Its preview, as [`MediaLibraryPlugin::preview`] names it.
    pub preview: Option<String>,
    pub created_at: Timestamp,
}

impl MediaFile {
    async fn of(media: Media, links: &Links<'_>, preview: Option<&str>) -> laravel::Result<Self> {
        Ok(Self {
            preview: links.preview(&media, preview).await?,
            id: media.id,
            kind: MediaKind::of(&media.mime_type),
            size: i64::try_from(media.size)?,
            conversions: Json(media.generated_conversions.keys().cloned().collect()),
            created_at: Timestamp::from_second(i64::try_from(media.created_at)?)?,
            owner_type: media.owner.kind,
            owner_id: match media.owner.id {
                ModelKey::Integer(id) => id.to_string(),
                ModelKey::String(id) => id,
            },
            collection: media.collection_name,
            mime_type: media.mime_type,
            file_name: media.file_name,
            name: media.name,
        })
    }
}

/// The media of every collection, which Spatie's `media` table holds in its own layout. An application that keeps its
/// media in a model of its own, or in the PHP package's table, has none of them listed.
pub struct MediaFiles;

impl MediaFiles {
    async fn rows(records: Vec<MediaRecord>) -> laravel::Result<Vec<MediaFile>> {
        let library = laravel::resolve::<MediaLibrary>().await?;
        let plugin = halogen::plugin::<MediaLibraryPlugin>().await?;
        let links = Links::new(&library, None);
        let mut rows = Vec::with_capacity(records.len());
        for record in records {
            rows.push(MediaFile::of(record.data, &links, plugin.page_preview()).await?);
        }
        Ok(rows)
    }

    async fn find(key: &str) -> laravel::Result<Option<Media>> {
        let Ok(id) = key.parse() else {
            return Ok(None);
        };
        let library = laravel::resolve::<MediaLibrary>().await?;
        match library.find(id).await {
            Ok(media) => Ok(Some(media)),
            Err(Error::NotFound(_)) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}

impl<U: MediaUser> TableSource<U> for MediaFiles {
    type Row = MediaFile;

    const SORTABLE: &'static [&'static str] = &["id", "name"];
    const SEARCHABLE: bool = true;
    const FILTERABLE: &'static [&'static str] = &["owner_type", "collection", "kind"];

    async fn records(&self, query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<MediaFile>> {
        let mut records = MediaRecord::query();
        if let Some(search) = &query.search {
            records = records.filter(db::any([
                MediaRecord::data.path("name").contains(search),
                MediaRecord::data.path("file_name").contains(search),
            ]));
        }
        if let Some(owner) = query.filters.get("owner_type").and_then(FilterValue::as_str) {
            records = records.filter(MediaRecord::owner_kind.eq(owner));
        }
        if let Some(collection) = query.filters.get("collection").and_then(FilterValue::as_str) {
            records = records.filter(MediaRecord::collection_name.eq(collection));
        }
        let kind = query.filters.get("kind").and_then(FilterValue::as_str);
        if let Some(kind) = kind.and_then(|kind| serde_json::from_value::<MediaKind>(kind.into()).ok()) {
            records = records.filter(kind.condition());
        }
        for &(field, direction) in &query.sort {
            let order = match (field, direction) {
                ("name", SortDirection::Asc) => MediaRecord::data.path("name").asc(),
                ("name", SortDirection::Desc) => MediaRecord::data.path("name").desc(),
                (_, SortDirection::Asc) => MediaRecord::id.asc(),
                (_, SortDirection::Desc) => MediaRecord::id.desc(),
            };
            records = records.order_by(order);
        }
        let page = records.paginate(query.per_page).page(query.page).await?;
        let total = page.total();
        Ok(SourcePage {
            rows: Self::rows(page.into_items()).await?,
            total: Some(total),
        })
    }
}

impl<U: MediaUser> RecordStore<U> for MediaFiles {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete, Capability::Exists];

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<MediaFile>> {
        let Some(media) = Self::find(key).await? else {
            return Ok(None);
        };
        let library = laravel::resolve::<MediaLibrary>().await?;
        let plugin = halogen::plugin::<MediaLibraryPlugin>().await?;
        let links = Links::new(&library, None);
        Ok(Some(MediaFile::of(media, &links, plugin.page_preview()).await?))
    }

    // Whoever may list the media finds every one, so one that `find` doesn't give is deleted.
    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        Ok(Self::find(key).await?.is_some())
    }

    // Spatie deletes the row at once, and queues the removal of its files.
    async fn delete(&self, key: &str, _user: &U) -> laravel::Result<()> {
        let Some(media) = Self::find(key).await? else {
            return Err(laravel::abort(404));
        };
        let library = laravel::resolve::<MediaLibrary>().await?;
        Ok(library.delete_media(media.id).await?)
    }
}

#[halogen::resource(
    store = MediaFiles,
    policy = MediaPolicy,
    configuration = Placement,
    model_label = MediaLibraryText::ModelLabel,
    plural_model_label = MediaLibraryText::PluralModelLabel,
    navigation_label = MediaLibraryText::NavigationLabel,
    record_title_attribute = MediaFile::name,
    navigation_icon = Icon::Images,
    without_create_page,
    without_edit_page,
    without_view_page
)]
impl<U: MediaUser> halogen::StoreHooks for MediaResource<U> {
    fn form(form: Form<MediaFile>) -> Form<MediaFile> {
        form
    }

    fn table(table: Table<MediaFile>) -> Table<MediaFile> {
        table
            .columns((
                ImageColumn::new(MediaFile::preview)
                    .decorative()
                    .square()
                    .image_size(40),
                TextColumn::new(MediaFile::name)
                    .label(MediaLibraryText::Name)
                    .description(MediaFile::file_name)
                    .searchable()
                    .sortable(),
                TextColumn::new(MediaFile::owner_type)
                    .label(MediaLibraryText::Owner)
                    .description(MediaFile::owner_id),
                TextColumn::new(MediaFile::collection)
                    .label(MediaLibraryText::Collection)
                    .badge(),
                TextColumn::new(MediaFile::kind)
                    .label(MediaLibraryText::Type)
                    .badge()
                    .labels(MediaKind::options())
                    .colors(MediaKind::colors()),
                TextColumn::new(MediaFile::size)
                    .label(MediaLibraryText::Size)
                    .divide_by(1024)
                    .numeric(0)
                    .suffix(MediaLibraryText::Kilobytes),
                TextColumn::new(MediaFile::conversions)
                    .label(MediaLibraryText::Conversions)
                    .badge()
                    .placeholder(MediaLibraryText::NoConversions),
                TextColumn::new(MediaFile::created_at)
                    .label(MediaLibraryText::Added)
                    .since(),
            ))
            .filters((
                SelectFilter::new(MediaFile::owner_type)
                    .label(MediaLibraryText::Owner)
                    .options_with(|_user: U| distinct(MediaRecord::owner_kind)),
                SelectFilter::new(MediaFile::collection)
                    .label(MediaLibraryText::Collection)
                    .options_with(|_user: U| distinct(MediaRecord::collection_name)),
                SelectFilter::new(MediaFile::kind)
                    .label(MediaLibraryText::Type)
                    .enum_options(),
            ))
            .default_sort(MediaFile::id, SortDirection::Desc)
            .empty_state_heading(MediaLibraryText::EmptyHeading)
            .empty_state_description(MediaLibraryText::EmptyDescription)
            .empty_state_icon(Icon::Images)
            .paginated([25, 50, 100])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<DownloadMedia>()
            .add::<RenameMedia>()
            .add::<RegenerateConversions>()
            .add::<DeleteAction>()
    }

    // A media belongs to its record's form, whose collection may need it, so the page deletes one at a time.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
    }
}

/// The values of `column` that Spatie's table holds, each as its own label, read with one query.
async fn distinct(column: Column<MediaRecord, String>) -> laravel::Result<Vec<(String, String)>> {
    let values: Vec<String> = MediaRecord::query()
        .select_column(column)
        .distinct()
        .order_by(column.asc())
        .pluck(column)
        .await?;
    Ok(values.into_iter().map(|value| (value.clone(), value)).collect())
}

async fn media_of(file: &MediaFile) -> laravel::Result<(Inject<MediaLibrary>, Media)> {
    let library = laravel::resolve::<MediaLibrary>().await?;
    let media = library.find(file.id).await?;
    Ok((library, media))
}

/// Streams a media's original from its disk.
#[derive(Action)]
pub struct DownloadMedia;

impl<U: MediaUser> Action<MediaResource<U>> for DownloadMedia {
    type Input = ();

    fn definition(definition: ActionDefinition<MediaFile, ()>) -> ActionDefinition<MediaFile, ()> {
        definition
            .label(MediaLibraryText::Download)
            .icon(Icon::Download)
            .downloads()
    }

    async fn authorize(user: &U, file: &MediaFile) -> laravel::Result<Access> {
        Ok(MediaPolicy::view(user, file))
    }

    async fn handle(file: &mut MediaFile, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        let (library, media) = media_of(file).await?;
        let original = library.stream(&media, "").await?;
        let download = Download::try_stream(media.file_name, original.stream).content_type(media.mime_type);
        Ok(ActionResult::download(download))
    }
}

/// The name that [`RenameMedia`] gives a media.
#[derive(halogen::Input, Serialize, Deserialize, Clone, Debug)]
pub struct RenameInput {
    pub name: String,
}

/// Renames a media, which keeps its file's name.
#[derive(Action)]
pub struct RenameMedia;

impl<U: MediaUser> Action<MediaResource<U>> for RenameMedia {
    type Input = RenameInput;

    fn definition(definition: ActionDefinition<MediaFile, RenameInput>) -> ActionDefinition<MediaFile, RenameInput> {
        definition
            .label(MediaLibraryText::RenameMedia)
            .icon(Icon::Pencil)
            .schema((TextInput::new(RenameInput::name)
                .label(MediaLibraryText::Name)
                .required()
                .max_length(255),))
            .fill_with(|file: &MediaFile, _user: &U| RenameInput {
                name: file.name.clone(),
            })
    }

    async fn authorize(user: &U, _file: &MediaFile) -> laravel::Result<Access> {
        Ok(MediaPolicy::manage(user))
    }

    async fn handle(file: &mut MediaFile, _user: &U, input: RenameInput) -> laravel::Result<ActionResult> {
        let (library, mut media) = media_of(file).await?;
        input.name.trim().clone_into(&mut media.name);
        library.save(&mut media).await?;
        file.name = media.name;
        Ok(ActionResult::success(MediaLibraryText::Renamed.message()))
    }
}

/// Generates a media's conversions again on Spatie's queue, from the definitions that the worker's library has.
#[derive(Action)]
pub struct RegenerateConversions;

impl<U: MediaUser> Action<MediaResource<U>> for RegenerateConversions {
    type Input = ();

    fn definition(definition: ActionDefinition<MediaFile, ()>) -> ActionDefinition<MediaFile, ()> {
        definition
            .label(MediaLibraryText::Regenerate)
            .icon(Icon::RefreshCw)
            .requires_confirmation()
            .modal_description(MediaLibraryText::RegenerateDescription)
            // The same definitions give the same conversions, so three runs an hour leave room to retry a failed one.
            .rate_limit(Limit::per_hour(3))
    }

    async fn authorize(user: &U, _file: &MediaFile) -> laravel::Result<Access> {
        Ok(MediaPolicy::manage(user))
    }

    async fn handle(file: &mut MediaFile, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        let library = laravel::resolve::<MediaLibrary>().await?;
        let mut job =
            laravel::queue::dispatch(RegenerateMedia { media_id: file.id }).on_queue(&library.config.queue_name);
        if let Some(connection) = &library.config.queue_connection {
            job = job.on_connection(connection);
        }
        job.await?;
        Ok(ActionResult::success(MediaLibraryText::Regenerating.message()))
    }
}

/// Generates a media's conversions again, with Spatie's `regenerate`.
#[derive(Debug, Clone, Queueable)]
pub struct RegenerateMedia {
    pub media_id: i64,
}

#[job(name = "halogen-media-library.regenerate", tries = 3)]
impl RegenerateMedia {
    async fn handle(self, library: Inject<MediaLibrary>) -> laravel::Result<()> {
        match library.regenerate(self.media_id, &[], false).await {
            Ok(_) | Err(Error::NotFound(_)) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mime_type_tells_the_kind() {
        assert_eq!(MediaKind::of("image/webp"), MediaKind::Image);
        assert_eq!(MediaKind::of("video/mp4"), MediaKind::Video);
        assert_eq!(MediaKind::of("audio/mpeg"), MediaKind::Audio);
        assert_eq!(MediaKind::of("application/pdf"), MediaKind::Document);
        assert_eq!(
            MediaKind::of("application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
            MediaKind::Document
        );
        assert_eq!(MediaKind::of("application/zip"), MediaKind::Other);
    }
}
