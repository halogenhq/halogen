use halogen::action::{Actions, BulkActions, DeleteAction};
use halogen::form::{Form, TextInput};
use halogen::store::{Capability, RecordStore};
use halogen::table::{
    FilterValue, ImageColumn, SelectFilter, SortDirection, SourcePage, SourceQuery, Table, TableSource, TextColumn,
};
use halogen::{Action, ActionDefinition, ActionResult, HasColor, HasOptions, Icon};
use laravel::auth::Access;
use laravel::container::Inject;
use laravel::db::{self, Condition, Json};
use laravel::http::Download;
use laravel::lang;
use laravel::model::Column;
use laravel::queue::{Queueable, job};
use laravel::rate_limit::Limit;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use spatie_medialibrary::{Error, Media, MediaLibrary, MediaRecord, ModelKey};
use std::collections::BTreeMap;
use std::marker::PhantomData;

use crate::links::Links;
use crate::{MediaLibraryPlugin, MediaPolicy, MediaUser, Placement};

/// What a media's MIME type says that it is.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, laravel::Enum, HasOptions, halogen::HasLabel, HasColor,
)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    #[color(Success)]
    #[label("Image")]
    Image,
    #[color(Info)]
    #[label("Video")]
    Video,
    #[color(Warning)]
    #[label("Audio")]
    Audio,
    #[color(Primary)]
    #[label("Document")]
    Document,
    #[color(Gray)]
    #[label("Other")]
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
    /// The owner's title for a user who may view it, or else its morph name.
    pub owner: String,
    /// What kind of record the owner is, or its key for a user who may not view it.
    pub owner_detail: String,
    /// The owner's page, for a user who may open it.
    pub owner_url: Option<String>,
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
        let preview = links.preview(&media, preview).await?;
        let owner_id = match media.owner.id {
            ModelKey::Integer(id) => id.to_string(),
            ModelKey::String(id) => id,
        };
        Ok(Self {
            preview,
            id: media.id,
            kind: MediaKind::of(&media.mime_type),
            size: i64::try_from(media.size)?,
            conversions: Json(media.generated_conversions.keys().cloned().collect()),
            created_at: Timestamp::from_second(i64::try_from(media.created_at)?)?,
            owner: media.owner.kind.clone(),
            owner_detail: owner_id.clone(),
            owner_url: None,
            owner_type: media.owner.kind,
            owner_id,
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
    async fn rows<U: MediaUser>(media: Vec<Media>, user: &U) -> laravel::Result<Vec<MediaFile>> {
        let library = laravel::resolve::<MediaLibrary>().await?;
        let plugin = halogen::plugin::<MediaLibraryPlugin>().await?;
        let links = Links::new(&library, None);
        let mut rows = Vec::with_capacity(media.len());
        let mut owners: BTreeMap<String, Vec<(usize, Value)>> = BTreeMap::new();
        for (at, one) in media.into_iter().enumerate() {
            let key = match &one.owner.id {
                ModelKey::Integer(id) => Value::from(*id),
                ModelKey::String(id) => Value::from(id.as_str()),
            };
            owners.entry(one.owner.kind.clone()).or_default().push((at, key));
            rows.push(MediaFile::of(one, &links, plugin.page_preview()).await?);
        }
        for (kind, owned) in owners {
            let (rows_of, keys): (Vec<usize>, Vec<Value>) = owned.into_iter().unzip();
            for (at, link) in rows_of
                .into_iter()
                .zip(halogen::record_links(user, &kind, &keys).await?)
            {
                if let Some(link) = link {
                    rows[at].owner = link.title;
                    rows[at].owner_detail = link.model_label;
                    rows[at].owner_url = link.url;
                }
            }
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

    async fn records(&self, query: &SourceQuery, user: &U) -> laravel::Result<SourcePage<MediaFile>> {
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
            rows: Self::rows(page.into_items().into_iter().map(|record| record.data).collect(), user).await?,
            total: Some(total),
        })
    }
}

impl<U: MediaUser> RecordStore<U> for MediaFiles {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete, Capability::Exists];

    async fn find(&self, key: &str, user: &U) -> laravel::Result<Option<MediaFile>> {
        let media = Self::find(key).await?;
        Ok(Self::rows(media.into_iter().collect(), user).await?.pop())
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
    model_label = "media",
    plural_model_label = "media",
    navigation_label = "Media",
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
                    .label("Name")
                    .description(MediaFile::file_name)
                    .searchable()
                    .sortable(),
                TextColumn::new(MediaFile::owner)
                    .label("Owner")
                    .description_with(|file: &MediaFile| file.owner_detail.clone())
                    .url_with(|file: &MediaFile| file.owner_url.clone()),
                TextColumn::new(MediaFile::collection).label("Collection").badge(),
                TextColumn::new(MediaFile::kind)
                    .label("Type")
                    .badge()
                    .labels(MediaKind::options())
                    .colors(MediaKind::colors()),
                TextColumn::new(MediaFile::size)
                    .label("Size")
                    .divide_by(1000)
                    .numeric(1)
                    .suffix(" kB"),
                TextColumn::new(MediaFile::conversions)
                    .label("Conversions")
                    .badge()
                    .placeholder("None")
                    .toggleable_hidden_by_default(),
                TextColumn::new(MediaFile::created_at).label("Added").since(),
            ))
            .filters((
                SelectFilter::new(MediaFile::owner_type)
                    .label("Owner")
                    .options_with(|_user: U| distinct(MediaRecord::owner_kind)),
                SelectFilter::new(MediaFile::collection)
                    .label("Collection")
                    .options_with(|_user: U| distinct(MediaRecord::collection_name)),
                SelectFilter::new(MediaFile::kind).label("Type").enum_options(),
            ))
            .default_sort(MediaFile::id, SortDirection::Desc)
            .empty_state_heading("No media")
            .empty_state_description("The media that a record's form uploads show here.")
            .empty_state_icon(Icon::Images)
            .paginated([25, 50, 100])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<DownloadMedia<U>>()
            .add::<RenameMedia<U>>()
            .add::<RegenerateConversions<U>>()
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
pub struct DownloadMedia<U>(PhantomData<fn() -> U>);

impl<U: MediaUser> Action for DownloadMedia<U> {
    type Model = MediaFile;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<MediaFile, ()>) -> ActionDefinition<MediaFile, ()> {
        definition.label("Download").icon(Icon::Download).downloads()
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
pub struct RenameMedia<U>(PhantomData<fn() -> U>);

impl<U: MediaUser> Action for RenameMedia<U> {
    type Model = MediaFile;
    type User = U;
    type Input = RenameInput;

    fn definition(definition: ActionDefinition<MediaFile, RenameInput>) -> ActionDefinition<MediaFile, RenameInput> {
        definition
            .label("Rename")
            .icon(Icon::Pencil)
            .schema((TextInput::new(RenameInput::name)
                .label("Name")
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
        Ok(ActionResult::success(lang::get!("The media is renamed.")))
    }
}

/// Generates a media's conversions again on Spatie's queue, from the definitions that the worker's library has.
#[derive(Action)]
pub struct RegenerateConversions<U>(PhantomData<fn() -> U>);

impl<U: MediaUser> Action for RegenerateConversions<U> {
    type Model = MediaFile;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<MediaFile, ()>) -> ActionDefinition<MediaFile, ()> {
        definition
            .label("Regenerate conversions")
            .icon(Icon::RefreshCw)
            .requires_confirmation()
            .modal_description("A worker of the media queue generates the media's conversions again.")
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
        Ok(ActionResult::success(lang::get!("The conversions are on their way.")))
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
