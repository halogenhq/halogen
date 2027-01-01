use std::collections::HashMap;
use std::hash::Hash;
use std::marker::PhantomData;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::text_entry::{Loader, key_state, keyed_loader};
use super::{EntryBase, EntrySpec, PrivateFiles, ShownFiles, entry, entry_component};
use crate::file_details::all_file_details;
use crate::form::{FileStorage, FileVisibility, FormValue};
use crate::model_column::{FileNames, FilePath, Marker, ModelColumn};
use crate::resource::{BoxFuture, ErasedRecord};
use crate::schema;

/// Lists the files whose paths a column holds, each with its name, type and size, as a
/// [`FileUpload`](crate::form::FileUpload) stores them. `V` is the column's value type: a file's path,
/// or a JSON array of them (see [`FilePath`]).
///
/// An image, a PDF, audio and video open over the page, and any other file downloads. The server tells
/// them apart by each file's first bytes, never by its name, so each file costs a read of its disk.
///
/// The entry shows on the View page, whose policy method `view` the user has passed.
///
/// ```ignore
/// FileEntry::new(Meetup::slides).disk("local").file_names(Meetup::slide_names)
/// ```
pub struct FileEntry<M, V> {
    spec: FileEntrySpec,
    model: Marker<(M, V)>,
}

struct FileEntrySpec {
    entry: EntryBase,
    storage: Option<FileStorage>,
    names: Option<&'static str>,
    loader: Option<Loader>,
}

/// A file that the `load` of a [`FileEntry::loaded`] answers with: its path on the entry's disk, and
/// the name that it shows and downloads under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryFile {
    path: String,
    name: Option<String>,
}

impl EntryFile {
    /// The file at `path`, which shows under the path's last segment unless [`name`](Self::name) names
    /// it.
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            name: None,
        }
    }

    /// Shows and downloads the file as `name`.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

impl<M, V> std::fmt::Debug for FileEntry<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("FileEntry").finish_non_exhaustive()
    }
}

impl<M, V> FileEntry<M, V> {
    /// An entry that lists the files of `column`, labelled from the column's name unless `label` sets
    /// another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: FilePath,
    {
        Self {
            spec: FileEntrySpec {
                entry: EntryBase::new(column.name()),
                storage: None,
                names: None,
                loader: None,
            },
            model: PhantomData,
        }
    }

    /// Reads the files from the disk named `disk`. The files of the disk named `public` have public
    /// URLs, and any other disk's have signed URLs that last 30 minutes, unless
    /// [`visibility`](Self::visibility) says otherwise.
    pub fn disk(mut self, disk: impl Into<String>) -> Self {
        self.spec.storage.get_or_insert_default().set_disk(disk.into());
        self
    }

    /// Whether the files are public or private. An entry with a visibility and no
    /// [`disk`](Self::disk) reads the files from the default disk.
    pub fn visibility(mut self, visibility: FileVisibility) -> Self {
        self.spec.storage.get_or_insert_default().set_visibility(visibility);
        self
    }

    /// Shows and downloads the files under the names they had on the user's computer, which
    /// [`FileUpload::store_file_names_in`](crate::form::FileUpload::store_file_names_in) keeps in
    /// `column`. Without them, a file shows under the last segment of its path.
    ///
    /// # Panics
    ///
    /// When `column` holds one name and the entry a list of files, or the other way round.
    #[track_caller]
    pub fn file_names<C, N>(mut self, column: C) -> Self
    where
        C: ModelColumn<M, Value = N>,
        N: FileNames,
        V: FormValue,
    {
        assert!(
            N::LIST == V::LIST,
            "the `{}` entry shows {} but `{}` holds {}",
            self.spec.entry.name(),
            if V::LIST { "a list of files" } else { "one file" },
            column.name(),
            if N::LIST { "the names of a list" } else { "one name" },
        );
        self.spec.names = Some(column.name());
        self
    }
}

