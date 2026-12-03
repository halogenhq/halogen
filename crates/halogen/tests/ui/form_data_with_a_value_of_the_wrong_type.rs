mod support;

use halogen::testing::FormData;

support::model!(Post { id: i64, title: String, published: bool });

fn main() {
    let _ = FormData::<Post>::new().set(Post::published, "yes");
}
