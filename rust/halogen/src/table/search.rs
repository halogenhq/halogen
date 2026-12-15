//! What a table's search sends the database (D41), in each [`SearchMode`].
//!
//! A search ignores case and accents by default, so that "pho" and "PHỞ" both find "Phở", and a
//! `without_search_folding()` column matches the exact text. `halogen` names no database driver, and
//! the host's driver feature completes it, so `#[halogen::resource]` compiles each match for the
//! driver of the model's connection.
//!
//! In [`SearchMode::Contains`], each word is contained in a text column:
//!
//! | Engine | Folded | Exact |
//! |---|---|---|
//! | Postgres | `unaccent(column) ilike unaccent(pattern)`, with the `unaccent` extension | `column like pattern` |
//! | MySQL | `column collate utf8mb4_0900_ai_ci like pattern` | `column like pattern collate utf8mb4_bin` |
//! | MariaDB | `column collate utf8mb4_uca1400_ai_ci like pattern` | `column like pattern collate utf8mb4_bin` |
//! | SQLite | `column like pattern`, which folds the case of ASCII letters only (U23) | `instr(column, term) > 0` |
//!
//! [`SearchMode::Trigram`] folds through `immutable_unaccent(column)` on Postgres, `unaccent`
//! marked immutable, which a `gin_trgm_ops` index can hold where `unaccent` can't be indexed, and
//! matches as `Contains` does elsewhere. [`SearchMode::FullText`] matches the whole search in the full-text index of the text
//! columns: `db::search` with [`postgres_full_text_query`] or [`mysql_full_text_query`], and on
//! SQLite, which `db::search` doesn't run on (U30), the FTS5 table that [`fts_table`] names, with
//! [`fts5_query`], whose column filter keeps the match to the columns that the user may search.
//!
//! The pattern is [`contains_pattern`]'s, bound as a parameter, and the column is
//! [`quote_identifier`]'s. SQLite's exact match and FTS5's query name the text as a literal, which
//! laravel-rust escapes: its case-sensitive `like` becomes a `glob`, whose pattern can't hold a
//! literal `%` or `_`, and a `raw!` fragment built at run time binds nothing.

use std::sync::Arc;

use laravel::db::Builder;
use laravel::model::Model;

use super::{PaginationMode, RowField, Table};
use crate::model_column::{HasRelation, ModelColumn, RelationKey, RelationSource, RelationValue};
use crate::resource::BoxFuture;
pub use crate::schema::SearchMode;

/// The most keys that a [`SearchMode::Engine`] search reads of the search engine. Past it, the list
/// shows the first ones and asks the user to refine the search.
pub const MAX_ENGINE_RESULTS: u64 = 1000;

/// A model's search engine, which `Table::search_engine` keeps, erased, in its table: the keys of
/// the records that it finds for a search, at most a number of them, and the text fields of its
/// index.
struct Engine<M: Model> {
    keys: Arc<dyn Fn(String, u64) -> BoxFuture<'static, Vec<M::Key>> + Send + Sync>,
    text_fields: Vec<&'static str>,
}

/// The most related records whose keys a search of a relationship's column reads before it filters
/// the list by them. Past it, the list filters through a subquery instead.
pub const MAX_RELATED_MATCHES: u64 = 1000;

/// The words that InnoDB's full-text indexes leave out by default (`INFORMATION_SCHEMA.INNODB_FT_DEFAULT_STOPWORD`),
/// which a MySQL or MariaDB full-text search can't require.
const INNODB_STOPWORDS: [&str; 35] = [
    "a", "about", "an", "are", "as", "at", "be", "by", "com", "de", "en", "for", "from", "how", "i", "in", "is", "it",
    "la", "of", "on", "or", "that", "the", "this", "to", "was", "what", "when", "where", "who", "will", "with", "und",
    "www",
];

/// The shortest word that InnoDB's full-text indexes hold by default (`innodb_ft_min_token_size`).
const INNODB_MIN_WORD: usize = 3;

/// A column that a table's search looks in, which [`Table::searchable`] takes: a column of the
/// model, as `Post::slug`, or a related record's column, written as the relation and the related
/// model's column, as `(Post::user, User::email)`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a column that a search of `{M}` looks in",
    label = "expected a column of `{M}`, or a relation of `{M}` with a column of its related model",
    note = "write a related record's column as its relation and the column: `(Post::user, User::email)`"
)]
pub trait SearchColumn<M> {
    /// The column's name in the search: its own, or for a related record's column, the name that
    /// `keys` give it, which `#[halogen::resource]` reads from the relation's path.
    fn search_key(&self, keys: &[RelationKey]) -> Option<&'static str>;
}

