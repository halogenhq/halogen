mod support;

use halogen::form::{Rule, Rules};

support::model!(Post { id: i64, user_id: i64 });

fn main() {
    // A misspelt column doesn't compile, nor does a value of another type than the column's.
    let _ = Rules::<Post>::new().field(Post::usr_id, [Rule::one_of([1])]);
    let _ = Rules::<Post>::new().field(Post::user_id, [Rule::one_of(["1"])]);
}
