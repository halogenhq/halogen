mod support;

use halogen::testing::FormData;

support::model!(Post { id: i64, title: String });
support::model!(Comment { id: i64, body: String });

fn main() {
    let _ = FormData::<Post>::new().set(Comment::body, "Hi");
}