impl<M: 'static> FileEntry<M, Vec<EntryFile>> {
    /// Lists the files that `load` reads for the record, under `name`, which also gives the default
    /// label: files that rows of their own keep, such as an invoice's documents, newest first. `load`
    /// takes the key that `key` gives the record and answers a map from it to its files, as
    /// [`TextEntry::loaded`](super::TextEntry::loaded)'s does. A record whose key the map lacks shows
    /// none.
    ///
    /// ```ignore
    /// FileEntry::loaded("documents", |order: &Order| order.id, documents::of_orders).disk("local")
    /// ```
    pub fn loaded<K, F, L, Fut>(name: &'static str, key: F, load: L) -> Self
    where
        K: Serialize + DeserializeOwned + Eq + Hash + Clone + Send + Sync + 'static,
        F: Fn(&M) -> K + Send + Sync + 'static,
        L: Fn(Vec<K>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<HashMap<K, Vec<EntryFile>>>> + Send + 'static,
    {
        Self {
            spec: FileEntrySpec {
                entry: EntryBase::computed(name, key_state(key)),
                storage: None,
                names: None,
                loader: Some(keyed_loader(load)),
            },
            model: PhantomData,
        }
    }
}

impl EntrySpec for FileEntrySpec {
    fn base(&self) -> &EntryBase {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        schema::FileEntry {
            entry: self.entry.to_schema(),
        }
        .into()
    }

    fn opens_files(&self) -> bool {
        true
    }

    fn problems(&self) -> Vec<String> {
        let name = self.entry.name();
        let reads_none = || format!("the `{name}` entry lists files that it reads from no disk: add `disk(..)`");
        let reads_none = self.storage.is_none().then(reads_none);
        reads_none.into_iter().chain(self.entry.link_problem()).collect()
    }

    /// The files' paths, each beside the name that the record keeps of it.
    fn state(&self, record: &ErasedRecord<'_>, attributes: &Map<String, Value>) -> laravel::Result<Value> {
        let names = self
            .names
            .and_then(|names| attributes.get(names))
            .unwrap_or(&Value::Null);
        let value = self.entry.value(record, attributes);
        // The record's key, by which `resolve` loads its files.
        if self.loader.is_some() {
            return Ok(value);
        }
        if self
            .storage
            .as_ref()
            .is_some_and(|storage| PrivateFiles::of(record).is_path(storage))
        {
            return Ok(value);
        }
        let paths = match value {
            Value::Array(paths) => paths,
            path => vec![path],
        };
        let files = paths
            .into_iter()
            .filter(|path| path.as_str().is_some_and(|path| !path.is_empty()));
        Ok(files
            .map(|path| {
                let name = match names {
                    Value::Object(names) => path.as_str().and_then(|path| names.get(path)),
                    name => Some(name),
                };
                json!({ "path": path, "name": name })
            })
            .collect())
    }

    /// Puts what the browser may know of each file in place of its path.
    fn resolve<'a>(&'a self, state: &'a mut Value, private_files: PrivateFiles) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let is_hidden = self.has_private_files() && private_files == PrivateFiles::Hidden;
            if let Some(load) = &self.loader
                && !is_hidden
            {
                *state = match load(state.take()).await? {
                    Value::Null => Value::Array(Vec::new()),
                    files => files,
                };
            }
            if self
                .storage
                .as_ref()
                .is_some_and(|storage| private_files.is_path(storage))
            {
                if self.loader.is_some()
                    && let Value::Array(files) = state
                {
                    *state = files.iter_mut().map(|file| file["path"].take()).collect();
                }
                return Ok(());
            }
            if is_hidden {
                *state = Value::Array(Vec::new());
                return Ok(());
            }
            let files = state.as_array().map(Vec::as_slice).unwrap_or_default();
            let details = match &self.storage {
                Some(storage) => {
                    let named = files
                        .iter()
                        .filter_map(|file| Some((file["path"].as_str()?, file["name"].as_str())));
                    all_file_details(storage, named).await?
                }
                None => Vec::new(),
            };
            *state = serde_json::to_value(details)?;
            Ok(())
        })
    }

    fn files(&self) -> Option<ShownFiles<'_>> {
        Some(ShownFiles {
            storage: self.storage.as_ref()?,
            names: self.names,
            lists_details: true,
            checks_existence: false,
        })
    }
}

