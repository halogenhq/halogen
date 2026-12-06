mod support;

use halogen::json::Value;
use halogen::macro_support::BoxFuture;
use halogen::widgets::{Aggregate, Aggregates, Interval, PartitionLabels, Stat, TrendRow};
use laravel::time::Timestamp;

support::model!(Post { title: String, views: i32 });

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

    fn query() -> Vec<&'static str> {
        Vec::new()
    }

    fn within(query: Vec<&'static str>, _: &'static str, _: Timestamp, _: Timestamp) -> Vec<&'static str> {
        query
    }

    fn aggregate(_: Vec<&'static str>, _: Aggregate) -> BoxFuture<'static, Value> {
        unimplemented!()
    }

    fn trend(
        _: Vec<&'static str>,
        _: Aggregate,
        _: &'static str,
        _: Interval,
        _: Timestamp,
        _: Timestamp,
    ) -> BoxFuture<'static, Vec<TrendRow>> {
        unimplemented!()
    }

    fn partition(
        _: Vec<&'static str>,
        _: Aggregate,
        _: &'static str,
        _: PartitionLabels,
    ) -> BoxFuture<'static, Vec<(String, f64)>> {
        unimplemented!()
    }
}

fn main() {
    let _ = Stat::sum(Post::views);
    let _ = Stat::sum(Post::title);
}
