mod support;

use halogen::form::{Autocapitalize, ColorPicker, Form, IconPicker, Money, Pattern, PhoneInput, TextInput, Textarea};

support::model!(Post { title: String, published: bool, views: i32, likes: Option<i64> });

fn main() {
    let _ = Form::<Post>::new().components((
        TextInput::new(Post::published),
        Textarea::new(Post::published),
        Textarea::new(Post::likes),
        ColorPicker::new(Post::published),
        IconPicker::new(Post::published),
        PhoneInput::new(Post::published),
        TextInput::new(Post::views).max_length(10),
        TextInput::new(Post::views).password(),
        TextInput::new(Post::views).datalist(["100"]),
        TextInput::new(Post::views).autocapitalize(Autocapitalize::Words),
        TextInput::new(Post::views).mask(Pattern::new("99-99")),
        TextInput::new(Post::title).mask(Money {
            thousands: ',',
            decimal: '.',
            precision: 0,
        }),
    ));
}