entry!([V] FileEntry<M, V>);
entry_component!([V] FileEntry<M, V>);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entries::reading_paths;
    use crate::entries::tests::record;
    use crate::model_column::fixtures::Post;

    #[test]
    fn an_entry_lists_its_files_beside_their_names() {
        let mut entry = FileEntry::new(Post::TAGS).disk("local").spec;
        entry.names = Some("names");
        let state = |attributes: Value| {
            let attributes = attributes.as_object().unwrap().clone();
            entry.state(&record(&Post), &attributes).unwrap()
        };
        assert_eq!(
            state(json!({ "tags": ["a.pdf", "", "b.pdf"], "names": { "a.pdf": "Slides.pdf" } })),
            json!([{ "path": "a.pdf", "name": "Slides.pdf" }, { "path": "b.pdf", "name": null }])
        );
        assert_eq!(
            state(json!({ "tags": "a.pdf", "names": "Slides.pdf" })),
            json!([{ "path": "a.pdf", "name": "Slides.pdf" }])
        );
        assert_eq!(state(json!({ "tags": null })), json!([]));
    }

    #[tokio::test]
    async fn a_program_reads_the_paths_of_private_files_and_the_details_of_public_ones() {
        let attributes = json!({ "tags": ["a.pdf"] }).as_object().unwrap().clone();
        for (disk, read) in [
            ("local", json!(["a.pdf"])),
            ("public", json!([{ "path": "a.pdf", "name": null }])),
        ] {
            let entry = FileEntry::new(Post::TAGS).disk(disk).spec;
            let state = reading_paths(async { entry.state(&record(&Post), &attributes) }).await;
            assert_eq!(state.unwrap(), read, "{disk}");
        }
    }

    #[tokio::test]
    async fn a_loaded_entry_lists_the_files_of_the_records_key() {
        async fn documents(keys: Vec<String>) -> laravel::Result<HashMap<String, Vec<EntryFile>>> {
            let files = vec![EntryFile::new("2.pdf").name("Invoice 12.pdf"), EntryFile::new("1.pdf")];
            Ok(keys
                .into_iter()
                .filter(|key| key == "hello")
                .map(|key| (key, files.clone()))
                .collect())
        }
        for (key, paths) in [("hello", json!(["2.pdf", "1.pdf"])), ("elsewhere", json!([]))] {
            let entry = FileEntry::loaded("documents", move |_: &Post| key.to_owned(), documents)
                .disk("local")
                .spec;
            assert!(entry.problems().is_empty());
            let mut state = entry.state(&record(&Post), &Map::new()).unwrap();
            entry.resolve(&mut state, PrivateFiles::Paths).await.unwrap();
            assert_eq!(state, paths, "{key}");
        }
        let hidden = FileEntry::loaded("documents", |_: &Post| "hello".to_owned(), documents)
            .disk("local")
            .spec;
        let mut state = hidden.state(&record(&Post), &Map::new()).unwrap();
        hidden.resolve(&mut state, PrivateFiles::Hidden).await.unwrap();
        assert_eq!(state, json!([]));
    }

    #[test]
    fn an_entry_needs_the_disk_that_holds_its_files() {
        assert_eq!(
            FileEntry::new(Post::BODY).spec.problems(),
            ["the `body` entry lists files that it reads from no disk: add `disk(..)`"]
        );
        assert!(FileEntry::new(Post::BODY).disk("local").spec.problems().is_empty());
        let linked = FileEntry::new(Post::BODY)
            .disk("local")
            .url_with(|_: &Post| "/posts".to_owned());
        assert_eq!(
            linked.spec.problems(),
            ["the `body` entry opens its files and links to a URL: remove its `url_with`"]
        );
    }
}
