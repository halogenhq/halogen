mod support;

use halogen::Color;
use halogen::table::{IconColumn, Table};

support::model!(Post { id: i64, title: String, featured: Option<bool> });

fn main() {
    let _ = Table::<Post>::new().columns((
        IconColumn::new(Post::title).boolean(),
        IconColumn::new(Post::featured).true_color(Color::Info),
    ));
}
