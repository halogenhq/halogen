//! The panel's global search, which finds records across its resources from any page.
//!
//! A resource opts in by listing the columns that the search looks in, typed as its other arguments
//! are, with a column of the record that a `#[belongs_to]` relation relates written as a pair:
//!
//! ```ignore
//! #[halogen::resource(
//!     model = Post,
//!     policy = PostPolicy,
//!     globally_searchable_attributes = [Post::title, Post::excerpt, (Post::user, User::name)],
//!     global_search_results_limit = 5,
//! )]
//! impl halogen::ResourceHooks for PostResource {
//!     fn global_search_result_details(post: &Post) -> Vec<(Label, String)> {
//!         vec![("Author".into(), post.user.name.clone())]
//!     }
//!
//!     fn modify_global_search_query(query: Builder<Post>, search: &str) -> Builder<Post> {
//!         query.with(Post::user)
//!     }
//! }
//! ```
//!
//! [`ResourceGlobalSearch::search`](crate::resource::ResourceGlobalSearch::search) runs the search as the resource's
//! list would: only for a user whom the policy lets `view_any`, over the records of the resource's
//! `query` scope, split into terms and matched in the table's search mode. A full-text table's index
//! covers the table's searchable text columns, which MySQL and MariaDB read only whole, so the search
//! reads it when its text columns are those, and otherwise matches each term as
//! [`SearchMode::Contains`](crate::table::SearchMode::Contains) does. A column that the table shows
//! only to some users is searched only for them, so that which records match never tells a value that
//! the user may not see. The most relevant records to a full-text search come first, then those that
//! `modify_global_search_query` orders first, then those of the highest keys. With
//! `rank_global_search_results`, those that the hook orders first come first, then those that hold the
//! whole search in one of the columns, then those with a column that starts with it, and then the most
//! relevant. The database reads every match to compare them.
//!
//! Each record found is a result only when the policy lets the user `view` or `update` it, and it
//! carries its title, the details the resource returns, its URL and its URL actions, never the record
//! itself. The results of a resource come as a group under its navigation label, as its sidebar item
//! names it, and each detail's label is, worded
//! in the request's locale.
//!
//! The optional hooks of the resource's [`ResourceHooks`](crate::ResourceHooks):
//!
//! | Hook | Default |
//! |---|---|
//! | `fn modify_global_search_query(query: Builder<Post>, search: &str) -> Builder<Post>` | The query as it is, after the scope and the terms, which the highest key orders last |
//! | `fn global_search_result_title(record: &Post) -> String` | The record's title, as its pages show it |
//! | `fn global_search_result_details(record: &Post) -> Vec<(Label, String)>` | None, each label |
//! | `fn global_search_result_url(record: &Post) -> Option<String>` | The Edit page when the policy's `update` allows it, else the View page. A record without either is no result |
//! | `fn global_search_result_actions() -> Vec<UrlAction<Post>>` | None |
//!
//! A custom URL replaces the page's for a record that the policy already admits, and must be
//! relative or of a scheme that the panel links to: a `javascript:` URL drops the result, and is
//! reported through `laravel::report`.
//!
//! Beside the resources, a [`GlobalSearchProvider`] of the host or a plugin, which
//! [`Panel::global_search_provider`](crate::Panel::global_search_provider) adds, searches what no
//! resource lists, such as a help center's articles or a search service's index. Its results come as
//! a group of their own under its label, after the resources' groups.

use std::sync::Arc;
use std::time::{Duration, Instant};

use laravel::task;

use crate::action::{UrlAction, UrlActionSpec};
use crate::i18n::Label;
use crate::model_column::{HasRelation, ModelColumn};
use crate::panel::AnyPanel;
use crate::resource::{BoxFuture, ErasedRecord, asked_text};
use crate::schema::{self, GlobalSearchResultGroup};
use crate::table::TableSpec;
use crate::url::is_safe_url;
use crate::{PanelUser, Resource};

/// How many records a resource's global search returns, unless `global_search_results_limit` sets
/// another. A palette is scanned rather than paged, and each record is authorized on its own.
pub const RESULTS_LIMIT: u64 = 10;

