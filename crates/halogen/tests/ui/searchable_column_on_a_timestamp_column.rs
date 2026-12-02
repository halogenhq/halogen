mod support;

use halogen::table::{Table, TextColumn};
use laravel::time::Timestamp;

support::model!(Post { id: i64, created_at: Timestamp });

fn main() {
    let _ = Table::<Post>::new().columns([TextColumn::new(Post::created_at).date_time().searchable()]);
}
