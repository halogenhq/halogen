mod support;

use halogen::entries::Infolist;
use support::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, user = User, representation = Post)]
impl halogen::ResourceHooks for PostResource {
    fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
        infolist
    }
}

fn main() {}
