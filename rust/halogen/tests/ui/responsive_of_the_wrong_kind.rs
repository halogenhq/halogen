mod support;

use halogen::form::{ColumnSpan, ContainerSize, Form, Grid, Responsive, Section, TextInput};

support::model!(Post { id: i64, title: String });

fn main() {
    let _ = Form::<Post>::new().columns(Responsive::new(ColumnSpan::Full).from(ContainerSize::Md, ColumnSpan::Columns(2)));
    let _ = Form::<Post>::new().components((
        Grid::new().columns(ColumnSpan::Full).schema((TextInput::new(Post::title),)),
        TextInput::new(Post::title).column_start(ColumnSpan::Columns(2)),
        Section::new("Details").column_span("half"),
    ));
}
