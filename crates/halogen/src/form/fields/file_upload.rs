use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;

use laravel::http::UploadedFile;
use laravel::storage::{self, Disk};
use laravel::stream::TryStreamExt;
use laravel::time::ToSpan;
use laravel::validation::{InvalidInput, Rule};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::relation::add_invalid_choice;
use super::rich_editor::{self, ContentFormat};
use crate::form::{Field, Form, FormValue, List, field};
use crate::model_column::{FilePath, ModelColumn};
use crate::schema;

/// Where uploads wait on the panel's files disk until a save stores them, as Livewire's `livewire-tmp`.
pub(crate) const TEMPORARY_DIRECTORY: &str = "halogen-tmp";

/// How long an upload waits for a save: a token older than this is stale, and `halogen:prune` deletes
/// its file.
pub(crate) const UPLOAD_LIFETIME_HOURS: i64 = 24;

/// How long the URL of a private file's preview lasts, as Filament's.
const PREVIEW_LIFETIME_MINUTES: i64 = 30;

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

/// What a file field uploads and where its saves store the files: a file upload's value, or the
/// attachments of a rich editor's content.
#[derive(Debug, Clone, Default)]
pub(crate) struct Upload {
    pub(super) storage: FileStorage,
    pub(super) directory: String,
    pub(super) rules: FileRules,
    /// How the rich content whose attachments are the files holds them, for a rich editor.
    pub(super) content: Option<ContentFormat>,
}

impl Upload {
    pub(crate) fn rules(&self) -> &FileRules {
        &self.rules
    }

    /// The paths or tokens of the files that the field's JSON `value` holds, or `None` when it holds
    /// something else.
    fn items(&self, value: &Value) -> Option<Vec<String>> {
        if let Some(format) = self.content {
            return Some(rich_editor::attachment_ids(format, value));
        }
        match value {
            Value::Null => Some(Vec::new()),
            Value::String(item) => Some(vec![item.clone()]),
            Value::Array(items) => items.iter().map(|item| item.as_str().map(str::to_owned)).collect(),
            _ => None,
        }
    }

    /// The paths of the files that a stored record's `value` holds.
    fn paths(&self, value: &Value) -> BTreeSet<String> {
        match self.content {
            Some(format) => rich_editor::attachment_ids(format, value).into_iter().collect(),
            None => paths(value).into_iter().map(str::to_owned).collect(),
        }
    }

