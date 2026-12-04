mod support;

use halogen::macro_support::BoxFuture;
use halogen::json::Value;
use halogen::widgets::{Aggregate, Aggregates, Interval, Stat};
use laravel::time::civil::Date;

support::model!(Post { title: String, views: i32 });

impl Aggregates for Post {
    fn query() -> Vec<&'static str> {
        Vec::new()
    }

    fn aggregate(_: Vec<&'static str>, _: Aggregate) -> BoxFuture<'static, Value> {
        unimplemented!()
    }

    fn trend(
        _: Vec<&'static str>,
        _: Aggregate,
        _: &'static str,
        _: Interval,
        _: Date,
        _: Date,
    ) -> BoxFuture<'static, Vec<(Date, f64)>> {
        unimplemented!()
    }
}

fn main() {
    let _ = Stat::sum(Post::views);
    let _ = Stat::sum(Post::title);
}
