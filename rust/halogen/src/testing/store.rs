use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt::Display;

use laravel::Application;
use serde_json::Value;

use crate::ModelColumn;
use crate::form::FormData;
use crate::store::{Capability, RecordStore, Stored, record_key};
use crate::table::{Row, SortDirection, SourceQuery};

/// How many records each page of [`assert_store_conforms`]'s lists holds, few enough that the
/// fixtures' records span several pages.
const PER_PAGE: u64 = 2;

/// How many pages [`assert_store_conforms`] reads at most, which a store whose pages never end
/// reaches.
const MAX_PAGES: u64 = 1_000;

/// What [`assert_store_conforms`] runs a store through, as `user` sees it: the keys of every record
/// that the store holds for them, and the search, the sort, the key outside their scope and the
/// writes that it tries, typed by the store's record.
///
/// ```ignore
/// StoreFixtures::new(&editor, ["cover.jpg", "hanoi.png", "saigon.png"])
///     .search("png", ["hanoi.png", "saigon.png"])
///     .sort(MediaFile::size)
///     .outside("../avatars/linh-tran.png")
///     .update("hanoi.png", data)
/// ```
pub struct StoreFixtures<'a, U, R> {
    user: &'a U,
    keys: Vec<String>,
    search: Option<(String, Vec<String>)>,
    sort: Option<&'static str>,
    outside: Option<String>,
    create: Option<FormData<R>>,
    update: Option<(String, FormData<R>)>,
}

impl<'a, U, R> std::fmt::Debug for StoreFixtures<'a, U, R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StoreFixtures")
            .field("keys", &self.keys)
            .field("sort", &self.sort)
            .field("outside", &self.outside)
            .finish_non_exhaustive()
    }
}

impl<'a, U, R> StoreFixtures<'a, U, R> {
    /// The store as `user` sees it, holding the records whose keys are `keys`, and no others.
    pub fn new(user: &'a U, keys: impl IntoIterator<Item = impl Display>) -> Self {
        Self {
            user,
            keys: keys.into_iter().map(|key| key.to_string()).collect(),
            search: None,
            sort: None,
            outside: None,
            create: None,
            update: None,
        }
    }

    /// Searches for `search`, which finds the records whose keys are `keys`, and no others.
    pub fn search(mut self, search: &str, keys: impl IntoIterator<Item = impl Display>) -> Self {
        self.search = Some((search.to_owned(), keys.into_iter().map(|key| key.to_string()).collect()));
        self
    }

    /// Sorts by `field` both ways, which two of the records at least hold the same value of, so that
    /// the store shows how it orders records whose sorted values tie.
    pub fn sort<C: ModelColumn<R>>(mut self, field: C) -> Self {
        self.sort = Some(field.name());
        self
    }

    /// A key that names no record that `user` may see, such as a record outside the store's scope
    /// for them, which the store neither lists nor finds.
    pub fn outside(mut self, key: impl Display) -> Self {
        self.outside = Some(key.to_string());
        self
    }

    /// The form's data that the store creates a record from.
    pub fn create(mut self, data: FormData<R>) -> Self {
        self.create = Some(data);
        self
    }

    /// The form's data that the store writes over the record whose key is `key`.
    pub fn update(mut self, key: impl Display, data: FormData<R>) -> Self {
        self.update = Some((key.to_string(), data));
        self
    }
}

