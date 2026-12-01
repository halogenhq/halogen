mod support;

use halogen::table::{Table, TextColumn};

support::model!(Post { id: i64, title: String });

fn main() {
    let _ = Table::<Post>::new().columns([TextColumn::make(Post::id).searchable()]);
}
