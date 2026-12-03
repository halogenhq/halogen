mod support;

use halogen::entries::{ImageEntry, Infolist};

support::model!(Post { cover: Option<String> });

fn main() {
    let _ = Infolist::<Post>::new().components((
        ImageEntry::new(Post::cover).alt("The post's cover"),
        ImageEntry::new(Post::cover).decorative().circular(),
    ));
    let _ = Infolist::<Post>::new().components((ImageEntry::new(Post::cover).circular(),));
}
