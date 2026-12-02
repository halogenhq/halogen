#[path = "../support/mod.rs"]
mod support;

use halogen::entries::TextEntry;
use halogen::form::{Breakpoints, ColumnSpan, Form, Grid, Section, TextInput, Toggle};

support::model!(Post { id: i64, title: String, published: bool });

fn main() {
    let _ = Form::<Post>::new()
        .columns(Breakpoints {
            md: Some(2),
            xl: Some(3),
            ..Breakpoints::default()
        })
        .components((
            Grid::new()
                .columns(Breakpoints {
                    md: Some(2),
                    ..Breakpoints::default()
                })
                .column_span_full()
                .schema((
                    TextInput::new(Post::title).column_span(Breakpoints {
                        default: Some(ColumnSpan::Full),
                        lg: Some(ColumnSpan::Columns(1)),
                        ..Breakpoints::default()
                    }),
                    Toggle::new(Post::published).column_start(Breakpoints {
                        md: Some(2),
                        ..Breakpoints::default()
                    }),
                )),
            Section::new("Details")
                .column_span(Breakpoints {
                    xl: Some(2),
                    ..Breakpoints::default()
                })
                .column_start(2)
                .schema([TextEntry::new(Post::title).column_span(2)]),
            Grid::new().columns(3).column_span(ColumnSpan::Full).schema([Toggle::new(Post::published)]),
        ));
}
