mod support;

use halogen::table::{ImageColumn, Table};

support::model!(Post { cover: Option<String> });

fn main() {
    let _ = Table::<Post>::new().columns((
        ImageColumn::new(Post::cover).alt("The post's cover"),
        ImageColumn::new(Post::cover).decorative().circular(),
    ));
    let _ = Table::<Post>::new().columns((ImageColumn::new(Post::cover).circular(),));
}
