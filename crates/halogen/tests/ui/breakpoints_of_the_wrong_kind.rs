mod support;

use halogen::form::{Breakpoints, ColumnSpan, Form, Grid, Section, TextInput};

support::model!(Post { id: i64, title: String });

fn main() {
    let _ = Form::<Post>::new().columns(Breakpoints {
        md: Some(ColumnSpan::Full),
        ..Breakpoints::default()
    });
    let _ = Form::<Post>::new().components((
        Grid::new().columns(ColumnSpan::Full).schema((TextInput::new(Post::title),)),
        TextInput::new(Post::title).column_start(ColumnSpan::Columns(2)),
        Section::new("Details").column_span("half"),
    ));
}
