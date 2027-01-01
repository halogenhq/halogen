//! The attributes that `#[halogen::resource]` declares that its pages receive of a record (D11).

#[path = "ui/support/mod.rs"]
mod support;

mod models {
    pub use super::support::User;
}

use halogen::entries::TextEntry;
use halogen::form::{Form, Select, TextInput, Textarea};
use halogen::macro_support::ResourceCapabilities;
use halogen::table::{Group, IconColumn, SearchMode, SelectFilter, Table, TernaryFilter, TextColumn};
use laravel::auth::policy;
use laravel::model::{BelongsTo, HasMany, model};
use serde_json::{Map, Value, json};
use support::{Category, CategoryPolicy, Post, PostPolicy, User, UserPolicy};

#[halogen::resource(model = Post, policy = PostPolicy, record_title_attribute = Post::title)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            Select::relationship(Post::user_id, User::name).required(),
            TextInput::new(Post::title).required(),
            Textarea::new(Post::body),
            TextEntry::new(Post::created_at),
            TextEntry::computed("notice", |_| "Shown as it is."),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((TextColumn::new(Post::published_at).date_time(),))
            .filters((
                TernaryFilter::new(Post::published),
                SelectFilter::relationship(Post::user, User::name),
            ))
    }
}

#[halogen::resource(model = User, policy = UserPolicy)]
impl halogen::ResourceHooks for UserResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((
            TextInput::new(User::name).required(),
            TextInput::new(User::password).password().required(),
        ))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name),))
    }
}

/// Found by its slug, which the form shows too.
#[halogen::resource(model = Category, policy = CategoryPolicy)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required(),
            TextInput::new(Category::slug).required(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}

#[halogen::resource(model = Post, policy = PostPolicy)]
impl halogen::ResourceHooks for IndirectColumnResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        let published = Post::published;
        table.columns((IconColumn::new(published).boolean(),))
    }
}

/// A post as its model serializes it.
fn post() -> Value {
    json!({
        "id": 1,
        "user_id": 2,
        "title": "Hello",
        "body": "Long text",
        "published": false,
        "published_at": null,
        "created_at": "2026-12-02T10:00:00Z",
        "updated_at": "2026-12-02T11:00:00Z",
    })
}

/// The attributes of `record` that a page receives, of those that `names` names.
fn shown(record: &Value, names: &[&str]) -> Value {
    Value::Object(halogen::macro_support::attributes_of(record, names, Map::new()).unwrap())
}

// Each starts with the line of its part, which moves with the test.
fn unplaced(problems: &[String]) -> Vec<&str> {
    let of = |problem: &String| {
        problem
            .split_once(".rs:")
            .and_then(|(_, rest)| rest.split_once(": "))
            .is_some()
    };
    assert!(problems.iter().all(of), "{problems:?}");
    problems
        .iter()
        .filter_map(|problem| Some(problem.split_once(": ")?.1))
        .collect()
}

#[test]
fn a_list_row_may_carry_the_route_key_the_title_and_the_shown_columns_alone() {
    let row = shown(&post(), PostResource::INDEX_KEYS);
    assert_eq!(row, json!({ "id": 1, "title": "Hello", "published_at": null }));
}

#[test]
fn an_edit_record_has_exactly_the_attributes_that_the_form_fields_show() {
    let posts = PostResource::new();
    // The form adds the values of its entries, whose columns the record leaves out.
    assert_eq!(
        shown(&post(), posts.0.edit_attributes.as_deref().unwrap()),
        json!({ "id": 1, "user_id": 2, "title": "Hello", "body": "Long text" })
    );
}

#[test]
fn an_edit_record_has_no_password() {
    let users = UserResource::new();
    let user = json!({ "id": 1, "name": "Ann", "password": "$2y$12$hash" });
    assert_eq!(
        shown(&user, users.0.edit_attributes.as_deref().unwrap()),
        json!({ "id": 1, "name": "Ann" })
    );
    let row = shown(&user, UserResource::INDEX_KEYS);
    assert_eq!(row, json!({ "id": 1, "name": "Ann" }));
}

