mod support;

use halogen::form::{Form, FormValue, Radio};
use serde_json::Value;

/// A column type that a form can write but that doesn't serialize.
pub struct Opaque;

impl FormValue for Opaque {
    type Input = Opaque;

    fn decode(_: Value) -> Option<Opaque> {
        None
    }

    fn encode(_: Opaque) -> Value {
        Value::Null
    }
}

support::model!(Post { title: String, secret: Opaque });

fn main() {
    let _ = Form::<Post>::new().components([Radio::new(Post::secret)]);
    let _ = Form::<Post>::new().components([Radio::new(Post::title).options([(Opaque, "Opaque")])]);
}
