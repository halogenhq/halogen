mod support;

use halogen::table::{Table, TernaryFilter};

support::model!(Post { id: i64, title: String });

fn main() {
    let _ = Table::<Post>::new().filters([TernaryFilter::make(Post::title)]);
}