    /// Puts in `value` the path that `settled` gives each of its paths and tokens, and for rich
    /// content, the URL that `urls` gives each path.
    fn settle(&self, value: &mut Value, settled: &BTreeMap<String, String>, urls: &BTreeMap<String, String>) {
        if let Some(format) = self.content {
            rich_editor::attach(format, value, |id| {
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

    /// Where a save stores the upload that waits at `temporary`: in the field's directory, under a
    /// random name of its own with the upload's extension. Each save that takes the upload stores its
    /// own copy, so that two saves that take one token, side by side, never share a file, which
    /// replacing one record's file or rolling back the other save would delete.
    fn destination(&self, temporary: &str) -> String {
        let name = temporary.rsplit('/').next().unwrap_or(temporary);
        let name = match name.rsplit_once('.') {
            Some((_, extension)) if !extension.is_empty() => format!("{}.{extension}", laravel::str::random(40)),
            _ => laravel::str::random(40),
        };
        match self.directory.as_str() {
            "" => name,
            directory => format!("{directory}/{name}"),
        }
    }
}

/// The checks of each upload of a file field, which the upload request validates the file with.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct FileRules {
    pub(super) image: bool,
    pub(super) accepted_file_types: Vec<String>,
    pub(super) max_size: Option<u32>,
}

impl FileRules {
    pub(crate) fn rules(&self) -> Vec<Rule> {
        let mut rules = Vec::new();
        if self.image {
            rules.push(Rule::image());
        }
        if !self.accepted_file_types.is_empty() {
            rules.push(Rule::mimes(self.accepted_file_types.iter().cloned()));
        }
        if let Some(max) = self.max_size {
            rules.push(Rule::max_kilobytes(max as usize));
        }
        rules
    }
}

/// A drop zone that uploads files as the user picks them, for a column that holds a file's path, or
/// with a list column, such as `Json<Vec<String>>`, the paths of several files.
///
/// Each file uploads on its own to `POST {panel}/uploads`, which validates it, keeps it on the
/// panel's files disk for a day, and answers a token that the form submits in its place. A save takes only
/// the tokens that this session uploaded for the field, and the paths that the record being edited
/// already holds: any other value, such as another record's path, is a `422`, as Filament 6 rejects
/// tampered paths. The save copies each upload to the field's disk and directory within its
/// transaction, and once it commits, deletes the upload and the files the record no longer holds.
///
/// ```ignore
/// FileUpload::new(Post::cover).image().disk("public").directory("covers").max_size_kb(2048)
/// FileUpload::new(Post::attachments).accepted_file_types(["application/pdf"]).reorderable()
/// ```
pub struct FileUpload<M, V> {
    field: Field,
    multiple: bool,
    reorderable: bool,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V> FileUpload<M, V> {
    /// A field for one file, or for a list column, as many files as the user picks. It stores them
    /// on the default disk, which is private, at its root.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: FilePath + FormValue,
    {
        let mut field = Field::new(column.name(), V::NULLABLE);
        if V::LIST {
            field.set_default(Value::Array(Vec::new()));
        }
        field.set_upload(Upload::default());
        Self {
            field,
            multiple: V::LIST,
            reorderable: false,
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

    /// Takes only files of these types: MIME types such as `application/pdf` or `image/*`, or
    /// extensions such as `pdf`, which the `mimes` rule checks by the file's content.
    pub fn accepted_file_types<S: Into<String>>(mut self, types: impl IntoIterator<Item = S>) -> Self {
        self.upload_mut().rules.accepted_file_types = types.into_iter().map(Into::into).collect();
        self
    }

    /// Takes files of at most `kilobytes` kilobytes of 1,024 bytes. An upload request also stays
    /// under the server's upload limit, 16 MB unless `LimitUploads` raises it.
    pub fn max_size_kb(mut self, kilobytes: u32) -> Self {
        self.upload_mut().rules.max_size = Some(kilobytes);
        self
    }

    /// Lets the user reorder the files of a list, which the column then holds in their order.
    pub fn reorderable(mut self) -> Self
    where
        V: List,
    {
        self.reorderable = true;
        self
    }

    fn upload_mut(&mut self) -> &mut Upload {
        self.field.upload_mut().expect("`new` sets the field's upload")
    }

    fn to_builtin(&self) -> schema::FileUpload {
        let rules = self.field.upload().map(Upload::rules).cloned().unwrap_or_default();
        schema::FileUpload {
            field: self.field.base(),
            multiple: self.multiple,
            reorderable: self.reorderable,
            image: rules.image,
            accepted_file_types: rules.accepted_file_types,
            max_size: rules.max_size,
        }
    }
}

field!(FileUpload<V>);

/// What an upload's token holds: the files disk and the path where the upload waits, the field it was
/// uploaded for, the session it was uploaded in, and until when a save takes it, in seconds since the
/// epoch.
#[derive(Debug, Serialize, Deserialize)]
struct Token {
    disk: Option<String>,
    path: String,
    field: String,
    session: String,
    expires: i64,
}

/// The disk named `name`, or the default disk.
pub(crate) fn disk(name: Option<&str>) -> laravel::Result<Disk> {
    match name {
        Some(name) => storage::disk(name),
        None => storage::default_disk(),
    }
}

/// Keeps `file`, uploaded by the user `owner` for the field `field` of the resource `resource`, in
/// that user's own directory of the files disk `files` until a save stores it, and returns the token
/// that the form submits in its place: the upload's details, encrypted with the application's key,
/// bound to the session through its CSRF token. `halogen:prune` deletes the uploads that no save took
/// within a day.
pub(crate) async fn keep_upload(
    files: Option<&str>,
    owner: &str,
    resource: &str,
    field: &str,
    file: &UploadedFile,
) -> laravel::Result<String> {
    let path = disk(files)?
        .put_file(&format!("{TEMPORARY_DIRECTORY}/{owner}"), file)
        .await?;
    laravel::crypt::encrypt(Token {
        disk: files.map(str::to_owned),
        path,
        field: format!("{resource}.{field}"),
        session: laravel::session::csrf_token()?,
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
}

impl StoredFiles {
    /// Deletes the uploads that the save stored and the files that the record no longer holds. A
    /// file that can't be deleted is reported, as the record is already saved.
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
        Ok(())
    }

    /// Deletes the files that the save stored, as it wrote nothing. The uploads stay, so that the user
    /// can save again.
    pub async fn discard(self) {
        delete_all(self.stored).await;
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

/// Stores the uploads that the file fields of `form` submit in `values`, for the resource
/// `resource`, and puts their paths in place of their tokens. A file field may submit only `null`,
/// the paths that `record`, the record being edited as stored, holds in its column, and tokens that
/// this session uploaded for it within a day, whose uploads still wait: any other value is a `422`,
/// before anything is stored. A rich editor's files are the attachments of its content, which take
/// the same paths and tokens.
pub(crate) async fn store_files<M: 'static>(
    form: &Form<M>,
    resource: &str,
    values: &mut Map<String, Value>,
    record: Option<&Value>,
) -> laravel::Result<StoredFiles> {
    if !form
        .fields()
        .any(|field| field.upload().is_some() && values.contains_key(field.name()))
    {
        return Ok(StoredFiles::default());
    }
    let session = laravel::session::csrf_token()?;
    let mut errors = InvalidInput::new();
    let mut pending: Vec<(FileStorage, Token, String)> = Vec::new();
    let mut replaced = Vec::new();
    for field in form.fields() {
        let (Some(upload), Some(value)) = (field.upload(), values.get_mut(field.name())) else {
            continue;
        };
        let stored = record
            .map(|record| upload.paths(&record[field.name()]))
            .unwrap_or_default();
        let Some(items) = upload.items(value) else {
            add_invalid_choice(&mut errors, form, field.name());
            continue;
        };
        let expected = format!("{resource}.{}", field.name());
        let mut kept = BTreeSet::new();
        let mut settled = BTreeMap::new();
        for item in items {
            if stored.contains(&item) {
                kept.insert(item.clone());
                settled.insert(item.clone(), item);
                continue;
            }
            let token = laravel::crypt::decrypt::<Token>(&item)
                .ok()
                .filter(|token| token.field == expected && token.session == session && token.expires >= now());
            let Some(token) = token else {
                add_invalid_choice(&mut errors, form, field.name());
                break;
            };
            if !disk(token.disk.as_deref())?.exists(&token.path).await? {
                add_invalid_choice(&mut errors, form, field.name());
                break;
            }
            let waiting = pending
                .iter()
                .find(|(_, other, _)| other.disk == token.disk && other.path == token.path);
            let destination = match waiting {
                Some((_, _, destination)) => destination.clone(),
                None => {
                    let destination = upload.destination(&token.path);
                    pending.push((upload.storage.clone(), token, destination.clone()));
                    destination
                }
            };
            settled.insert(item, destination);
        }
        // Rich content holds its public files by their URLs, as Filament stores them.
        let mut urls = BTreeMap::new();
        if upload.content.is_some() && upload.storage.is_public() {
            for path in settled.values() {
                urls.insert(path.clone(), upload.storage.url(path).await?);
            }
        }
        upload.settle(value, &settled, &urls);
        replaced.extend(
            stored
                .into_iter()
                .filter(|path| !kept.contains(path))
                .map(|path| (upload.storage.clone(), path)),
        );
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }
    let mut files = StoredFiles {
        replaced,
        ..StoredFiles::default()
    };
    for (storage, temporary, destination) in pending {
        let copied = match (disk(temporary.disk.as_deref()), storage.disk()) {
            (Ok(uploads), Ok(disk)) => uploads.copy_to_disk_as(&disk, &temporary.path, &destination).await,
            (Err(error), _) | (_, Err(error)) => Err(error),
        };
        if let Err(error) = copied {
            files.discard().await;
            return Err(error);
        }
        files.uploads.push((temporary.disk, temporary.path));
        files.stored.push((storage, destination));
    }
    Ok(files)
}

/// The paths a file column's JSON `value` holds.
fn paths(value: &Value) -> BTreeSet<&str> {
    match value {
        Value::String(path) => BTreeSet::from([path.as_str()]),
        Value::Array(items) => items.iter().filter_map(Value::as_str).collect(),
        _ => BTreeSet::new(),
    }
}

/// The URLs of the files that `record` holds in the columns of its file `fields`, by field and then
/// by path, which the edit and View pages preview them with. A private file has a URL only when the
/// user may `view` the record, as `can_view` says: the edit page requires only `update`.
pub(crate) async fn file_urls<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    record: &Value,
    can_view: bool,
) -> laravel::Result<Map<String, Value>> {
    let mut urls = Map::new();
    for field in fields {
        let Some(upload) = field.upload().filter(|upload| can_view || upload.storage.is_public()) else {
            continue;
        };
        let mut by_path = Map::new();
        for path in upload.paths(&record[field.name()]) {
            let url = upload.storage.url(&path).await?;
            by_path.insert(path, Value::String(url));
        }
        if !by_path.is_empty() {
            urls.insert(field.name().to_owned(), Value::Object(by_path));
        }
    }
    Ok(urls)
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use sqlx::types::Json;

    use super::*;
    use crate::form::{FormComponent, Operation};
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
    fn each_save_stores_an_upload_in_the_directory_under_a_name_of_its_own() {
        let mut upload = Upload::default();
        let stored = upload.destination("halogen-tmp/abc.png");
        assert!(stored.ends_with(".png") && !stored.contains('/'), "{stored}");
        upload.directory = "covers/2026".into();
        let [first, second] = [(); 2].map(|()| upload.destination("halogen-tmp/abc.png"));
        assert!(first.starts_with("covers/2026/") && first.ends_with(".png"), "{first}");
        assert_ne!(first, second, "two saves of one upload store two files");
        assert!(!upload.destination("halogen-tmp/abc").contains('.'));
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
            max_size: Some(512),
        };
        assert_eq!(rules.rules().len(), 3);
    }

    #[test]
    fn a_file_column_holds_one_path_or_a_list() {
        assert_eq!(paths(&json!("a.png")), BTreeSet::from(["a.png"]));
        assert_eq!(paths(&json!(["a.png", "b.png"])), BTreeSet::from(["a.png", "b.png"]));
        assert!(paths(&Value::Null).is_empty());
    }
}
