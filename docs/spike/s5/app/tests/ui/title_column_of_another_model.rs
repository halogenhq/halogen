use app::models::Post;
use halogen_relations::{SelectFilter, Table};

fn main() {
    let _ = Table::<Post>::new().filters([SelectFilter::relationship(Post::user, Post::title)]);
}
