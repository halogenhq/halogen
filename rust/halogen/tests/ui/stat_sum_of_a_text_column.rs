use std::marker::PhantomData;

use halogen::ModelColumn;
use halogen::json::Value;
use halogen::macro_support::{BoxFuture, HasQuery};
use halogen::widgets::{
    Aggregate, AggregateQuery, Aggregates, GroupRow, Interval, PartitionLabels, Stat, TrendRow, Within,
};
use laravel::db::Decode;
use laravel::time::Timestamp;

/// A stand-in model, whose columns' constants have the shape of `laravel::model::Column<M, T>`.
pub struct Post;

pub struct Column<T>(&'static str, PhantomData<fn() -> T>);

impl Post {
    pub const TITLE: Column<String> = Column("title", PhantomData);
    pub const VIEWS: Column<i32> = Column("views", PhantomData);
}

impl<T> ModelColumn<Post> for Column<T> {
    type Value = T;

    fn name(&self) -> &'static str {
        self.0
    }
}

/// A query of the posts.
pub struct Posts;

impl HasQuery for Post {
    type Query = Posts;
}

impl AggregateQuery for Posts {
    type Model = Post;
}

impl Aggregates for Post {
    fn model_name() -> &'static str {
        "Post"
    }

    fn table() -> &'static str {
        "posts"
    }

    fn key() -> &'static str {
        "id"
    }

    fn aggregate(_: Posts, _: Aggregate, _: Option<Within>) -> BoxFuture<'static, Value> {
        unimplemented!()
    }

    fn trend(
        _: Posts,
        _: Aggregate,
        _: &'static str,
        _: Interval,
        _: Timestamp,
        _: Timestamp,
    ) -> BoxFuture<'static, Vec<TrendRow>> {
        unimplemented!()
    }

    fn partition(
        _: Posts,
        _: Aggregate,
        _: &'static str,
        _: PartitionLabels,
    ) -> BoxFuture<'static, Vec<(String, f64)>> {
        unimplemented!()
    }
    fn group<K: Decode + Send + 'static>(
        _: Posts,
        _: Aggregate,
        _: &'static str,
    ) -> BoxFuture<'static, Vec<GroupRow<K>>> {
        unimplemented!()
    }
}

fn main() {
    let _ = Stat::of(Posts).sum(Post::VIEWS);
    let _ = Stat::of(Posts).sum(Post::TITLE);
}
