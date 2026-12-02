//! What `#[halogen::resource]` would generate in the host for the three forms, written by hand. It
//! names only public laravel-rust items: `Relation`, `Relation::Related`, `Relation::exists_where`,
//! `Builder::with_count`, `Model::META` and `Model::Key`. No `__relation` and no foreign key.

use halogen_relations::RelationName;
use laravel::db::Condition;
use laravel::model::{Model, Relation};
use serde_json::Value;

use crate::models::{Post, User};

/// The names of the relations that the resources' builders take, read from their paths.
pub fn relation_names() -> [RelationName; 3] {
    [
        RelationName::new(Post::comments, "comments"),
        RelationName::new(Post::user, "user"),
        RelationName::new(User::posts, "posts"),
    ]
}

/// The condition of `filter[user]=3` for `SelectFilter::relationship(Post::user, User::name)`: the
/// related record has the key 3. None when the value isn't a key of the related model.
///
/// A correlated `exists` on the related key, rather than `user_id = 3`, because the foreign key's
/// name isn't public.
fn related_is<M: Model, R: Relation<M>>(relation: R, value: &Value) -> Option<Condition> {
    let key = halogen::decode_key::<<R::Related as Model>::Key>(value)?;
    Some(relation.exists_where(<R::Related as Model>::META.key.eq(key)))
}

/// The posts list, for `TextColumn::count(Post::comments)` and the `user` filter.
pub async fn posts(user: Option<&Value>) -> laravel::Result<Vec<Post>> {
    let mut query = Post::query().with_count(Post::comments);
    if let Some(condition) = user.and_then(|value| related_is(Post::user, value)) {
        query = query.filter(condition);
    }
    query.get().await
}

/// The `user` filter's options. The macro names `User` from the title's path, `User::name`, and
/// the bound on `SelectFilter::relationship` has checked that `User` is `Post::user`'s related model.
pub async fn user_options() -> laravel::Result<Vec<User>> {
    User::query().order_by(User::name.asc()).limit(1000).get().await
}

/// `RelationManager::new(User::posts)` lists a user's posts through the relation method itself, so
/// it needs no foreign key either.
pub async fn user_posts(user: &User) -> laravel::Result<Vec<Post>> {
    User::posts(user).with_count(Post::comments).get().await
}

/// The manager's create sets the owner's key through the relation's query, so it needs no foreign
/// key either: `Builder::create` on a relation's query fills it.
pub async fn create_user_post(user: &User, title: String) -> laravel::Result<Post> {
    User::posts(user).create().title(title).await
}
