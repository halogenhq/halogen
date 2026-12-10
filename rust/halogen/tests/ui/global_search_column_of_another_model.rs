mod support;

use halogen::global_search::GlobalSearchColumn;

support::model!(Post { id: i64, user_id: i64, title: String });
support::model!(User { id: i64, name: String });

fn main() {
    // `globally_searchable_attributes = [User::name]` on the posts' resource: a misspelt or another
    // model's column isn't one the posts' search can look in.
    let _ = GlobalSearchColumn::new::<Post, _>(User::name);
}
