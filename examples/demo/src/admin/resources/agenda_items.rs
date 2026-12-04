use halogen::form::{Form, TextInput, TimePicker};
use halogen::table::{Table, TextColumn};

use crate::models::{AgendaItem, AgendaItemPolicy};

/// The slots of the meetups' programmes, which the meetup form writes. Its policy authorizes each
/// slot that the form adds, changes or removes, so it has no item in the sidebar.
#[halogen::resource(
    model = AgendaItem,
    policy = AgendaItemPolicy,
    navigation = false,
    record_title_attribute = AgendaItem::title
)]
impl AgendaItemResource {
    fn form(form: Form<AgendaItem>) -> Form<AgendaItem> {
        form.components((
            TextInput::new(AgendaItem::title).required().max_length(255),
            TimePicker::new(AgendaItem::starts_at).required().without_seconds(),
            TextInput::new(AgendaItem::minutes).min_value(5).max_value(240),
        ))
    }

    fn table(table: Table<AgendaItem>) -> Table<AgendaItem> {
        table.columns((
            TextColumn::new(AgendaItem::title).searchable(),
            TextColumn::new(AgendaItem::starts_at),
            TextColumn::new(AgendaItem::minutes).numeric(0),
        ))
    }
}
