use crate::support;
use halogen::entries::TextEntry;
use halogen::form::{ColumnSpan, ContainerSize, Form, Grid, Responsive, Section, TextInput, Toggle};

support::model!(Post {
    id: i64,
    title: String,
    published: bool
});

#[test]
fn a_layout_takes_a_size_for_each_container() {
    let _ = Form::<Post>::new()
        .columns(Responsive::new(1).from(ContainerSize::Md, 2).from(ContainerSize::Xl, 3))
        .components((
            Grid::new().columns(2).column_span_full().schema((
                TextInput::new(Post::title)
                    .column_span(Responsive::new(ColumnSpan::Full).from(ContainerSize::Lg, ColumnSpan::Columns(1)))
                    .column_order(Responsive::new(1).from(ContainerSize::Lg, -1)),
                Toggle::new(Post::published).column_start(Responsive::new(1).from(ContainerSize::Md, 2)),
            )),
            Section::new("Details")
                .column_span(Responsive::new(1).from(ContainerSize::Xl, 2))
                .column_start(2)
                .schema([TextEntry::new(Post::title).column_span(2)]),
            Grid::new()
                .columns(3)
                .column_span(ColumnSpan::Full)
                .schema([Toggle::new(Post::published)]),
        ));
}