/// A search of the host or a plugin that the panel's global search runs beside its resources', as
/// Filament's `GlobalSearchProvider`, such as a help center's articles or a search service's index:
///
/// ```ignore
/// struct HelpCenter;
///
/// impl GlobalSearchProvider<User> for HelpCenter {
///     fn id(&self) -> &'static str {
///         "help-center"
///     }
///
///     fn label(&self) -> Label {
///         "Help center".into()
///     }
///
///     fn results<'a>(&'a self, _user: &'a User, search: &'a str) -> BoxFuture<'a, Vec<GlobalSearchResult>> {
///         Box::pin(async move {
///             let articles = articles::search(search).await?;
///             Ok(articles.iter().map(Article::result).collect())
///         })
///     }
/// }
///
/// Panel::new(AdminPolicy::view_panel).global_search_provider(HelpCenter)
/// ```
///
/// The search that `results` receives is trimmed and at most 1,000 characters long, and never
/// empty. The provider decides what `user` may find, as a resource's policy does for its records.
/// Its results come as one group under its label, after the resources' groups, in the order the
/// panel added the providers, and a provider that finds nothing has no group. It runs within the
/// search's budget of two seconds with the resources: one that runs over it is left out and logged,
/// and its error fails the search, as a resource's does. A result whose URL or link has a scheme
/// that the panel doesn't link to, such as `javascript:`, is dropped and reported through
/// `laravel::report`.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a provider of the global search for a `{U}`",
    label = "no `impl halogen::global_search::GlobalSearchProvider<{U}>` for this type",
    note = "implement `halogen::global_search::GlobalSearchProvider<{U}>` for `{Self}` with `id`, `label` and `results`"
)]
pub trait GlobalSearchProvider<U>: Send + Sync + 'static {
    /// The provider's ID among the panel's providers, in kebab case, as `help-center`, which its
    /// group names on the wire.
    fn id(&self) -> &'static str;

    /// What the palette heads the provider's group with, worded in the
    /// request's locale.
    fn label(&self) -> Label;

    /// What `search` finds for `user`, in the order the palette lists it.
    fn results<'a>(&'a self, user: &'a U, search: &'a str) -> BoxFuture<'a, Vec<schema::GlobalSearchResult>>;
}

pub(crate) fn safe_results(
    provider: &str,
    results: Vec<schema::GlobalSearchResult>,
) -> Vec<schema::GlobalSearchResult> {
    results
        .into_iter()
        .filter(|result| {
            let safe = is_safe_url(&result.url) && result.actions.iter().all(|action| is_safe_url(&action.url));
            if !safe {
                laravel::report(laravel::Error::msg(format!(
                    "the global search provider `{provider}` returned a result whose URL has a scheme that the \
                     panel doesn't link to, so it isn't a result"
                )));
            }
            safe
        })
        .collect()
}

/// A column that a resource's global search looks in: a column of its model, or a column of the
/// record that one of its `#[belongs_to]` relations relates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalSearchColumn {
    name: &'static str,
    relation: Option<&'static str>,
}

impl GlobalSearchColumn {
    /// The model's column `column`, as `Post::title`.
    pub fn new<M, C: ModelColumn<M>>(column: C) -> Self {
        Self {
            name: column.name(),
            relation: None,
        }
    }

    /// The column `column` of the record that `relation`, named `name`, relates, as
    /// `(Post::user, User::name)`. `#[halogen::resource]` checks that the relation is a
    /// `#[belongs_to]` one, whose record holds one related record.
    pub fn relationship<M, R, Q, C>(relation: R, name: &'static str, column: C) -> Self
    where
        R: Fn(&M) -> Q,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
    {
        let _ = relation;
        Self {
            name: column.name(),
            relation: Some(name),
        }
    }

    /// The column's name: the model's column, or the related model's.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The name of the relation whose record holds the column, if any.
    pub fn relation(&self) -> Option<&'static str> {
        self.relation
    }

    // The name of the table's column of the same column.
    pub(crate) fn table_name(&self) -> String {
        match self.relation {
            Some(relation) => format!("{relation}__{}", self.name),
            None => self.name.to_owned(),
        }
    }
}

/// What a user searches the panel's records for.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct SearchText<'a> {
    /// The text as typed.
    pub text: &'a str,
    /// Whether the panel searches for the whole phrase, as
    /// [`without_split_global_search_terms`](crate::Panel::without_split_global_search_terms) sets it.
    pub is_phrase: bool,
}

/// A resource's global search, which `#[halogen::resource]` builds from its arguments.
#[derive(Debug)]
pub struct GlobalSearch {
    columns: Vec<GlobalSearchColumn>,
    results_limit: u64,
    sort: Option<i32>,
    split_terms: Option<bool>,
    is_ranked: bool,
}

