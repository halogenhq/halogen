// A bridge implemented on the relation rather than on the model. `AsRef<Post>` stands for a
// `halogen` trait `HasRelation<Post>`: both are foreign to the host, with the model as parameter.
use app::models::Post;

impl<R: laravel::model::Relation<Post>> AsRef<Post> for R {
    fn as_ref(&self) -> &Post {
        unreachable!()
    }
}

fn main() {}