/// Asserts that the record store `S`, as the application's container holds it, keeps the contract
/// of [`RecordStore`] for the fixtures' user, which a resource over it relies on:
///
/// - it lists the fixtures' records and no others, over pages of two that repeat none and miss none,
///   in the same order each time, with a total that counts them all when it gives one;
/// - when it searches, the fixtures' search finds their records and no others;
/// - sorted by the fixtures' field both ways, it orders the records by that field, and those whose
///   values tie by their key, as its list by the key alone orders them, so that no record moves
///   between pages;
/// - it finds each record by its key as it lists it, and finds nothing for the key outside the
///   user's scope, which it doesn't list either;
/// - it creates a record from the fixtures' data, which it then finds and lists;
/// - it refuses an update with a version that isn't the record's own, the edit page's version that
///   another save has overtaken, as [`Stored::Stale`] with the record as it is, writing nothing, and
///   saves one with the record's version;
/// - it deletes the record that it created or updated, which it then neither finds nor lists.
///
/// Each step runs as far as the store's [`CAPABILITIES`](RecordStore::CAPABILITIES),
/// [`SEARCHABLE`](crate::table::TableSource::SEARCHABLE) and
/// [`SORTABLE`](crate::table::TableSource::SORTABLE) say, and the fixtures must give each step that
/// they say it takes what it runs on.
///
/// ```ignore
/// #[laravel::test]
/// async fn the_media_library_conforms(app: Application) -> laravel::Result<()> {
///     storage::fake("public")?;
///     let editor = staff(Role::Editor).await?;
///     // Put the fixtures' images in the folder…
///     let fixtures = StoreFixtures::new(&editor, ["cover.jpg", "hanoi.png", "saigon.png"])
///         .search("png", ["hanoi.png", "saigon.png"])
///         .sort(MediaFile::size)
///         .outside("../avatars/linh-tran.png")
///         .update("hanoi.png", data);
///     assert_store_conforms::<MediaStore, _>(&app, fixtures).await
/// }
/// ```
///
/// # Errors
///
/// Returns an error that one of the store's methods returns.
///
/// # Panics
///
/// With the first step that the store fails, naming it, or the step that the fixtures leave
/// without what it runs on.
pub async fn assert_store_conforms<S, U>(
    app: &Application,
    fixtures: StoreFixtures<'_, U, S::Row>,
) -> laravel::Result<()>
where
    S: RecordStore<U>,
    S::Row: Clone,
    U: Sync,
{
    let store = app.resolve::<S>().await;
    let check = Check::<S, U> {
        store: &store,
        user: fixtures.user,
    };
    let name = std::any::type_name::<S>();
    let can = |capability| S::CAPABILITIES.contains(&capability);

    let by_key = vec![(<S::Row as Row>::KEY, SortDirection::Asc)];
    let listed = check.list(None, by_key.clone()).await?;
    let keys = keys_of(&listed)?;
    assert_same_keys(name, "lists", &keys, &fixtures.keys);
    let again = keys_of(&check.list(None, by_key.clone()).await?)?;
    assert!(
        again == keys,
        "the store `{name}` lists its records in another order each time: {keys:?}, then {again:?}"
    );

    match (&fixtures.search, S::SEARCHABLE) {
        (Some((search, expected)), true) => {
            let found = keys_of(&check.list(Some(search.clone()), by_key.clone()).await?)?;
            assert_same_keys(name, &format!("finds for the search {search:?}"), &found, expected);
        }
        (Some(_), false) => panic!("the fixtures search, but the store `{name}` doesn't: drop `search`"),
        (None, true) => panic!("the store `{name}` searches, but the fixtures give no `search` to run"),
        (None, false) => {}
    }

    match fixtures.sort {
        Some(field) => {
            assert!(
                S::SORTABLE.contains(&field),
                "the fixtures sort by `{field}`, which the store `{name}` doesn't sort by"
            );
            for direction in [SortDirection::Asc, SortDirection::Desc] {
                let sorted = check.list(None, vec![(field, direction), by_key[0]]).await?;
                assert_sorted(name, field, direction, &sorted, &keys)?;
            }
        }
        None if S::SORTABLE.iter().any(|field| *field != <S::Row as Row>::KEY) => {
            panic!("the store `{name}` sorts, but the fixtures give no `sort` whose values tie to run")
        }
        None => {}
    }

    if can(Capability::Find) {
        for record in &listed {
            let key = record_key(record)?;
            check.finds(&key, Some(record), "lists it").await?;
        }
    }
    if let Some(outside) = &fixtures.outside {
        assert!(
            !keys.contains(outside),
            "the store `{name}` lists `{outside}`, which is outside the user's scope"
        );
        if can(Capability::Find) {
            check.finds(outside, None, "is outside the user's scope").await?;
        }
    }

    let mut written = None;
    match (fixtures.create, can(Capability::Create)) {
        (Some(data), true) => {
            let created = check.store.create(data, check.user).await?;
            let key = record_key(&created)?;
            check.finds(&key, Some(&created), "created it").await?;
            check.lists(&key, true, "created it").await?;
            written = Some(key);
        }
        (Some(_), false) => panic!("the fixtures create, but the store `{name}` doesn't: drop `create`"),
        (None, true) => panic!("the store `{name}` creates, but the fixtures give no `create` to run"),
        (None, false) => {}
    }

    match (fixtures.update, can(Capability::Update)) {
        (Some((key, data)), true) => {
            let record = check
                .store
                .find(&key, check.user)
                .await?
                .unwrap_or_else(|| panic!("the store `{name}` doesn't find `{key}`, which the fixtures update"));
            let version = check.store.version(&record);
            if let Some(version) = &version {
                let stale = format!("{version}-stale");
                match check.store.update(&key, Some(&stale), data.clone(), check.user).await? {
                    Stored::Stale(current) => assert!(
                        json(&current)? == json(&record)?,
                        "the store `{name}` refuses a stale update of `{key}`, but with the record as {:#}, not \
                         as it is, {:#}",
                        json(&current)?,
                        json(&record)?
                    ),
                    Stored::Saved(_) => {
                        panic!("the store `{name}` saves `{key}` with the version `{stale}`, which isn't its own")
                    }
                }
                check.finds(&key, Some(&record), "refused a stale update of it").await?;
            }
            let saved = match check.store.update(&key, version.as_deref(), data, check.user).await? {
                Stored::Saved(saved) => saved,
                Stored::Stale(_) => panic!(
                    "the store `{name}` refuses to update `{key}` with its own version {version:?}, which it gave the \
                     record"
                ),
            };
            let saved_key = record_key(&saved)?;
            check.finds(&saved_key, Some(&saved), "updated it").await?;
            written = Some(saved_key);
        }
        (Some(_), false) => panic!("the fixtures update, but the store `{name}` doesn't: drop `update`"),
        (None, true) => panic!("the store `{name}` updates, but the fixtures give no `update` to run"),
        (None, false) => {}
    }

    if can(Capability::Delete) {
        let key = written
            .or_else(|| keys.first().cloned())
            .unwrap_or_else(|| panic!("the store `{name}` deletes, but the fixtures hold no record to delete"));
        check.store.delete(&key, check.user).await?;
        if can(Capability::Find) {
            check.finds(&key, None, "deleted it").await?;
        }
        check.lists(&key, false, "deleted it").await?;
    }
    Ok(())
}

