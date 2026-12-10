mod support;

use halogen::form::{Form, ToggleButtons};
use halogen::schema::Icon;

support::model!(Venue { access: String });

fn main() {
    let _ = Form::<Venue>::new().components((
        ToggleButtons::new(Venue::access)
            .options([("open", "Open")])
            .icons([("open", Icon::Check)])
            .tooltips([("open", "Anyone may come")])
            .hidden_button_labels(),
        ToggleButtons::new(Venue::access)
            .options([("open", "Open")])
            .icons([("open", Icon::Check)])
            .hidden_button_labels(),
    ));
}
