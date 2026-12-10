mod support;

use halogen::table::{Table, TextColumn};

support::model!(Post { id: i64, title: String });

// A tuple holds up to 32 columns: the 33rd goes in another `.columns(..)`.
fn main() {
    let c = || TextColumn::new(Post::title);
    let _ = Table::<Post>::new().columns((
        c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(),
        c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(), c(),
    ));
}
