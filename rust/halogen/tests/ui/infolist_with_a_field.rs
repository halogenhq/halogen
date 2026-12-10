mod support;

use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Section, TextInput};

support::model!(Post { id: i64, title: String });

fn main() {
    let _ = Infolist::<Post>::new().components((TextEntry::new(Post::id), TextInput::new(Post::title)));
    let _ = Infolist::<Post>::new().components((Section::new("Details").lazy().schema((TextInput::new(Post::title),)),));
}
