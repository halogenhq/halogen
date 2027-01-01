// `Contains` folds with `unaccent` on Postgres, an `_ai_ci` collation on MySQL and MariaDB, and ASCII case alone on
// SQLite (U23). `db::search` doesn't run on SQLite (U30), so its full text is an FTS5 table.

use std::sync::Arc;

use laravel::db::Expr;
use laravel::model::Model;

use super::{PaginationMode, RowField, Table, TableSpec};
use crate::model_column::{HasRelation, ModelColumn, RelationKey, RelationSource, RelationValue};
use crate::resource::BoxFuture;
pub use crate::schema::SearchMode;

/// The most keys that a [`SearchMode::Engine`] search reads of the search engine. Past it, the list
/// shows the first ones and asks the user to refine the search.
pub const MAX_ENGINE_RESULTS: u64 = 1000;

/// The search engine of a table's model, as `search_engine` gives it.
#[derive(Clone)]
pub(crate) struct SearchEngine {
    keys: Arc<dyn Fn(String, u64) -> BoxFuture<'static, Vec<Expr>> + Send + Sync>,
    text_fields: Vec<&'static str>,
    // Those of `text_fields` that the table's search looks in, as a user who sees every column searches them.
    searched: Vec<&'static str>,
}

impl SearchEngine {
    // The keys of the records that it finds for `search`, at most `limit` of them.
    pub(crate) fn keys(&self, search: &str, limit: u64) -> BoxFuture<'static, Vec<Expr>> {
        (self.keys)(search.trim().to_owned(), limit)
    }
}

/// The most related records whose keys a search of a relationship's column reads before it filters
/// the list by them. Past it, the list filters through a subquery instead.
pub(crate) const MAX_RELATED_MATCHES: u64 = 1000;

// InnoDB's full-text indexes leave these out by default (`INFORMATION_SCHEMA.INNODB_FT_DEFAULT_STOPWORD`), so a search
// can't require them.
const INNODB_STOPWORDS: [&str; 35] = [
    "a", "about", "an", "are", "as", "at", "be", "by", "com", "de", "en", "for", "from", "how", "i", "in", "is", "it",
    "la", "of", "on", "or", "that", "the", "this", "to", "was", "what", "when", "where", "who", "will", "with", "und",
    "www",
];

