mod support;

use halogen::form::{Form, Money, Pattern, TextInput};

support::model!(Meetup { title: String, price: i64 });

fn main() {
    let money = Money {
        thousands: ',',
        decimal: '.',
        precision: 0,
    };
    let _ = Form::<Meetup>::new().components((
        TextInput::new(Meetup::price).mask(money),
        TextInput::new(Meetup::title).mask(Pattern::new("99-99")),
        TextInput::new(Meetup::title).mask(money),
        TextInput::new(Meetup::price).mask(Pattern::new("99-99")),
    ));
}