impl GlobalSearch {
    /// A search of `columns`, returning at most [`RESULTS_LIMIT`] records.
    pub fn new(columns: impl IntoIterator<Item = GlobalSearchColumn>) -> Self {
        Self {
            columns: columns.into_iter().collect(),
            results_limit: RESULTS_LIMIT,
            sort: None,
            split_terms: None,
            is_ranked: false,
        }
    }

    /// Returns at most `limit` records.
    ///
    /// # Panics
    ///
    /// When `limit` is 0.
    #[track_caller]
    pub fn results_limit(mut self, limit: u64) -> Self {
        assert!(limit > 0, "a global search returns at least one record");
        self.results_limit = limit;
        self
    }

    /// Places the resource's results by `sort` among the searched resources', before the panel's
    /// order.
    pub fn sort(mut self, sort: i32) -> Self {
        self.sort = Some(sort);
        self
    }

    /// Splits the search into words, each of which a record must match, whether or not the table
    /// splits its own search.
    pub fn split_search_terms(mut self) -> Self {
        self.split_terms = Some(true);
        self
    }

    /// Searches for the search as a whole, whether or not the table splits its own search.
    pub fn without_split_search_terms(mut self) -> Self {
        self.split_terms = Some(false);
        self
    }

    /// Puts the records that hold the whole search in a column first, then those with a column that
    /// starts with it.
    pub fn rank_results(mut self) -> Self {
        self.is_ranked = true;
        self
    }

    /// Whether the search puts the closest records first.
    pub fn is_ranked(&self) -> bool {
        self.is_ranked
    }

    /// How many records the search returns at most.
    pub fn limit(&self) -> u64 {
        self.results_limit
    }

    /// The resource's place among the searched resources, if it sets one.
    pub fn sort_order(&self) -> Option<i32> {
        self.sort
    }

    /// The table that the search matches its terms as, from `table`, the table that the user sees:
    /// its term splitting, unless the search sets its own or the panel's `search` is one phrase, and its search mode.
    pub fn table(&self, table: &TableSpec, search: SearchText<'_>) -> TableSpec {
        let mut table = table.clone();
        table.split_search_terms = self
            .split_terms
            .unwrap_or(table.split_search_terms && !search.is_phrase);
        table
    }

    /// The columns that the search looks in for a user who sees `table`: all of them but a column
    /// that the table withholds from the user, such as one whose `visible_when` they don't pass, so
    /// that which records match never tells its value.
    pub fn columns_for(&self, table: &TableSpec) -> Vec<GlobalSearchColumn> {
        self.columns
            .iter()
            .filter(|column| !table.withholds_searched(&column.table_name(), column.relation))
            .copied()
            .collect()
    }

    /// The columns of `table`'s full-text index that the search matches its terms in, for a user who
    /// sees `table`: those of [`TableSpec::full_text_columns`], in the table's order, when the search's
    /// own text columns of the model are those same columns. `is_text` tells a text column of the
    /// model, and a column [`without_search_folding`](crate::table::TextColumn::without_search_folding)
    /// is no column of the index.
    ///
    /// None when the table's list can't read the index for the user, or when the search's text
    /// columns are others, whose terms then match as
    /// [`SearchMode::Contains`](crate::table::SearchMode::Contains) does: an index covers
    /// one list of columns, which MySQL and MariaDB match only whole.
    pub fn full_text_columns(&self, table: &TableSpec, is_text: impl Fn(&str) -> bool) -> Option<Vec<&'static str>> {
        let index = table.full_text_columns()?;
        let texts: Vec<&'static str> = self
            .columns_for(table)
            .iter()
            .filter(|column| column.relation.is_none() && is_text(column.name) && table.is_search_folded(column.name))
            .map(GlobalSearchColumn::name)
            .collect();
        let is_index = !index.is_empty()
            && texts.iter().all(|name| index.contains(name))
            && index.iter().all(|name| texts.contains(name));
        is_index.then(|| index.to_vec())
    }

    /// The URL `actions` of the results that `user` may see, by each one's
    /// [`visible_for`](UrlAction::visible_for) ability.
    ///
    /// # Errors
    ///
    /// When an ability fails, and a `500` when one checks another user than `user`.
    pub async fn visible_actions<M: Send + Sync + 'static, U: Send + Sync + 'static>(
        &self,
        actions: Vec<UrlAction<M>>,
        user: &U,
    ) -> laravel::Result<Vec<UrlActionSpec>> {
        let mut visible = Vec::with_capacity(actions.len());
        for action in actions.into_iter().map(UrlAction::into_spec) {
            if action.is_visible_for(user).await? {
                visible.push(action);
            }
        }
        Ok(visible)
    }

    /// The result of `record` titled `title`, at `custom`, the resource's own URL for it, or else at
    /// `page`, the URL of the page that the policy lets the user open, with the `details` and the URL
    /// `actions` the resource gives it. None without either URL, or when the custom one has a scheme
    /// that the panel doesn't link to, which is reported, as the record's resource has a bug.
    pub fn result(
        &self,
        record: &ErasedRecord<'_>,
        title: String,
        (page, custom): (Option<String>, Option<String>),
        details: Vec<(Label, String)>,
        actions: &[UrlActionSpec],
    ) -> Option<schema::GlobalSearchResult> {
        let url = match custom {
            None => page?,
            Some(url) if is_safe_url(&url) => url,
            Some(_) => {
                laravel::report(laravel::Error::msg(format!(
                    "the `global_search_result_url` of the resource `{}` returned a URL whose scheme the panel \
                     doesn't link to, so the record isn't a result",
                    record.resource(),
                )));
                return None;
            }
        };
        Some(schema::GlobalSearchResult {
            title,
            url,
            details: details
                .into_iter()
                .map(|(label, value)| schema::GlobalSearchResultDetail {
                    label: label.text(),
                    value,
                })
                .collect(),
            actions: actions
                .iter()
                .filter_map(|action| {
                    let entry = action.on_record(record)?;
                    Some(schema::GlobalSearchResultAction {
                        name: entry.action.name,
                        label: entry.action.label,
                        url: entry.state?.url?,
                        open_url_in_new_tab: entry.action.open_url_in_new_tab,
                    })
                })
                .collect(),
        })
    }
}