impl<M: Model, T: 'static> SearchColumn<M> for laravel::model::Column<M, T> {
    fn search_key(&self, _keys: &[RelationKey]) -> Option<&'static str> {
        Some(self.name())
    }
}

impl<R, T: 'static> SearchColumn<R> for RowField<R, T> {
    fn search_key(&self, _keys: &[RelationKey]) -> Option<&'static str> {
        Some(ModelColumn::name(self))
    }
}

impl<M, R, C> SearchColumn<M> for (R, C)
where
    R: 'static,
    M: HasRelation<R>,
    C: ModelColumn<<M as HasRelation<R>>::Related>,
{
    fn search_key(&self, keys: &[RelationKey]) -> Option<&'static str> {
        RelationSource::of::<R>(RelationValue::Column(self.1.name())).key(keys)
    }
}

/// The columns that [`Table::searchable`] adds to the search, each a [`SearchColumn`]: a tuple of up
/// to 32 of them, or an array or `Vec` of one type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of columns that a search of `{M}` looks in",
    label = "expected a tuple, array or `Vec` of `{M}`'s columns",
    note = "write the columns as a tuple to mix types: `(Post::slug, (Post::user, User::email))`",
    note = "a tuple holds up to 32 columns"
)]
pub trait IntoSearchColumns<M> {
    /// The columns' names in the search, each as [`SearchColumn::search_key`] gives it.
    fn search_keys(self, keys: &[RelationKey]) -> Vec<Option<&'static str>>;
}

impl<M, C: SearchColumn<M>, const N: usize> IntoSearchColumns<M> for [C; N] {
    fn search_keys(self, keys: &[RelationKey]) -> Vec<Option<&'static str>> {
        self.iter().map(|column| column.search_key(keys)).collect()
    }
}

impl<M, C: SearchColumn<M>> IntoSearchColumns<M> for Vec<C> {
    fn search_keys(self, keys: &[RelationKey]) -> Vec<Option<&'static str>> {
        self.iter().map(|column| column.search_key(keys)).collect()
    }
}

macro_rules! tuple_search_columns {
    ($($c:ident),+) => {
        impl<M, $($c: SearchColumn<M>),+> IntoSearchColumns<M> for ($($c,)+) {
            fn search_keys(self, keys: &[RelationKey]) -> Vec<Option<&'static str>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$($c.search_key(keys)),+]
            }
        }
    };
}

crate::form::tuples!(tuple_search_columns);

