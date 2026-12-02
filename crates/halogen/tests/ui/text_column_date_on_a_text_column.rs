mod support;

use halogen::table::{Table, TextColumn};

support::model!(Post { id: i64, title: String, published: bool });

fn main() {
    let _ = Table::<Post>::new().columns((
        TextColumn::new(Post::title).date(),
        TextColumn::new(Post::published).since(),
    ));
}
