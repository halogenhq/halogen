mod support;

use halogen::table::{SelectFilter, Table, TextColumn};
use support::Post;

// The column of a relationship, and the title of its filter, is a column of the related model, `User`.
fn main() {
    let _ = Table::<Post>::new()
        .columns((TextColumn::relationship(Post::user, Post::title),))
        .filters((SelectFilter::relationship(Post::user, Post::title),));
}
