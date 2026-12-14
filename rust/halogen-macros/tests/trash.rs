//! The trash that a resource's generated scopes keep its records out of, through `halogen`: a
//! model's records outside it unless a `TrashedFilter` asks, and every record of a model that keeps
//! none.

use halogen::macro_support::{trashed_scope, untrashed};
use halogen::table::Trashed;
use laravel::db::Builder;
use laravel::model::model;
use laravel::time::Timestamp;

/// A comment that its moderators put in the trash.
#[model]
pub struct Comment {
    pub id: i64,
    pub body: String,
    pub deleted_at: Option<Timestamp>,
}

fn same(scoped: Builder<Comment>, expected: Builder<Comment>) {
    assert_eq!(format!("{scoped:?}"), format!("{expected:?}"));
}

#[test]
fn a_model_with_a_trash_keeps_its_records_out_of_it_unless_a_filter_asks() {
    let trash = Some(Comment::deleted_at);
    let outside = || Comment::query().filter(Comment::deleted_at.is_null());
    same(untrashed(Comment::query(), trash), outside());
    same(trashed_scope(Comment::query(), trash, None), outside());
    same(
        trashed_scope(Comment::query(), trash, Some(Trashed::With)),
        Comment::query(),
    );
    same(
        trashed_scope(Comment::query(), trash, Some(Trashed::Only)),
        Comment::query().filter(Comment::deleted_at.is_not_null()),
    );
}

#[test]
fn a_model_without_a_trash_has_every_record() {
    same(untrashed(Comment::query(), None), Comment::query());
    for trashed in [None, Some(Trashed::With), Some(Trashed::Only)] {
        same(trashed_scope(Comment::query(), None, trashed), Comment::query());
    }
}

#[test]
fn a_create_sets_every_column_but_the_key_and_the_optional_ones() {
    assert_eq!(halogen::macro_support::required_columns::<Comment>(), ["body"]);
}
