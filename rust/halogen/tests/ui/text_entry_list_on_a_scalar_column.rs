mod support;

use halogen::entries::TextEntry;

support::model!(Post { title: String, tags: Vec<String> });

fn main() {
    let _ = TextEntry::new(Post::tags).list().limit_list(3);
    let _ = TextEntry::new(Post::title).bulleted();
}
