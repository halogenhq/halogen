mod support;

use halogen::table::{SelectFilter, Table};
use support::Post;

// A relationship filter's title is a column of the related model, `User`.
fn main() {
    let _ = Table::<Post>::new().filters((SelectFilter::relationship(Post::user, Post::title),));
}
