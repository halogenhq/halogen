use halogen::form::{DateTimePicker, Form, Radio, RuleKind, TextInput, Toggle, field};
use halogen::table::{IconColumn, SortDirection, Tab, Table, TextColumn};
use halogen::{Color, Icon};

use crate::models::{Announcement, AnnouncementPolicy};

/// Opts out of the panel's transactions: a save from the edit page still runs in one, for its
/// version check.
#[halogen::resource(
    model = Announcement,
    policy = AnnouncementPolicy,
    navigation_icon = Icon::Megaphone,
    navigation_group = "Community",
    record_title_attribute = "title",
    version = Announcement::lock_version,
    database_transactions = false
)]
impl AnnouncementResource {
    /// The create page starts with the defaults of `audience` and `pinned`, which disable `team`
    /// and require `pinned_until`. A create that leaves them out gets the same defaults, so the
    /// same conditions hold. A title that an announcement to everyone has is taken.
    fn form(form: Form<Announcement>) -> Form<Announcement> {
        form.components((
            TextInput::new(Announcement::title)
                .required()
                .max_length(255)
                .unique_where(|rule| rule.filter(Announcement::audience.eq("everyone")))
                .validation_message(
                    RuleKind::Unique,
                    "An announcement to everyone already has this :attribute.",
                ),
            Radio::new(Announcement::audience)
                .options([("everyone", "Everyone"), ("team", "One team")])
                .default("everyone")
                .inline(),
            TextInput::new(Announcement::team)
                .max_length(255)
                .required_when(field(Announcement::audience).eq("team"))
                .disabled_when(field(Announcement::audience).eq("everyone")),
            Toggle::new(Announcement::pinned)
                .default(true)
                .on_icon(Icon::Pin)
                .on_color(Color::Warning)
                .inline(false),
            DateTimePicker::new(Announcement::pinned_until)
                .required_when(field(Announcement::pinned).is_true())
                .helper_text("When the announcement stops being pinned."),
        ))
    }

    fn table(table: Table<Announcement>) -> Table<Announcement> {
        table
            .columns((
                TextColumn::new(Announcement::title).sortable().searchable(),
                TextColumn::new(Announcement::team).badge(),
                IconColumn::new(Announcement::pinned).boolean(),
                TextColumn::new(Announcement::pinned_until).date_time(),
                TextColumn::new(Announcement::created_at)
                    .date_time()
                    .label("Created")
                    .sortable(),
            ))
            .default_sort(Announcement::created_at, SortDirection::Desc)
            .tabs([
                Tab::new("all"),
                Tab::new("pinned")
                    .icon(Icon::Pin)
                    .filter(Announcement::pinned, true)
                    .badge_count(),
            ])
    }
}
