mod support;

use support::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, user = User)]
impl halogen::ResourceHooks for PostResource {
    fn record_title(post: &Post) -> String {
        post.title.clone()
    }
}

fn main() {}