/// The store under test and the user it serves.
struct Check<'a, S, U> {
    store: &'a S,
    user: &'a U,
}

impl<S: RecordStore<U>, U: Sync> Check<'_, S, U> {
    /// Every record that the store lists for the search and the sort, page by page, checking that
    /// the pages repeat none of them and that each page's total counts them all.
    async fn list(
        &self,
        search: Option<String>,
        sort: Vec<(&'static str, SortDirection)>,
    ) -> laravel::Result<Vec<S::Row>> {
        let name = std::any::type_name::<S>();
        let mut records: Vec<S::Row> = Vec::new();
        let mut totals = Vec::new();
        for page in 1..=MAX_PAGES {
            let query = SourceQuery {
                search: search.clone(),
                sort: sort.clone(),
                filters: BTreeMap::new(),
                page,
                per_page: PER_PAGE,
            };
            let read = self.store.records(&query, self.user).await?;
            let full = read.rows.len() as u64 == PER_PAGE;
            totals.extend(read.total);
            for record in read.rows {
                let key = record_key(&record)?;
                assert!(
                    !keys_of(&records)?.contains(&key),
                    "the store `{name}` lists `{key}` on page {page} again, sorted by {sort:?}"
                );
                records.push(record);
            }
            let more = match read.total {
                Some(total) => full && (records.len() as u64) < total,
                None => full,
            };
            if !more {
                break;
            }
            assert!(
                page < MAX_PAGES,
                "the store `{name}` lists more than {MAX_PAGES} full pages, sorted by {sort:?}"
            );
        }
        let counted = records.len() as u64;
        assert!(
            totals.iter().all(|total| *total == counted),
            "the store `{name}` lists {counted} records, sorted by {sort:?}, but counts {totals:?} on its pages"
        );
        Ok(records)
    }

    /// Checks that the store finds `expected` under `key`, or nothing when there is none, after it
    /// did what `after` says.
    async fn finds(&self, key: &str, expected: Option<&S::Row>, after: &str) -> laravel::Result<()> {
        let name = std::any::type_name::<S>();
        let found = self.store.find(key, self.user).await?;
        match (found, expected) {
            (Some(found), Some(expected)) => assert!(
                json(&found)? == json(expected)?,
                "the store `{name}` finds `{key}` as {:#}, but {after} as {:#}",
                json(&found)?,
                json(expected)?
            ),
            (None, Some(_)) => panic!("the store `{name}` doesn't find `{key}`, but {after}"),
            (Some(_), None) => panic!("the store `{name}` finds `{key}`, but {after}"),
            (None, None) => {}
        }
        Ok(())
    }

    /// Checks that the store's list holds `key`, or doesn't, after it did what `after` says.
    async fn lists(&self, key: &str, held: bool, after: &str) -> laravel::Result<()> {
        let sort = vec![(<S::Row as Row>::KEY, SortDirection::Asc)];
        let keys = keys_of(&self.list(None, sort).await?)?;
        assert!(
            keys.iter().any(|listed| listed == key) == held,
            "the store `{}` {} `{key}`, but {after}",
            std::any::type_name::<S>(),
            if held { "doesn't list" } else { "lists" }
        );
        Ok(())
    }
}