// InnoDB's defaults (`innodb_ft_min_token_size` and `innodb_ft_max_token_size`).
const INNODB_WORD_LENGTHS: std::ops::RangeInclusive<usize> = 3..=84;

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
        for key in columns.search_keys(&self.spec.relation_keys) {
            let name = key.unwrap_or_else(|| {
                panic!(
                    "a table can't search a related record's column without its relation's name: write the \
                     relation as a path, as in `searchable([(Post::user, User::email)])`, in the `table()` of a \
                     `#[halogen::resource]`"
                )
            });
            if !self.spec.searched_columns.contains(&name) {
                self.spec.searched_columns.push(name);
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
    /// A user from whom the table withholds a column that `FullText` or `Engine` would match searches
    /// the columns that they see, as `Contains` does.
    ///
    /// In each mode, a relationship's column matches the related records whose column contains a
    /// word, and any other column a word that decodes as its type and equals its value, as the key
    /// does.
    pub fn search_mode(mut self, mode: SearchMode) -> Self {
        self.spec.search_mode = mode;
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
        self.spec.search_mode = SearchMode::Engine;
        self.spec.search_engine = Some(SearchEngine {
            keys: Arc::new(move |terms, limit| {
                let keys = search(terms).limit(limit).keys();
                Box::pin(async move { Ok(keys.await?.into_iter().map(laravel::db::expr).collect()) })
            }),
            text_fields,
            searched: Vec::new(),
        });
        self
    }

    #[cfg(test)]
    pub(crate) fn fake_search_engine(
        mut self,
        text_fields: Vec<&'static str>,
        keys: impl Fn() -> Vec<Expr> + Send + Sync + 'static,
    ) -> Self {
        self.spec.search_mode = SearchMode::Engine;
        self.spec.search_engine = Some(SearchEngine {
            keys: Arc::new(move |_, _| {
                let keys = keys();
                Box::pin(async move { Ok(keys) })
            }),
            text_fields,
            searched: Vec::new(),
        });
        self
    }

    /// Sets the Postgres text search configuration of a [`SearchMode::FullText`] search, `english`
    /// unless set: the one that the full-text index was created with, such as one that folds accents
    /// through `unaccent`. MySQL and MariaDB split words with the index's parser, and SQLite with the
    /// FTS5 table's tokenizer.
    pub fn search_language(mut self, language: &'static str) -> Self {
        self.spec.search_language = Some(language);
        self
    }

    /// Matches and ranks a [`SearchMode::FullText`] search on Postgres by the table's `search_vector`
    /// column, a stored `tsvector` of the searched text, rather than by a full-text index of the
    /// columns, whose text Postgres parses again for each record that it ranks. The application's
    /// migration adds the column, generated in the search's language over the columns that the list
    /// searches, with a GIN index. The model has no field for it.
    pub fn search_vector(mut self) -> Self {
        self.spec.search_vector = true;
        self
    }
}

impl TableSpec {
    pub(crate) fn has_search_vector(&self) -> bool {
        self.search_vector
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

    pub(crate) fn matching_search_mode(&self) -> SearchMode {
        match self.search_mode {
            SearchMode::FullText if self.full_text_columns().is_none() => SearchMode::Contains,
            SearchMode::Engine if self.withholds_engine_field() => SearchMode::Contains,
            mode => mode,
        }
    }

    // How a search of the same records from elsewhere, such as a relationship's options, matches the column `name`:
    // through its trigram index, where the table's own search reads one.
    pub(crate) fn column_search_mode(&self, name: &str) -> SearchMode {
        let is_indexed = self.search_mode == SearchMode::Trigram
            && self.is_search_folded(name)
            && !self.is_translatable(name)
            && self.searchable_columns().contains(&name);
        if is_indexed {
            SearchMode::Trigram
        } else {
            SearchMode::Contains
        }
    }

    // An engine matches a word in every text field of its index, so what it finds would tell the value of a withheld
    // column, or of one that only a withheld computed column searches.
    fn withholds_engine_field(&self) -> bool {
        let Some(engine) = &self.search_engine else {
            return false;
        };
        let searched = self.searchable_columns();
        engine.text_fields.iter().any(|name| self.is_withheld(name))
            || engine.searched.iter().any(|name| !searched.contains(name))
    }

    pub(crate) fn index_full_text(&mut self, is_text: impl Fn(&str) -> bool) {
        let everyone = Self {
            visibility_checked: true,
            ..self.clone()
        };
        let searched = everyone.searchable_columns();
        if let Some(engine) = &mut self.search_engine {
            engine.searched = engine
                .text_fields
                .iter()
                .copied()
                .filter(|name| searched.contains(name))
                .collect();
        }
        self.full_text_index = searched
            .into_iter()
            .filter(|name| is_text(name) && everyone.is_search_folded(name))
            .collect();
    }

    // A full-text search orders by relevance, which a cursor can't.
    pub(super) fn search_problems(&self, owner: &str) -> Vec<String> {
        let mode = self.search_mode;
        if mode == SearchMode::Engine && self.search_engine.is_none() {
            return vec![format!(
                "{owner} searches a search engine that it doesn't name: replace `search_mode(SearchMode::Engine)` \
                 with `search_engine(Post::search)`, the query of the model's `#[model(searchable)]`"
            )];
        }
        if self.search_vector && mode != SearchMode::FullText {
            return vec![format!(
                "{owner} reads its search vector in a full-text search alone: add `search_mode(SearchMode::FullText)`, \
                 or remove `search_vector()`"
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

// Postgres, MySQL and MariaDB escape with `\` unless told otherwise.
pub(crate) fn text_pattern(term: &str, place: Place) -> String {
    let mut pattern = String::with_capacity(term.len() + 2);
    if place == Place::Within {
        pattern.push('%');
    }
    for character in term.chars() {
        if matches!(character, '\\' | '%' | '_') {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    if place != Place::Entirely {
        pattern.push('%');
    }
    pattern
}

// Where a text holds the term that it matches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    Within,
    AtStart,
    Entirely,
}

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
pub(crate) fn fts_table(table: &str) -> String {
    format!("{table}_fts")
}

/// The search's `terms` as a Postgres `to_tsquery` reads them, all of which a record must hold: a word,
/// which the start of a longer one matches, or a phrase. The configuration leaves out its stop words.
pub(crate) fn postgres_full_text_query(terms: &[String]) -> String {
    terms
        .iter()
        .map(|term| unquoted(term))
        .filter(|term| !term.is_empty())
        .map(|term| {
            let prefix = if is_word(&term) { ":*" } else { "" };
            format!("'{}'{prefix}", term.replace('\\', r"\\").replace('\'', "''"))
        })
        .collect::<Vec<_>>()
        .join(" & ")
}

/// What a search of MySQL's and MariaDB's full-text index asks for (see [`mysql_full_text`]).
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct MySqlFullText {
    /// The terms as the boolean mode reads them, all of which a record must hold: a word, which the start of a longer one
    /// matches, or a quoted phrase.
    pub(crate) query: String,
    /// The terms that InnoDB's index holds no word of, which a record's text must contain instead,
    /// since a required phrase without an indexed word matches nothing.
    pub(crate) unindexed: Vec<String>,
}

/// The search's `terms` for MySQL's and MariaDB's index. A term of stop words alone is left out
/// beside other terms, as Postgres leaves it out.
pub(crate) fn mysql_full_text(terms: &[String]) -> MySqlFullText {
    let (mut indexed, mut unindexed, mut stopped) = (Vec::new(), Vec::new(), Vec::new());
    for term in terms {
        let term = unquoted(term);
        if term.is_empty() {
            continue;
        }
        if innodb_words(&term).any(is_indexed) {
            indexed.push(if is_word(&term) {
                format!("+{term}*")
            } else {
                format!("+\"{term}\"")
            });
        } else if innodb_words(&term).next().is_some() && innodb_words(&term).all(is_stopword) {
            stopped.push(term);
        } else {
            unindexed.push(term);
        }
    }
    if indexed.is_empty() && unindexed.is_empty() {
        unindexed = stopped;
    }
    MySqlFullText {
        query: indexed.join(" "),
        unindexed,
    }
}

// InnoDB's parser ends a word at any character but a letter, a digit and an underscore, so `1.92` is two words.
fn innodb_words(term: &str) -> impl Iterator<Item = &str> {
    term.split(|character: char| !character.is_alphanumeric() && character != '_')
        .filter(|word| !word.is_empty())
}

fn is_indexed(word: &str) -> bool {
    INNODB_WORD_LENGTHS.contains(&word.chars().count()) && !is_stopword(word)
}

fn is_stopword(word: &str) -> bool {
    INNODB_STOPWORDS.contains(&word.to_lowercase().as_str())
}

/// The search's `terms` as an FTS5 query in `columns` of the FTS5 table alone, which are named after
/// the model's, all of which a record must hold in those columns: a word, which the start of a longer
/// one matches, or a phrase. A column of the index that the user may not search, such as one withheld
/// from them, matches nothing. Empty without a column or a term.
pub(crate) fn fts5_query(columns: &[&str], terms: &[String]) -> String {
    let terms = terms
        .iter()
        .map(|term| unquoted(term))
        .filter(|term| !term.is_empty())
        .map(|term| format!("\"{term}\"{}", if is_word(&term) { " *" } else { "" }))
        .collect::<Vec<_>>()
        .join(" ");
    if columns.is_empty() || terms.is_empty() {
        return String::new();
    }
    format!("{{{}}} : ({terms})", columns.join(" "))
}

// The engines split any other term, such as `node.js`, into words that stand side by side, where MySQL's and MariaDB's
// match no prefix.
fn is_word(term: &str) -> bool {
    term.chars()
        .all(|character| character.is_alphanumeric() || character == '_')
}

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

impl TableSpec {
    pub(crate) fn search_engine(&self) -> Option<&SearchEngine> {
        self.search_engine.as_ref()
    }

    // The text fields of the index of the table's search engine, which a global search asks the engine for only when
    // the user may search each of them.
    pub(crate) fn engine_text_fields(&self) -> &[&'static str] {
        self.search_engine.as_ref().map_or(&[], |engine| &engine.text_fields)
    }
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
        assert_eq!(text_pattern("phở", Place::Within), "%phở%");
        assert_eq!(text_pattern("100%_off", Place::Within), r"%100\%\_off%");
        assert_eq!(text_pattern(r"C:\docs", Place::AtStart), r"C:\\docs%");
        assert_eq!(text_pattern("50%", Place::Entirely), r"50\%");
        assert_eq!(text_pattern("", Place::Within), "%%");
    }

    #[test]
    fn a_full_text_query_requires_the_start_of_each_word_and_each_phrase() {
        let search = terms(&["rust release", "phở", r#"say "hi""#, "\"\"", r"o'clock\"]);
        assert_eq!(
            postgres_full_text_query(&search),
            r"'rust release' & 'phở':* & 'say hi' & 'o''clock\\'"
        );
        assert_eq!(
            fts5_query(&["title", "content"], &search),
            r#"{title content} : ("rust release" "phở" * "say hi" "o'clock\")"#
        );
        assert_eq!(
            mysql_full_text(&search),
            MySqlFullText {
                query: r#"+"rust release" +phở* +"say hi" +"o'clock\""#.into(),
                unindexed: Vec::new(),
            }
        );
    }

    #[test]
    fn an_fts5_query_searches_the_columns_that_the_user_may_search_alone() {
        assert_eq!(fts5_query(&["title"], &terms(&["rust"])), r#"{title} : ("rust" *)"#);
        assert_eq!(fts5_query(&[], &terms(&["rust"])), "", "no column, no match");
        assert_eq!(fts5_query(&["title"], &terms(&["\"\""])), "", "no word, no match");
    }

    #[test]
    fn mysql_looks_for_the_terms_that_its_index_leaves_out_in_the_text() {
        let long = "a".repeat(85);
        let cases: [(&[&str], &str, &[&str]); 10] = [
            (&["The", "phở", "release"], "+phở* +release*", &[]),
            (&["ha", "noi"], "+noi*", &["ha"]),
            (&["rust", "1.92"], "+rust*", &["1.92"]),
            (&["in practice", "node.js"], r#"+"in practice" +"node.js""#, &[]),
            (&["c++"], "", &["c++"]),
            (&["1.92"], "", &["1.92"]),
            (&["the", "go"], "", &["go"]),
            (&["la", "in the"], "", &["la", "in the"]),
            (&[&long], "", &[&long]),
            (&["\"\""], "", &[]),
        ];
        for (search, query, unindexed) in cases {
            assert_eq!(
                mysql_full_text(&terms(search)),
                MySqlFullText {
                    query: query.into(),
                    unindexed: terms(unindexed),
                },
                "{search:?}"
            );
        }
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
        assert_eq!(table.spec.searchable_columns(), ["id", "user__email"]);
        assert_eq!(
            table.spec.search_labels(),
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
        assert_eq!(table.spec.search_mode, SearchMode::Contains);
        assert!(!table.spec.orders_by_relevance(Some("rust")));
        let table = table
            .search_mode(SearchMode::FullText)
            .search_language("english_unaccent");
        assert_eq!(table.spec.search_mode, SearchMode::FullText);
        assert_eq!(table.spec.full_text_language(), Some("english_unaccent"));
        assert!(table.spec.orders_by_relevance(Some("rust")));
        assert!(!table.spec.orders_by_relevance(Some("  ")) && !table.spec.orders_by_relevance(None));
    }

    #[test]
    fn a_search_from_elsewhere_reads_the_columns_that_the_table_searches_by_trigram() {
        let table = || Table::<Post>::new().columns((TextColumn::new(Post::TITLE).searchable(),));
        assert_eq!(table().spec.column_search_mode("title"), SearchMode::Contains);
        let by_trigram = table().search_mode(SearchMode::Trigram).spec;
        assert_eq!(by_trigram.column_search_mode("title"), SearchMode::Trigram);
        assert_eq!(by_trigram.column_search_mode("id"), SearchMode::Contains);
        let exact = Table::<Post>::new()
            .columns((TextColumn::new(Post::TITLE).searchable().without_search_folding(),))
            .search_mode(SearchMode::Trigram);
        assert_eq!(exact.spec.column_search_mode("title"), SearchMode::Contains);
    }

    #[test]
    fn a_search_vector_needs_a_full_text_search() {
        let table = || Table::<Post>::new().search_vector();
        assert!(
            table()
                .search_mode(SearchMode::FullText)
                .spec
                .search_problems("Posts")
                .is_empty()
        );
        assert_eq!(
            table().spec.search_problems("Posts"),
            [
                "Posts reads its search vector in a full-text search alone: add `search_mode(SearchMode::FullText)`, \
                 or remove `search_vector()`"
            ]
        );
    }

    #[test]
    fn a_full_text_search_needs_a_table_that_pages_by_number() {
        let table = || Table::<Post>::new().search_mode(SearchMode::FullText);
        assert!(table().spec.search_problems("Posts").is_empty());
        assert!(table().simple_paginate().spec.search_problems("Posts").is_empty());
        assert_eq!(
            table().cursor_paginate().spec.search_problems("Posts"),
            [
                "Posts orders what its full-text search finds by relevance, which `cursor_paginate()` can't page by: \
                 remove `search_mode(SearchMode::FullText)` or `cursor_paginate()`"
            ]
        );
        assert_eq!(table().infinite_scroll().spec.search_problems("Posts").len(), 1);
        let trigram = Table::<Post>::new().search_mode(SearchMode::Trigram).infinite_scroll();
        assert!(trigram.spec.search_problems("Posts").is_empty());
    }

    #[test]
    fn a_client_side_table_leaves_no_search_mode_to_use() {
        let table = Table::<Post>::new().search_mode(SearchMode::Trigram).client_side();
        assert_eq!(
            table.spec.search_problems("Posts"),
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
            table.spec.search_problems("Posts"),
            [
                "Posts searches through its `search_with`, which leaves its search mode unused: remove \
                 `search_with(..)` or `search_mode(SearchMode::Trigram)`"
            ]
        );
        assert!(full_text(Table::<Post>::new()).spec.search_problems("Posts").is_empty());
    }

    #[test]
    fn an_engine_search_names_its_engine() {
        let table = Table::<Post>::new().search_mode(SearchMode::Engine);
        assert_eq!(
            table.spec.search_problems("Posts"),
            [
                "Posts searches a search engine that it doesn't name: replace `search_mode(SearchMode::Engine)` \
                 with `search_engine(Post::search)`, the query of the model's `#[model(searchable)]`"
            ]
        );
    }
}
