mod support;

use halogen::form::{Checkbox, Form, Radio, Select, Toggle, ToggleButtons};

support::model!(Post { title: String, featured: Option<bool> });

fn main() {
    let _ = Form::<Post>::new().components((
        Toggle::new(Post::title),
        Checkbox::new(Post::title),
        Checkbox::new(Post::featured),
        Radio::new(Post::title).boolean(),
        Select::new(Post::title).boolean(),
        ToggleButtons::new(Post::title).boolean(),
    ));
}
