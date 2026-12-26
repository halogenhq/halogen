use halogen::action::{Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction, ViewAction};
use halogen::ai::AiAccess;
use halogen::api::ApiAccess;
use halogen::export::ExportAction;
use halogen::form::{Form, TextInput, TimePicker, Toggle};
use halogen::i18n::Label;
use halogen::table::{SortDirection, Table, TextColumn, ToggleColumn};
use halogen::widgets::{WidgetPage, Widgets};
use halogen::{Badge, Color, Icon};

use crate::admin::resources::MeetupResource;
use crate::admin::widgets::AgendaOverview;
use crate::models::{AgendaItem, AgendaItemPolicy, Meetup, User};

/// The slots of a meetup's programme, nested under the meetup: its Agenda page lists them at
/// `/meetups/{meetup}/agenda-items`, and each slot's pages follow, under the meetup's breadcrumbs.
/// The meetup form writes the same slots in order, and `AgendaItemPolicy` authorizes each of them
/// on both. The global search finds a slot by its title under the meetups the user may open.
#[halogen::resource(
    model = AgendaItem,
    policy = AgendaItemPolicy,
    without_tenant_scope,
    parent = MeetupResource,
    parent_relationship = AgendaItem::meetup,
    model_label = "agenda item",
    plural_model_label = "agenda items",
    navigation_label = "Agenda",
    navigation_icon = Icon::ListOrdered,
    record_title_attribute = AgendaItem::title,
    globally_searchable_attributes = [AgendaItem::title]
)]
impl halogen::ResourceHooks for AgendaItemResource {
    /// The slots that no speaker has agreed to yet, on the meetup's Agenda item, which the editors
    /// chase before the programme goes to print.
    async fn navigation_badge(_user: &User, meetup: &Meetup) -> laravel::Result<Option<Badge>> {
        let unconfirmed = meetup
            .agenda_items()
            .filter(AgendaItem::confirmed.eq(false))
            .count()
            .await?;
        Ok((unconfirmed > 0).then(|| Badge::new(unconfirmed).color(Color::Warning)))
    }

    /// One programme's "Opening talk" is another's too, so a slot that the global search finds names
    /// its meetup, which the search loads with it.
    fn global_search_result_details(item: &AgendaItem) -> Vec<(Label, String)> {
        vec![("Meetup".into(), item.meetup.title.clone())]
    }

    fn form(form: Form<AgendaItem>) -> Form<AgendaItem> {
        form.columns(2).components((
            TextInput::new(AgendaItem::title).required().max_length(255),
            TimePicker::new(AgendaItem::starts_at)
                .required()
                .minutes_step(5)
                .column_span(1),
            TextInput::new(AgendaItem::minutes)
                .min_value(5)
                .max_value(240)
                .column_span(1),
            Toggle::new(AgendaItem::confirmed).helper_text("Agreed with its speaker: it can move, but not go"),
        ))
    }

    /// The editors confirm a slot from the list as each speaker agrees.
    fn table(table: Table<AgendaItem>) -> Table<AgendaItem> {
        table
            .columns((
                TextColumn::new(AgendaItem::position).label("#"),
                TextColumn::new(AgendaItem::title).searchable(),
                TextColumn::new(AgendaItem::starts_at).time(),
                TextColumn::new(AgendaItem::minutes).numeric(0),
                ToggleColumn::new(AgendaItem::confirmed),
            ))
            .default_sort(AgendaItem::position, SortDirection::Asc)
    }

    /// A slot opens to read from the meetup's View page too, where its programme lists the same rows.
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ViewAction>().add::<EditAction>().add::<DeleteAction>()
    }

    /// The programme as the venue prints it for the evening, in the order the list shows.
    fn export(action: ExportAction<AgendaItem>) -> ExportAction<AgendaItem> {
        action
    }

    /// The editors clear the slots that fell through in one go; the policy keeps each confirmed one.
    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
            .add_export_with(|export| export.label("Export the programme").icon(Icon::Printer))
            .add::<DeleteBulkAction>()
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<AgendaOverview>(|widget| widget.on(WidgetPage::Index))
    }

    /// The venue's screen shows the evening's programme as the editors confirm it, read under its
    /// meetup with a staff member's token.
    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}
