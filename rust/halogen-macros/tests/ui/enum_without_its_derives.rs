mod support;

use halogen::form::{Form, ToggleButtons};
use halogen::table::{IconColumn, Table, TextColumn};
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, laravel::Enum)]
pub enum Plain {
    Open,
    Closed,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, laravel::Enum, halogen::HasLabel, halogen::HasOptions)]
pub enum Labelled {
    Open,
    Closed,
}

#[derive(Clone, halogen::HasOptions)]
pub enum Listed {
    Open,
    Closed,
}

#[model]
pub struct Ticket {
    pub id: i64,
    pub plain: Plain,
    pub labelled: Labelled,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

// A setter that reads an enum's labels, colors or icons takes a column of an enum that derives them.
fn main() {
    let _ = Table::<Ticket>::new().columns((
        TextColumn::new(Ticket::plain).enum_labels(),
        TextColumn::new(Ticket::labelled).enum_colors(),
        IconColumn::new(Ticket::labelled).enum_icons(),
    ));
    let _ = Form::<Ticket>::new().components([ToggleButtons::new(Ticket::labelled).enum_colors()]);
}
