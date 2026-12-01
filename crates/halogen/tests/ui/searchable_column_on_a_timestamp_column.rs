mod support;

use halogen::table::{DateColumn, Table};
use laravel::time::Timestamp;

support::model!(Post { id: i64, created_at: Timestamp });

fn main() {
    let _ = Table::<Post>::new().columns([DateColumn::make(Post::created_at).searchable()]);
}