/// The keys of `records`, in their order.
fn keys_of<R: Row>(records: &[R]) -> laravel::Result<Vec<String>> {
    records.iter().map(record_key).collect()
}

/// The fields of `record`, as the resource's pages read them.
fn json<R: Row>(record: &R) -> laravel::Result<Value> {
    Ok(serde_json::to_value(record)?)
}

/// Asserts that the store `name` `did` the records whose keys are `expected`, in any order.
#[track_caller]
fn assert_same_keys(name: &str, did: &str, keys: &[String], expected: &[String]) {
    let (mut keys, mut expected) = (keys.to_vec(), expected.to_vec());
    keys.sort();
    expected.sort();
    assert!(
        keys == expected,
        "the store `{name}` {did} {keys:?}, but the fixtures expect {expected:?}"
    );
}

/// Asserts that `sorted`, the records listed by `field` in `direction` and then by their key, hold
/// the records whose keys `by_key` lists in the store's order of keys: ordered by the field, and by
/// that order of keys where the field's values tie, of which the fixtures must have one.
fn assert_sorted<R: Row>(
    name: &str,
    field: &str,
    direction: SortDirection,
    sorted: &[R],
    by_key: &[String],
) -> laravel::Result<()> {
    let keys = keys_of(sorted)?;
    assert_same_keys(
        name,
        &format!("lists, sorted by `{field}` {direction:?},"),
        &keys,
        by_key,
    );
    let values = sorted
        .iter()
        .map(|record| Ok(json(record)?.get(field).cloned().unwrap_or(Value::Null)))
        .collect::<laravel::Result<Vec<Value>>>()?;
    let position = |key: &String| by_key.iter().position(|listed| listed == key);
    let mut tied = false;
    for (index, pair) in values.windows(2).enumerate() {
        let (first, second) = (&keys[index], &keys[index + 1]);
        if pair[0] == pair[1] {
            tied = true;
            assert!(
                position(first) < position(second),
                "the store `{name}`, sorted by `{field}` {direction:?}, lists `{second}` after `{first}`, whose \
                 `{field}` ties with it, but its list by the key puts `{second}` first: records that tie must \
                 follow their key"
            );
        } else if let Some(order) = compare(&pair[0], &pair[1]) {
            let expected = if direction == SortDirection::Asc {
                Ordering::Less
            } else {
                Ordering::Greater
            };
            assert!(
                order == expected,
                "the store `{name}`, sorted by `{field}` {direction:?}, lists `{first}` ({}) before `{second}` ({})",
                pair[0],
                pair[1]
            );
        }
    }
    assert!(
        tied,
        "the fixtures sort by `{field}`, but none of the records that the store `{name}` lists tie on it: give two \
         of them the same value"
    );
    Ok(())
}

