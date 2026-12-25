mod support;

// The user of a resource that names none.
mod models {
    pub use super::support::User;
}

use halogen::entries::TextEntry;
use halogen::export::{Csv, ExportAction};
use halogen::form::RichEditor;
use halogen::table::Table;
use halogen::widgets::{Context, Widget};
use halogen::PageTable;
use support::{Post, User};

pub struct Parts;

#[derive(Widget)]
pub struct Figures;

impl Widget for Figures {
    type User = User;
    type Filters = ();
    type Content = Parts;

    async fn content(_context: &Context<'_, Self>) -> laravel::Result<Parts> {
        Ok(Parts)
    }
}

// Each part of a resource or a widget is a type that implements the part's trait.
fn main() {
    let _ = RichEditor::new(Post::body).custom_block::<Parts>();
    let _ = PageTable::<User>::source(Parts, Table::<Post>::new());
    let _ = TextEntry::<Post, String>::related::<Parts>("author");
    let _ = ExportAction::<Post>::new().formats(Parts);
    let _ = ExportAction::<Post>::new().formats((Csv, Parts));
}
