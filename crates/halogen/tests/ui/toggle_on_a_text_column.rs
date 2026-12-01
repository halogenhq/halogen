mod support;

use halogen::form::{Form, Toggle};
use halogen::table::{BooleanColumn, Table};

support::model!(Post { id: i64, title: String, published: Option<bool> });

fn main() {
    let _ = Form::<Post>::new().schema([Toggle::make(Post::title)]);
    let _ = Table::<Post>::new().columns([BooleanColumn::make(Post::published)]);
}