/// The order of two values of a field when it doesn't depend on a collation: numbers by their value,
/// and moments by their RFC 3339 text. Other text is left to the store.
fn compare(first: &Value, second: &Value) -> Option<Ordering> {
    match (first, second) {
        (Value::Number(first), Value::Number(second)) => first.as_f64()?.partial_cmp(&second.as_f64()?),
        (Value::String(first), Value::String(second))
            if [first, second]
                .iter()
                .all(|text| text.parse::<laravel::time::Timestamp>().is_ok()) =>
        {
            let parse = |text: &String| text.parse::<laravel::time::Timestamp>().ok();
            Some(parse(first)?.cmp(&parse(second)?))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use serde::Serialize;

    use super::*;
    use crate::table::{RowField, SourcePage, TableSource};

    #[derive(Debug, Clone, PartialEq, Serialize)]
    struct Note {
        id: i64,
        title: String,
        words: i64,
        version: i64,
    }

    impl Note {
        #[allow(non_upper_case_globals)]
        const title: RowField<Self, String> = RowField::new("title");
        #[allow(non_upper_case_globals)]
        const words: RowField<Self, i64> = RowField::new("words");
    }

    impl Row for Note {
        const NAME: &'static str = "Note";
        const KEY: &'static str = "id";
    }

    /// A notebook in memory, whose user sees the notes of ids under 100. An `unstable` one sorts by
    /// no key and holds its notes in another order on every read, as an API or a database does
    /// without a sort that tells the records apart.
    struct Notebook {
        notes: Mutex<Vec<Note>>,
        unstable: bool,
    }

    impl Notebook {
        fn new(unstable: bool) -> Self {
            let note = |id, title: &str, words| Note {
                id,
                title: title.to_owned(),
                words,
                version: 1,
            };
            Self {
                notes: Mutex::new(vec![
                    note(3, "Borrowing", 120),
                    note(1, "Lifetimes", 300),
                    note(2, "Traits", 120),
                    note(500, "Someone else's", 10),
                ]),
                unstable,
            }
        }

        fn visible(&self) -> Vec<Note> {
            let notes = self.notes.lock().unwrap();
            notes.iter().filter(|note| note.id < 100).cloned().collect()
        }
    }

    impl TableSource<()> for Notebook {
        type Row = Note;

        const SORTABLE: &'static [&'static str] = &["id", "words"];
        const SEARCHABLE: bool = true;

        async fn records(&self, query: &SourceQuery, _user: &()) -> laravel::Result<SourcePage<Note>> {
            if self.unstable {
                self.notes.lock().unwrap().rotate_left(1);
            }
            let mut notes = self.visible();
            if let Some(search) = &query.search {
                notes.retain(|note| note.title.to_lowercase().contains(&search.to_lowercase()));
            }
            notes.sort_by(|a, b| {
                query.sort.iter().fold(Ordering::Equal, |order, (field, direction)| {
                    let by = match *field {
                        "words" => a.words.cmp(&b.words),
                        _ if self.unstable => Ordering::Equal,
                        _ => a.id.cmp(&b.id),
                    };
                    order.then(if *direction == SortDirection::Desc {
                        by.reverse()
                    } else {
                        by
                    })
                })
            });
            let total = notes.len() as u64;
            let rows = notes
                .into_iter()
                .skip(query.offset() as usize)
                .take(query.per_page as usize)
                .collect();
            Ok(SourcePage {
                rows,
                total: Some(total),
            })
        }
    }

    impl RecordStore<()> for Notebook {
        const CAPABILITIES: &'static [Capability] = &[
            Capability::Find,
            Capability::Create,
            Capability::Update,
            Capability::Delete,
        ];

        fn version(&self, record: &Note) -> Option<String> {
            Some(record.version.to_string())
        }

        async fn find(&self, key: &str, _user: &()) -> laravel::Result<Option<Note>> {
            Ok(self.visible().into_iter().find(|note| note.id.to_string() == key))
        }

        async fn create(&self, data: FormData<Note>, _user: &()) -> laravel::Result<Note> {
            let mut notes = self.notes.lock().unwrap();
            let note = Note {
                id: notes
                    .iter()
                    .map(|note| note.id)
                    .filter(|id| *id < 100)
                    .max()
                    .unwrap_or(0)
                    + 1,
                title: data.get(Note::title).unwrap_or_default(),
                words: data.get(Note::words).unwrap_or_default(),
                version: 1,
            };
            notes.push(note.clone());
            Ok(note)
        }

        async fn update(
            &self,
            key: &str,
            version: Option<&str>,
            data: FormData<Note>,
            _user: &(),
        ) -> laravel::Result<Stored<Note>> {
            let mut notes = self.notes.lock().unwrap();
            let note = notes
                .iter_mut()
                .find(|note| note.id.to_string() == key && note.id < 100)
                .ok_or_else(|| laravel::abort(404))?;
            if version.is_some_and(|version| version != note.version.to_string()) {
                return Ok(Stored::Stale(note.clone()));
            }
            if let Some(title) = data.get(Note::title) {
                note.title = title;
            }
            note.version += 1;
            Ok(Stored::Saved(note.clone()))
        }

        async fn delete(&self, key: &str, _user: &()) -> laravel::Result<()> {
            self.notes.lock().unwrap().retain(|note| note.id.to_string() != key);
            Ok(())
        }
    }

    fn application(unstable: bool) -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_services(move |app| {
                app.instance(Notebook::new(unstable));
            })
            .create()
    }

    fn conforming() -> Application {
        application(false)
    }

    fn unstable() -> Application {
        application(true)
    }

    fn fixtures() -> StoreFixtures<'static, (), Note> {
        let mut created = FormData::new();
        created.set(Note::title, "Closures");
        created.set(Note::words, 80);
        let mut retitled = FormData::new();
        retitled.set(Note::title, "Traits and generics");
        StoreFixtures::new(&(), [1, 2, 3])
            .search("t", [1, 2])
            .sort(Note::words)
            .outside(500)
            .create(created)
            .update(2, retitled)
    }

    #[laravel::test(app = conforming)]
    async fn a_store_that_keeps_the_contract_conforms(app: Application) -> laravel::Result<()> {
        assert_store_conforms::<Notebook, _>(&app, fixtures()).await
    }

    #[laravel::test(app = unstable)]
    async fn a_store_that_doesnt_sort_by_its_key_fails(app: Application) {
        let run = laravel::task::spawn(async move { assert_store_conforms::<Notebook, _>(&app, fixtures()).await });
        let panic = run.await.expect_err("the store conforms").into_panic();
        let report = panic.downcast::<String>().expect("the report");
        assert!(report.contains("on page 2 again"), "{report}");
    }
}
