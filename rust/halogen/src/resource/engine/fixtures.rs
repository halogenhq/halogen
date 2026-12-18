use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::columns::{ColumnFact, ColumnType, Searched};
use super::model::ModelFacts;
use super::relations::RelationFact;

#[model]
pub(in crate::resource) struct Author {
    pub id: i64,
    pub name: String,
}

#[model]
pub(in crate::resource) struct Article {
    pub id: i64,
    pub author_id: i64,
    pub title: Option<String>,
    pub votes: i64,
    pub is_featured: bool,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub author: BelongsTo<Author>,
}

// Of an article, whose `body` no declaration names.
pub(in crate::resource) fn articles() -> ModelFacts {
    let votes = {
        use super::columns::{TypedColumn as _, ValueColumnType as _};
        let of = &ColumnType::of(&Article::votes);
        ColumnFact::new("votes", false, of.literal(), of.search())
    };
    let title = ColumnFact::new("title", true, super::conditions::untyped, Searched::Text);
    ModelFacts::of(Article::query)
        .columns(vec![votes, title])
        .relations(vec![RelationFact::new("author", Article::author, Some(Author::query))])
}
