use halogen::ai::AiAccess;
use halogen::table::{Calendar, SortDirection, Table, TextColumn};
use halogen::{Badge, Icon};

use crate::admin::resources::week_badge;
use crate::models::{Meetup, MeetupPolicy, User, Venue};

/// The community's meetups as the writers read them, on a list and on its calendar, to pitch their posts around. The
/// community team runs them in `/admin`, so the portal's open no page.
#[halogen::resource(
    model = Meetup,
    policy = MeetupPolicy,
    without_tenant_scope,
    model_label = "meetup",
    plural_model_label = "meetups",
    navigation_label = "Meetups",
    navigation_icon = Icon::CalendarDays,
    navigation_sort = 2,
    record_title_attribute = Meetup::title
)]
impl halogen::ResourceHooks for MeetupResource {
    async fn navigation_badge(_user: &User, _: &()) -> laravel::Result<Option<Badge>> {
        week_badge().await
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((
                TextColumn::new(Meetup::title).searchable().sortable().card_title(),
                TextColumn::new(Meetup::starts_at).date_time().sortable().card_meta(),
                TextColumn::relationship(Meetup::venue, Venue::name)
                    .label("Venue")
                    .placeholder("Online")
                    .card_meta(),
            ))
            .default_sort(Meetup::starts_at, SortDirection::Desc)
            .calendar(Calendar::new(Meetup::starts_at).end(Meetup::ends_at).without_moves())
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}
