mod support;

use halogen::HasRelation;
use halogen::global_search::GlobalSearchColumn;

support::model!(Post { id: i64, user_id: i64, title: String });
support::model!(User { id: i64, name: String });

/// What a relation method returns, as laravel-rust's `Builder<N>` does.
pub struct Query<N>(std::marker::PhantomData<N>);

impl Post {
    pub fn user(&self) -> Query<User> {
        Query(std::marker::PhantomData)
    }
}

impl<R: Fn(&Post) -> Query<N>, N: 'static> HasRelation<R> for Post {
    type Related = N;
}

fn main() {
    // `(Post::user, Post::title)`: the column of a related record is the related model's.
    let _ = GlobalSearchColumn::relationship::<Post, _, _, _>(Post::user, "user", Post::title);
}