impl<M: 'static> Table<M> {
    /// Adds columns to the search, whether or not the table shows them, as in
    /// `searchable((Post::id, Post::slug))`: the model's own, and a related record's, written as its
    /// relation and the related model's column, as `(Post::user, User::email)` in
    /// `searchable((Post::slug, (Post::user, User::email)))`. A text column matches the words it
    /// contains, as a searchable column does, and a related record's through its relation, as a
    /// relationship column does. Any other column matches a word that decodes as its type and equals
    /// its value: `42` finds the post whose `id` is 42, and `abc` none. Pass a tuple of up to 32 to
    /// mix column types, or an array or `Vec` of one type.
    ///
    /// # Panics
    ///
    /// When a related record's column has no name, which `#[halogen::resource]` gives it from the
    /// relation's path in the `table()` that declares it.
    #[track_caller]
    pub fn searchable(mut self, columns: impl IntoSearchColumns<M>) -> Self {
        for key in columns.search_keys(&self.relation_keys) {
            let name = key.unwrap_or_else(|| {
                panic!(
                    "a table can't search a related record's column without its relation's name: write the \
                     relation as a path, as in `searchable([(Post::user, User::email)])`, in the `table()` of a \
                     `#[halogen::resource]`"
                )
            });
            if !self.searched_columns.contains(&name) {
                self.searched_columns.push(name);
            }
        }
        self
    }

    /// Sets how the search matches the searchable columns, [`SearchMode::Contains`] by default:
    ///
    /// - `Trigram` matches as `Contains` does, through a trigram index on Postgres;
    /// - `FullText` finds the search's words in a full-text index of the model's searchable text
    ///   columns, the most relevant records first while the list asks for no sort;
    /// - `Engine` searches the model's search engine, which `search_engine`, behind Halogen's
    ///   `search` feature, sets along with the mode.
    ///
    /// In each mode, a relationship's column matches the related records whose column contains a
    /// word, and any other column a word that decodes as its type and equals its value, as the key
    /// does.
    pub fn search_mode(mut self, mode: SearchMode) -> Self {
        self.search_mode = mode;
        self
    }

    /// Searches the model's search engine, in [`SearchMode::Engine`], through `search`, the query that
    /// `#[model(searchable)]` gives the model: `search_engine(Post::search)`. The list keeps the
    /// records whose keys the engine finds, at most [`MAX_ENGINE_RESULTS`] of them. Behind Halogen's
    /// `search` feature, which enables laravel-rust's.
    #[cfg(feature = "search")]
    pub fn search_engine(mut self, search: fn(String) -> laravel::search::Query<M>) -> Self
    where
        M: laravel::search::Searchable,
    {
        let text_fields = laravel::search::Index::of::<M>()
            .fields
            .iter()
            .filter(|field| field.text.is_some())
            .map(|field| field.name)
            .collect();
        let keys: Arc<dyn Fn(String, u64) -> BoxFuture<'static, Vec<M::Key>> + Send + Sync> =
            Arc::new(move |terms, limit| Box::pin(search(terms).limit(limit).keys()));
        self.search_mode = SearchMode::Engine;
        self.search_engine = Some(Arc::new(Engine::<M> { keys, text_fields }));
        self
    }

    /// Sets the Postgres text search configuration of a [`SearchMode::FullText`] search, `english`
    /// unless set: the one that the full-text index was created with, such as one that folds accents
    /// through `unaccent`. MySQL and MariaDB split words with the index's parser, and SQLite with the
    /// FTS5 table's tokenizer.
    pub fn search_language(mut self, language: &'static str) -> Self {
        self.search_language = Some(language);
        self
    }

    /// The Postgres text search configuration of a full-text search, if not `english`.
    pub fn full_text_language(&self) -> Option<&'static str> {
        self.search_language
    }

    /// Whether a search of `search` orders the records that it finds by relevance, which a
    /// full-text search does while the list asks for no sort.
    pub fn orders_by_relevance(&self, search: Option<&str>) -> bool {
        self.matching_search_mode().orders_by_relevance()
            && self.search_callback.is_none()
            && search.is_some_and(|search| !self.search_terms(search).is_empty())
    }

    /// The text columns of the table's full-text index that a search matches its terms in, for the
    /// user who sees the table. None unless it searches in [`SearchMode::FullText`], and when it
    /// withholds one of them from the user, whose search then matches as [`SearchMode::Contains`]
    /// does: MySQL and MariaDB read an index only over the whole list of columns that it covers, and
    /// a match in a withheld column would tell its value.
    pub fn full_text_columns(&self) -> Option<&[&'static str]> {
        if self.search_mode != SearchMode::FullText || self.search_callback.is_some() {
            return None;
        }
        let searched = self.searchable_columns();
        self.full_text_index
            .iter()
            .all(|name| searched.contains(name))
            .then_some(self.full_text_index.as_slice())
    }

    /// How the search matches its searchable columns for the user who sees the table: as
    /// [`search_mode`](Self::search_mode) sets it, but [`SearchMode::Contains`] for a full-text
    /// search that can't read its index.
    pub(crate) fn matching_search_mode(&self) -> SearchMode {
        match self.search_mode {
            SearchMode::FullText if self.full_text_columns().is_none() => SearchMode::Contains,
            mode => mode,
        }
    }

    /// Reads the text columns of the table's full-text index: its searchable columns that `is_text`
    /// tells are text, but those that the search doesn't fold, as a user who sees every column that
    /// the table may show searches them.
    pub(crate) fn index_full_text(&mut self, is_text: impl Fn(&str) -> bool) {
        let everyone = Self {
            visibility_checked: true,
            ..self.clone()
        };
        self.full_text_index = everyone
            .searchable_columns()
            .into_iter()
            .filter(|name| is_text(name) && everyone.is_search_folded(name))
            .collect();
    }

    /// What the table's search mode asks of it that it can't have, for `owner`'s boot check: a mode
    /// beside a `search_with` closure, which searches instead, or on a client-side table, which
    /// searches in the browser, and a full-text search, which orders by relevance, on a table that
    /// pages by cursor, which orders by columns alone.
    pub(super) fn search_problems(&self, owner: &str) -> Vec<String> {
        let mode = self.search_mode;
        if mode == SearchMode::Engine && self.search_engine.is_none() {
            return vec![format!(
                "{owner} searches a search engine that it doesn't name: replace `search_mode(SearchMode::Engine)` \
                 with `search_engine(Post::search)`, the query of the model's `#[model(searchable)]`"
            )];
        }
        if self.search_callback.is_some() && !mode.is_contains() {
            return vec![format!(
                "{owner} searches through its `search_with`, which leaves its search mode unused: remove \
                 `search_with(..)` or `search_mode(SearchMode::{mode:?})`"
            )];
        }
        if self.is_client_side() && !mode.is_contains() {
            return vec![format!(
                "{owner} searches in the browser, which leaves its search mode unused: remove \
                 `search_mode(SearchMode::{mode:?})` or `client_side()`"
            )];
        }
        let paging = match self.pagination_mode() {
            PaginationMode::Cursor => "cursor_paginate()",
            PaginationMode::Infinite => "infinite_scroll()",
            PaginationMode::Default | PaginationMode::Simple => return Vec::new(),
        };
        if !mode.orders_by_relevance() {
            return Vec::new();
        }
        vec![format!(
            "{owner} orders what its full-text search finds by relevance, which `{paging}` can't page by: remove \
             `search_mode(SearchMode::FullText)` or `{paging}`"
        )]
    }
}

