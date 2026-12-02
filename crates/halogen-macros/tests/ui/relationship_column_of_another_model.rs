mod support;

use halogen::table::{Table, TextColumn};
use support::Post;

// The column of a relationship is a column of the related model, `User`.
fn main() {
    let _ = Table::<Post>::new().columns((TextColumn::relationship(Post::user, Post::title),));
}