#[test]
fn a_row_has_the_model_route_key() {
    let categories = CategoryResource::new();
    let category = json!({ "id": 7, "name": "News", "slug": "news", "status": "draft" });
    let row = shown(&category, CategoryResource::INDEX_KEYS);
    assert_eq!(row, json!({ "slug": "news", "name": "News" }));
    let record = shown(&category, categories.0.edit_attributes.as_deref().unwrap());
    assert_eq!(record, json!({ "slug": "news", "name": "News" }));
}

#[test]
fn a_row_leaves_out_what_the_model_does_not_serialize() {
    let row = shown(&json!({ "id": 1 }), PostResource::INDEX_KEYS);
    assert_eq!(row, json!({ "id": 1 }));
}

#[test]
fn a_shown_column_must_be_written_as_a_column_of_the_model() {
    assert_eq!(
        unplaced(IndirectColumnResource::new().schema().problems()),
        [
            "IndirectColumnResource can't show `published` on the list page: write its column as `Post::published` in \
          `table()`"
        ]
    );
}

/// An article with an author and replies, which the relation columns below show.
#[model]
pub struct Article {
    pub id: i64,
    pub user_id: i64,
    pub title: String,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub replies: HasMany<Reply>,
}

#[model]
pub struct Reply {
    pub id: i64,
    pub article_id: i64,
    pub votes: i32,
    pub rating: Option<f64>,
}

pub struct ArticlePolicy;

#[policy]
impl ArticlePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _article: &Article) -> bool {
        true
    }

    pub fn delete(_user: &User, _article: &Article) -> bool {
        true
    }
}

#[halogen::resource(model = Article, policy = ArticlePolicy)]
impl halogen::ResourceHooks for ArticleResource {
    fn form(form: Form<Article>) -> Form<Article> {
        form
    }

    fn table(table: Table<Article>) -> Table<Article> {
        table.columns((
            TextColumn::new(Article::title),
            TextColumn::relationship(Article::user, User::name)
                .label("Author")
                .sortable()
                .searchable(),
            TextColumn::count(Article::replies).sortable(),
            TextColumn::exists(Article::replies),
            TextColumn::sum(Article::replies, Reply::votes),
            TextColumn::avg(Article::replies, Reply::rating),
            TextColumn::max(Article::replies, Reply::rating),
            TextColumn::min(Article::replies, Reply::votes),
            TextColumn::computed("shouted", |article: &Article| article.title.to_uppercase()),
        ))
    }
}

#[test]
fn relation_columns_are_named_after_their_relations_and_reach_the_list() {
    let articles = ArticleResource::new();
    // A computed column is no attribute of the record: the row gets its value beside them.
    let names = ArticleResource::INDEX_KEYS;
    assert_eq!(
        names,
        [
            "id",
            "title",
            "user__name",
            "replies_count",
            "replies_exists",
            "replies_sum_votes",
            "replies_avg_rating",
            "replies_max_rating",
            "replies_min_votes",
        ]
    );
    assert_eq!(articles.0.table.searchable_columns(), ["user__name"]);
    assert_eq!(articles.0.table.sortable_columns(), ["user__name", "replies_count"]);

    let record = json!({
        "id": 1,
        "user_id": 2,
        "title": "Hello",
        "user": { "id": 2, "name": "Ann" },
    });
    let Value::Object(relations) = json!({
        "user__name": "Ann",
        "replies_count": 3,
        "replies_exists": true,
        "replies_sum_votes": 7,
        "replies_avg_rating": null,
        "replies_max_rating": null,
        "replies_min_votes": 2,
    }) else {
        unreachable!("the relation columns' values are an object");
    };
    assert_eq!(
        Value::Object(halogen::macro_support::attributes_of(&record, names, relations).unwrap()),
        json!({
            "id": 1,
            "title": "Hello",
            "user__name": "Ann",
            "replies_count": 3,
            "replies_exists": true,
            "replies_sum_votes": 7,
            "replies_avg_rating": null,
            "replies_max_rating": null,
            "replies_min_votes": 2,
        })
    );
}

#[halogen::resource(model = Article, policy = ArticlePolicy)]
impl halogen::ResourceHooks for CursorTotalResource {
    fn form(form: Form<Article>) -> Form<Article> {
        form
    }

    fn table(table: Table<Article>) -> Table<Article> {
        table
            .columns((
                TextColumn::count(Article::replies).sortable(),
                TextColumn::sum(Article::replies, Reply::votes).sortable(),
            ))
            .cursor_paginate()
    }
}

