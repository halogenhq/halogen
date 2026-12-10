mod support;

use halogen::entries::{ColorEntry, Infolist};

support::model!(Category { color: Option<String>, featured: bool });

fn main() {
    let _ = Infolist::<Category>::new().components((ColorEntry::new(Category::color).copyable(),));
    let _ = Infolist::<Category>::new().components((ColorEntry::new(Category::featured),));
}