/// The `like` pattern that matches the text containing `term`, with `\` escaping the `%`, `_` and
/// `\` of the term, which then match only themselves. Postgres, MySQL and MariaDB escape with `\`
/// unless told otherwise.
pub(crate) fn contains_pattern(term: &str) -> String {
    let mut pattern = String::with_capacity(term.len() + 2);
    pattern.push('%');
    for character in term.chars() {
        if matches!(character, '\\' | '%' | '_') {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    pattern.push('%');
    pattern
}

/// `column`, as `name` or `table.name`, quoted as SQL identifiers with `mark`: the backtick of MySQL
/// and MariaDB, or the double quote of Postgres and SQLite, for the SQL that the query builder can't
/// write, such as a collation. A mark inside a name is doubled.
pub(crate) fn quote_identifier(column: &str, mark: char) -> String {
    let mut quoted = String::with_capacity(column.len() + 4);
    for (index, part) in column.split('.').enumerate() {
        if index > 0 {
            quoted.push('.');
        }
        quoted.push(mark);
        for character in part.chars() {
            if character == mark {
                quoted.push(mark);
            }
            quoted.push(character);
        }
        quoted.push(mark);
    }
    quoted
}

/// The FTS5 table that holds the full-text index of the model table `table` on SQLite.
pub fn fts_table(table: &str) -> String {
    format!("{table}_fts")
}

/// The search's `terms` as a Postgres `websearch_to_tsquery` reads them: each a quoted phrase, all of
/// which a record must hold. The configuration leaves out its stop words.
pub fn postgres_full_text_query(terms: &[String]) -> String {
    quoted_terms(terms)
}

/// The search's `terms` as MySQL's and MariaDB's boolean mode reads them: each a quoted phrase,
/// required with `+` unless InnoDB's index can't hold it, as a stop word or a word shorter than its
/// default `innodb_ft_min_token_size`, which a record then need not hold.
pub fn mysql_full_text_query(terms: &[String]) -> String {
    let mut query = String::new();
    for term in terms {
        let term = unquoted(term);
        if term.is_empty() {
            continue;
        }
        if !query.is_empty() {
            query.push(' ');
        }
        let lowercase = term.to_lowercase();
        let indexed = term.chars().count() >= INNODB_MIN_WORD && !INNODB_STOPWORDS.contains(&lowercase.as_str());
        if indexed {
            query.push('+');
        }
        query.push('"');
        query.push_str(&term);
        query.push('"');
    }
    query
}

/// The search's `terms` as an FTS5 query in `columns` of the FTS5 table alone, which are named after
/// the model's: each a quoted phrase, all of which a record must hold in those columns. A column of
/// the index that the user may not search, such as one withheld from them, matches nothing. Empty
/// without a column or a term.
pub fn fts5_query(columns: &[&str], terms: &[String]) -> String {
    let phrases = quoted_terms(terms);
    if columns.is_empty() || phrases.is_empty() {
        return String::new();
    }
    format!("{{{}}} : ({phrases})", columns.join(" "))
}

/// `terms`, each between double quotes, without the ones they held, joined by spaces.
fn quoted_terms(terms: &[String]) -> String {
    terms
        .iter()
        .map(|term| unquoted(term))
        .filter(|term| !term.is_empty())
        .map(|term| format!("\"{term}\""))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `term` without the double quotes that would end its phrase.
fn unquoted(term: &str) -> String {
    term.chars()
        .filter(|&character| character != '"')
        .collect::<String>()
        .trim()
        .to_owned()
}

#[cfg(test)]
impl<T: 'static, M> SearchColumn<M> for crate::model_column::fixtures::Column<T, M> {
    fn search_key(&self, _keys: &[RelationKey]) -> Option<&'static str> {
        Some(ModelColumn::name(self))
    }
}

/// The records of `builder` that `table`'s search engine finds for `search`, at most
/// [`MAX_ENGINE_RESULTS`] of them, and whether it found more. A table without an engine, or a search
/// without terms, keeps the records.
pub async fn engine_searched<M: Model>(
    builder: Builder<M>,
    table: &Table<M>,
    search: &str,
) -> laravel::Result<(Builder<M>, bool)> {
    let Some(engine) = engine(table) else {
        return Ok((builder, false));
    };
    if table.search_terms(search).is_empty() {
        return Ok((builder, false));
    }
    let mut keys = (engine.keys)(search.trim().to_owned(), MAX_ENGINE_RESULTS + 1).await?;
    let capped = keys.len() as u64 > MAX_ENGINE_RESULTS;
    keys.truncate(MAX_ENGINE_RESULTS as usize);
    Ok((builder.filter(M::META.key.is_in(keys)), capped))
}

/// The text fields of the index of `table`'s search engine, which a global search asks the engine for
/// only when the user may search each of them. None without an engine.
pub fn engine_text_fields<M: Model>(table: &Table<M>) -> &[&'static str] {
    engine(table).map_or(&[], |engine| engine.text_fields.as_slice())
}

fn engine<M: Model>(table: &Table<M>) -> Option<&Engine<M>> {
    table.search_engine.as_ref()?.downcast_ref::<Engine<M>>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_column::fixtures::{Post, User};
    use crate::table::TextColumn;

    fn terms(terms: &[&str]) -> Vec<String> {
        terms.iter().map(|&term| term.to_owned()).collect()
    }

    #[test]
    fn an_identifier_is_quoted_part_by_part() {
        assert_eq!(quote_identifier("posts.title", '"'), r#""posts"."title""#);
        assert_eq!(quote_identifier("title", '`'), "`title`");
        assert_eq!(quote_identifier(r#"odd"name"#, '"'), r#""odd""name""#);
    }

    #[test]
    fn a_pattern_contains_the_term_with_its_wildcards_escaped() {
        assert_eq!(contains_pattern("phở"), "%phở%");
        assert_eq!(contains_pattern("100%_off"), r"%100\%\_off%");
        assert_eq!(contains_pattern(r"C:\docs"), r"%C:\\docs%");
        assert_eq!(contains_pattern(""), "%%");
    }

    #[test]
    fn a_full_text_query_requires_each_term_as_a_phrase() {
        let search = terms(&["rust release", "notes", r#"say "hi""#, "\"\""]);
        assert_eq!(postgres_full_text_query(&search), r#""rust release" "notes" "say hi""#);
        assert_eq!(
            fts5_query(&["title", "content"], &search),
            r#"{title content} : ("rust release" "notes" "say hi")"#
        );
        assert_eq!(mysql_full_text_query(&search), r#"+"rust release" +"notes" +"say hi""#);
    }

    #[test]
    fn an_fts5_query_searches_the_columns_that_the_user_may_search_alone() {
        assert_eq!(fts5_query(&["title"], &terms(&["rust"])), r#"{title} : ("rust")"#);
        assert_eq!(fts5_query(&[], &terms(&["rust"])), "", "no column, no match");
        assert_eq!(fts5_query(&["title"], &terms(&["\"\""])), "", "no word, no match");
    }

    #[test]
    fn mysql_requires_only_the_words_that_its_index_holds() {
        assert_eq!(mysql_full_text_query(&terms(&["ha", "noi"])), r#""ha" +"noi""#);
        assert_eq!(mysql_full_text_query(&terms(&["The", "rust"])), r#""The" +"rust""#);
        assert_eq!(mysql_full_text_query(&terms(&["phở"])), r#"+"phở""#);
        assert_eq!(mysql_full_text_query(&terms(&["c++"])), r#"+"c++""#);
    }

    #[test]
    fn the_fts5_table_follows_its_model_table() {
        assert_eq!(fts_table("posts"), "posts_fts");
    }

    #[test]
    fn a_related_records_column_is_searched_under_its_relation_columns_name() {
        let keys = [RelationKey::new(
            Post::user,
            RelationValue::Column("email"),
            "user__email",
        )];
        let table = Table::<Post>::with_relation_keys(keys).searchable((Post::ID, (Post::user, User::EMAIL)));
        assert_eq!(table.searchable_columns(), ["id", "user__email"]);
        assert_eq!(
            table.search_labels(),
            Some(vec!["Id".to_owned(), "User email".to_owned()])
        );
    }

    #[test]
    #[should_panic(expected = "write the relation as a path")]
    fn a_related_records_column_needs_its_relation_named() {
        let _ = Table::<Post>::new().searchable([(Post::user, User::EMAIL)]);
    }

    #[test]
    fn tables_search_the_text_that_columns_contain_unless_set() {
        let table = Table::<Post>::new().columns((TextColumn::new(Post::TITLE).searchable(),));
        assert_eq!(table.search_mode, SearchMode::Contains);
        assert!(!table.orders_by_relevance(Some("rust")));
        let table = table
            .search_mode(SearchMode::FullText)
            .search_language("english_unaccent");
        assert_eq!(table.search_mode, SearchMode::FullText);
        assert_eq!(table.full_text_language(), Some("english_unaccent"));
        assert!(table.orders_by_relevance(Some("rust")));
        assert!(!table.orders_by_relevance(Some("  ")) && !table.orders_by_relevance(None));
    }

    #[test]
    fn a_full_text_search_needs_a_table_that_pages_by_number() {
        let table = || Table::<Post>::new().search_mode(SearchMode::FullText);
        assert!(table().search_problems("Posts").is_empty());
        assert!(table().simple_paginate().search_problems("Posts").is_empty());
        assert_eq!(
            table().cursor_paginate().search_problems("Posts"),
            [
                "Posts orders what its full-text search finds by relevance, which `cursor_paginate()` can't page by: \
                 remove `search_mode(SearchMode::FullText)` or `cursor_paginate()`"
            ]
        );
        assert_eq!(table().infinite_scroll().search_problems("Posts").len(), 1);
        let trigram = Table::<Post>::new().search_mode(SearchMode::Trigram).infinite_scroll();
        assert!(trigram.search_problems("Posts").is_empty());
    }

    #[test]
    fn a_client_side_table_leaves_no_search_mode_to_use() {
        let table = Table::<Post>::new().search_mode(SearchMode::Trigram).client_side();
        assert_eq!(
            table.search_problems("Posts"),
            [
                "Posts searches in the browser, which leaves its search mode unused: remove \
                 `search_mode(SearchMode::Trigram)` or `client_side()`"
            ]
        );
    }

    fn full_text(table: Table<Post>) -> Table<Post> {
        table.search_with(|mut query, _: &String, search: &str| {
            query.push(format!("matches {search}"));
            query
        })
    }

    #[test]
    fn a_search_closure_leaves_no_search_mode_to_use() {
        let table = full_text(Table::<Post>::new()).search_mode(SearchMode::Trigram);
        assert_eq!(
            table.search_problems("Posts"),
            [
                "Posts searches through its `search_with`, which leaves its search mode unused: remove \
                 `search_with(..)` or `search_mode(SearchMode::Trigram)`"
            ]
        );
        assert!(full_text(Table::<Post>::new()).search_problems("Posts").is_empty());
    }

    #[test]
    fn an_engine_search_names_its_engine() {
        let table = Table::<Post>::new().search_mode(SearchMode::Engine);
        assert_eq!(
            table.search_problems("Posts"),
            [
                "Posts searches a search engine that it doesn't name: replace `search_mode(SearchMode::Engine)` \
                 with `search_engine(Post::search)`, the query of the model's `#[model(searchable)]`"
            ]
        );
    }

    #[test]
    fn the_schema_names_a_search_mode_other_than_contains() {
        let schema = serde_json::to_value(Table::<Post>::new().to_schema()).unwrap();
        assert!(schema.get("searchMode").is_none());
        let schema = serde_json::to_value(Table::<Post>::new().search_mode(SearchMode::FullText).to_schema()).unwrap();
        assert_eq!(schema["searchMode"], "fullText");
    }
}