#[test]
fn a_cursor_paginated_table_cant_sort_by_a_total() {
    assert_eq!(
        unplaced(CursorTotalResource::new().schema().problems()),
        [
            "CursorTotalResource can't sort by `replies_count`: a cursor-paginated table can't sort by a total of \
          related records. Remove `sortable()` or `cursor_paginate()`",
            "CursorTotalResource can't sort by `replies_sum_votes`: a cursor-paginated table can't sort by a total of \
          related records. Remove `sortable()` or `cursor_paginate()`"
        ]
    );
}

#[halogen::resource(model = Article, policy = ArticlePolicy)]
impl halogen::ResourceHooks for CursorAuthorResource {
    fn form(form: Form<Article>) -> Form<Article> {
        form
    }

    fn table(table: Table<Article>) -> Table<Article> {
        table
            .columns((TextColumn::relationship(Article::user, User::name).sortable(),))
            .cursor_paginate()
    }
}

#[test]
fn a_cursor_paginated_table_sorts_by_a_required_relationships_column() {
    assert!(CursorAuthorResource::new().schema().problems().is_empty());
}

#[halogen::resource(model = Article, policy = ArticlePolicy)]
impl halogen::ResourceHooks for SortedRepliesResource {
    fn form(form: Form<Article>) -> Form<Article> {
        form
    }

    fn table(table: Table<Article>) -> Table<Article> {
        table.columns((TextColumn::relationship(Article::replies, Reply::votes).sortable(),))
    }
}

#[test]
fn a_table_sorts_by_a_related_column_only_through_a_belongs_to_relation() {
    assert_eq!(
        unplaced(SortedRepliesResource::new().schema().problems()),
        [
            "SortedRepliesResource can't sort by `replies__votes`: a table sorts by a related record's column through a \
          `#[belongs_to]` relation, whose foreign key the record holds"
        ]
    );
}

#[halogen::resource(model = Article, policy = ArticlePolicy)]
impl halogen::ResourceHooks for GroupedArticleResource {
    fn form(form: Form<Article>) -> Form<Article> {
        form
    }

    fn table(table: Table<Article>) -> Table<Article> {
        table.columns((TextColumn::new(Article::title),)).groups((
            Group::relationship(Article::user, User::name).collapsible(),
            Group::relationship(Article::replies, Reply::votes),
        ))
    }
}

#[test]
fn a_table_groups_by_a_related_record_only_through_a_belongs_to_relation() {
    let resource = GroupedArticleResource::new();
    let groups = resource.0.table.to_schema().groups;
    let names: Vec<(&str, &str)> = groups
        .iter()
        .map(|group| (group.name.as_str(), group.label.as_str()))
        .collect();
    assert_eq!(names, [("user__name", "User"), ("replies__votes", "Replies")]);
    assert_eq!(
        unplaced(resource.schema().problems()),
        [
            "GroupedArticleResource can't group by `replies__votes`: a table groups by a related record through a \
          `#[belongs_to]` relation, whose foreign key the record holds"
        ]
    );
}

fn reads_bodies(user: Option<&User>) -> bool {
    user.is_some()
}

// A hostile configuration: a full-text index over a body that guests don't see.
#[halogen::resource(model = Post, policy = PostPolicy)]
impl halogen::ResourceHooks for FullTextPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::title).searchable(),
                TextColumn::new(Post::body).searchable().visible_for(reads_bodies),
            ))
            .searchable((Post::id,))
            .search_mode(SearchMode::FullText)
    }
}

/// The output of a future that is ready at once, as a sync ability's check is.
fn ready<T>(future: impl Future<Output = T>) -> T {
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    match std::pin::pin!(future).poll(&mut context) {
        std::task::Poll::Ready(output) => output,
        std::task::Poll::Pending => panic!("the future isn't ready"),
    }
}

#[test]
fn a_full_text_search_matches_as_contains_for_a_user_denied_a_column_of_its_index() {
    let resource = FullTextPostResource::new();
    let guest = ready(resource.0.table.for_user(None::<&User>)).unwrap();
    assert_eq!(guest.searchable_columns(), ["title", "id"]);
    assert_eq!(guest.full_text_columns(), None);
    assert_eq!(guest.to_schema().search_mode, SearchMode::Contains);
    assert!(!guest.orders_by_relevance(Some("rust")));
}
