use halogen::macro_support::IsModel;

pub struct Draft {
    pub title: String,
}

// What `#[halogen::resource(model = Draft)]` asks of its model first.
fn is_model<M: IsModel>() {}

fn main() {
    is_model::<Draft>();
}
