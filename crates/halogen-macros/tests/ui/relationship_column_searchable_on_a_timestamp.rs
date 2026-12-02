mod support;

use halogen::table::{Table, TextColumn};
use support::{Post, User};

fn main() {
    let _ = Table::<Post>::new().columns((TextColumn::relationship(Post::user, User::created_at).searchable(),));
}
