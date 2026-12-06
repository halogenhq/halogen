mod support;

use halogen::form::{Autocapitalize, Form, TextInput};

support::model!(Venue { city: String, capacity: i32 });

fn main() {
    let _ = Form::<Venue>::new().components((
        TextInput::new(Venue::city).datalist(["Hà Nội"]).autocapitalize(Autocapitalize::Words),
        TextInput::new(Venue::capacity).datalist(["100"]),
        TextInput::new(Venue::capacity).autocapitalize(Autocapitalize::Words),
    ));
}