// One slow table never holds the palette's results back.
const BUDGET: Duration = Duration::from_secs(2);

// A panel of many searchable resources leaves the database's pool to the other requests.
const CONCURRENCY: usize = 4;

const MAX_LENGTH: usize = 1_000;

pub(crate) fn search_term(query: &str) -> String {
    form_urlencoded::parse(query.as_bytes())
        .find(|(key, _)| key == "search")
        .map(|(_, value)| asked_text(&value).chars().take(MAX_LENGTH).collect::<String>())
        .map(|search| search.trim_end().to_owned())
        .unwrap_or_default()
}

pub(crate) async fn groups<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    search: &str,
    resources: Vec<&Arc<dyn Resource<U>>>,
    with_providers: bool,
) -> laravel::Result<Vec<GlobalSearchResultGroup>> {
    let deadline = Instant::now() + BUDGET;
    let text = panel.search_text(search);
    let found = task::map(resources, CONCURRENCY, async |resource: &Arc<dyn Resource<U>>| {
        let Some(searchable) = resource.global_search() else {
            return Ok(None);
        };
        let found = match resource.identity().parent_model() {
            None => searchable.search(user, text),
            Some(_) => match panel.parent_of(&**resource) {
                Some(parent) => searchable.search_nested(user, text, &**parent),
                None => return Ok(None),
            },
        };
        let left = deadline.saturating_duration_since(Instant::now());
        match task::timeout(left, found).await {
            Ok(group) => group,
            Err(_) => {
                tracing::warn!(
                    resource = resource.identity().slug(),
                    "the global search left out a resource whose query ran over its budget"
                );
                Ok(None)
            }
        }
    })
    .await?;
    let providers = panel
        .features
        .global_search
        .as_ref()
        .filter(|_| with_providers)
        .map(|search| search.providers.as_slice())
        .unwrap_or_default();
    let provided = task::map(providers.iter(), CONCURRENCY, async |provider| -> laravel::Result<_> {
        let left = deadline.saturating_duration_since(Instant::now());
        let id = provider.id();
        match task::timeout(left, provider.results(user, search)).await {
            Ok(results) => Ok(Some(GlobalSearchResultGroup {
                resource: None,
                provider: Some(id.to_owned()),
                label: provider.label().text(),
                all_results_url: None,
                results: safe_results(id, results?),
            })),
            Err(_) => {
                tracing::warn!(
                    provider = id,
                    "the global search left out a provider whose search ran over its budget"
                );
                Ok(None)
            }
        }
    })
    .await?;
    Ok(found
        .into_iter()
        .chain(provided)
        .flatten()
        .filter(|group| !group.results.is_empty())
        .collect())
}

