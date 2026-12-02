mod support;

use halogen::table::{Table, TextColumn};
use support::Post;

// A table can neither sort nor search by whether a relation relates any record.
fn main() {
    let _ = Table::<Post>::new().columns((TextColumn::exists(Post::user).sortable(),));
}
