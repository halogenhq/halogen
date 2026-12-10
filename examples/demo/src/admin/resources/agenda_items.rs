use halogen::Icon;
use halogen::form::{Form, TextInput, TimePicker, Toggle};
use halogen::table::{IconColumn, SortDirection, Table, TextColumn};

use crate::admin::resources::MeetupResource;
use crate::models::{AgendaItem, AgendaItemPolicy};

/// The slots of a meetup's programme, nested under the meetup: its Agenda page lists them at
/// `/meetups/{meetup}/agenda-items`, and each slot's pages follow, under the meetup's breadcrumbs.
/// The meetup form writes the same slots in order, and `AgendaItemPolicy` authorizes each of them
/// on both.
#[halogen::resource(
    model = AgendaItem,
    policy = AgendaItemPolicy,
    without_tenant_scope,
    parent = MeetupResource,
    parent_relationship = AgendaItem::meetup,
    navigation_label = "Agenda",
    navigation_icon = Icon::ListOrdered,
    record_title_attribute = AgendaItem::title
)]
impl AgendaItemResource {
    fn form(form: Form<AgendaItem>) -> Form<AgendaItem> {
        form.components((
            TextInput::new(AgendaItem::title).required().max_length(255),
            TimePicker::new(AgendaItem::starts_at).required().minutes_step(5),
            TextInput::new(AgendaItem::minutes).min_value(5).max_value(240),
            Toggle::new(AgendaItem::confirmed).helper_text("Agreed with its speaker: it can move, but not go."),
        ))
    }

    fn table(table: Table<AgendaItem>) -> Table<AgendaItem> {
        table
            .columns((
                TextColumn::new(AgendaItem::position).label("#"),
                TextColumn::new(AgendaItem::title).searchable(),
                TextColumn::new(AgendaItem::starts_at),
                TextColumn::new(AgendaItem::minutes).numeric(0),
                IconColumn::new(AgendaItem::confirmed).boolean(),
            ))
            .default_sort(AgendaItem::position, SortDirection::Asc)
    }
}