// A resource registered more than once is searched in its first registration alone, so that a record shows once.
pub(crate) fn searched<U>(panel: &AnyPanel<U>) -> Vec<&Arc<dyn Resource<U>>> {
    let mut resources: Vec<_> = panel
        .resources
        .iter()
        .filter(|resource| resource.global_search().is_some())
        .filter(|resource| {
            panel
                .resource_slugs
                .values()
                .any(|slug| slug == resource.identity().slug())
        })
        .collect();
    resources.sort_by_key(|resource| {
        resource
            .global_search()
            .and_then(|search| search.global_search_sort())
            .unwrap_or(0)
    });
    resources
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model_column::fixtures::{Post, User};
    use crate::ready::ready;
    use crate::table::{SearchMode, Table, TextColumn};

    fn search() -> GlobalSearch {
        GlobalSearch::new([
            GlobalSearchColumn::new(Post::TITLE),
            GlobalSearchColumn::new(Post::BODY),
            GlobalSearchColumn::relationship(Post::user, "user", User::NAME),
        ])
    }

    #[test]
    fn a_column_names_its_relation() {
        let author = GlobalSearchColumn::relationship(Post::user, "user", User::NAME);
        assert_eq!((author.name(), author.relation()), ("name", Some("user")));
        assert_eq!(author.table_name(), "user__name");
        assert_eq!(GlobalSearchColumn::new(Post::TITLE).table_name(), "title");
    }

    struct Viewer {
        is_editor: bool,
    }

    fn view_body(viewer: &Viewer) -> bool {
        viewer.is_editor
    }

    #[test]
    fn a_column_that_the_table_withholds_from_the_user_is_not_searched() {
        let table = Table::<Post>::new().columns((
            TextColumn::new(Post::TITLE),
            TextColumn::new(Post::BODY).visible_for(view_body),
        ));
        let table = TableSpec::from(table);
        let names = |viewer: Viewer| -> Vec<&str> {
            let table = ready(table.for_user(Some(&viewer))).unwrap();
            search()
                .columns_for(&table)
                .iter()
                .map(GlobalSearchColumn::name)
                .collect()
        };
        assert_eq!(names(Viewer { is_editor: true }), ["title", "body", "name"]);
        assert_eq!(names(Viewer { is_editor: false }), ["title", "name"]);
    }

    #[test]
    fn a_related_record_is_not_searched_without_its_foreign_key() {
        let mut table = TableSpec::from(Table::<Post>::new().columns((TextColumn::new(Post::TITLE),)));
        table.foreign_keys = vec![("user", "user_id")];
        let names = |table: TableSpec| {
            search()
                .columns_for(&table)
                .iter()
                .map(GlobalSearchColumn::name)
                .collect::<Vec<_>>()
        };
        assert_eq!(names(table.clone().withholding(&["body"])), ["title", "name"]);
        assert_eq!(names(table.withholding(&["user_id"])), ["title", "body"]);
    }

    #[test]
    fn a_full_text_index_is_read_only_over_the_columns_it_covers() {
        let is_text = |name: &str| name != "id";
        let title = GlobalSearchColumn::new(Post::TITLE);
        let body = GlobalSearchColumn::new(Post::BODY);
        let id = GlobalSearchColumn::new(Post::ID);
        let author = GlobalSearchColumn::relationship(Post::user, "user", User::NAME);
        let table = |body: TextColumn<Post, Option<String>>, mode| {
            let mut table: TableSpec = Table::<Post>::new()
                .columns((TextColumn::new(Post::TITLE).searchable(), body))
                .searchable((Post::ID,))
                .search_mode(mode)
                .into();
            table.index_full_text(is_text);
            table
        };
        let full_text = || table(TextColumn::new(Post::BODY).searchable(), SearchMode::FullText);
        let index = |columns: &[GlobalSearchColumn], table: &TableSpec| {
            GlobalSearch::new(columns.iter().copied()).full_text_columns(table, is_text)
        };

        // The index's columns, in the table's order, beside the search's key and relationship.
        assert_eq!(
            index(&[body, id, author, title], &full_text()),
            Some(vec!["title", "body"])
        );
        // Fewer text columns than the index holds is a column list that MySQL has no index for.
        assert_eq!(index(&[title, author], &full_text()), None);
        assert_eq!(index(&[id, author], &full_text()), None);
        assert_eq!(
            index(
                &[title, body],
                &table(TextColumn::new(Post::BODY).searchable(), SearchMode::Contains)
            ),
            None
        );
        // A column that the search doesn't fold matches its exact text, outside the index.
        let exact = table(
            TextColumn::new(Post::BODY).searchable().without_search_folding(),
            SearchMode::FullText,
        );
        assert_eq!(index(&[title, body], &exact), Some(vec!["title"]));
        // A column of the index withheld from the user leaves them a search over fewer columns than
        // the index covers, which matches as `Contains` does, as their list's does.
        let withheld = table(
            TextColumn::new(Post::BODY).searchable().visible_for(view_body),
            SearchMode::FullText,
        );
        let guest = ready(withheld.for_user(Some(&Viewer { is_editor: false }))).unwrap();
        assert_eq!(index(&[title, body], &guest), None);
        let editor = ready(withheld.for_user(Some(&Viewer { is_editor: true }))).unwrap();
        assert_eq!(index(&[title, body], &editor), Some(vec!["title", "body"]));
    }

    #[test]
    fn the_search_splits_its_terms_as_the_table_unless_it_says_otherwise() {
        let table = || TableSpec::from(Table::<Post>::new().without_split_search_terms());
        let typed = |is_phrase| SearchText {
            text: "rust release",
            is_phrase,
        };
        let words = TableSpec::from(Table::<Post>::new());
        assert_eq!(
            search().table(&table(), typed(false)).search_terms("rust release"),
            ["rust release"]
        );
        assert_eq!(
            search().table(&words, typed(false)).search_terms("rust release"),
            ["rust", "release"]
        );
        assert_eq!(
            search().table(&words, typed(true)).search_terms("rust release"),
            ["rust release"]
        );
        let split = search().split_search_terms().table(&table(), typed(true));
        assert_eq!(split.search_terms("rust \"release notes\""), ["rust", "release notes"]);
        assert_eq!(search().limit(), RESULTS_LIMIT);
        assert_eq!(search().results_limit(3).sort(2).sort_order(), Some(2));
    }

    #[test]
    fn a_custom_url_with_a_script_scheme_drops_the_result() {
        let result = |custom: Option<&str>| {
            search().result(
                &ErasedRecord::new("posts", &Post),
                "Hello".into(),
                (Some("/admin/posts/1/edit".into()), custom.map(str::to_owned)),
                vec![("Author".into(), "Ann".into())],
                &[],
            )
        };
        let page = result(None).unwrap();
        assert_eq!(page.url, "/admin/posts/1/edit");
        assert_eq!(page.details[0].label, "Author");
        assert_eq!(
            result(Some("https://forge.example/hello")).unwrap().url,
            "https://forge.example/hello"
        );
        assert_eq!(result(Some("javascript:alert(1)")), None);
        let without_a_page = |custom: Option<&str>| {
            let urls = (None, custom.map(str::to_owned));
            search().result(
                &ErasedRecord::new("posts", &Post),
                "Hello".into(),
                urls,
                Vec::new(),
                &[],
            )
        };
        assert_eq!(without_a_page(None), None);
        assert_eq!(without_a_page(Some("/blog/hello")).unwrap().url, "/blog/hello");
    }

    #[test]
    fn an_action_carries_its_label_and_safe_url_alone() {
        let actions = [
            UrlAction::<Post>::new("View on blog")
                .url_with(|_| "https://forge.example/hello".to_owned())
                .open_url_in_new_tab(),
            UrlAction::<Post>::new("Unsafe").url_with(|_| "javascript:alert(1)".to_owned()),
            UrlAction::<Post>::new("Hidden")
                .url_with(|_| "/hidden".to_owned())
                .visible_with(|_| false),
        ]
        .map(UrlAction::into_spec);
        let result = search()
            .result(
                &ErasedRecord::new("posts", &Post),
                "Hello".into(),
                (Some("/p".into()), None),
                Vec::new(),
                &actions,
            )
            .unwrap();
        assert_eq!(
            result.actions,
            [schema::GlobalSearchResultAction {
                name: "view-on-blog".into(),
                label: "View on blog".into(),
                url: "https://forge.example/hello".into(),
                open_url_in_new_tab: true,
            }]
        );
    }

    #[test]
    fn the_search_term_is_trimmed_and_cut_to_a_thousand_characters() {
        assert_eq!(search_term("search=%20rust%20release%20"), "rust release");
        assert_eq!(search_term("page=2"), "");
        assert_eq!(search_term("search=+++"), "");
        let long = format!("search={}", "a".repeat(1_200));
        assert_eq!(search_term(&long).chars().count(), MAX_LENGTH);
        let cut = format!("search={}%20b", "a".repeat(999));
        assert_eq!(search_term(&cut), "a".repeat(999), "the cut leaves no trailing space");
    }
}
