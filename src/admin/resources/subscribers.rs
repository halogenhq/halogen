use halogen::form::{CheckboxList, Form, Hidden, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::widgets::Widgets;
use halogen::{Color, HasOptions, Icon};

use crate::admin::widgets::{AudienceGrowth, SubscribersByStatus};
use crate::models::{EDITIONS, Subscriber, SubscriberPolicy, SubscriberStatus, User};

/// The newsletter's readers.
#[halogen::resource(
    model = Subscriber,
    policy = SubscriberPolicy,
    view = true,
    navigation_icon = Icon::Mail,
    navigation_group = "Audience",
    navigation_sort = 1,
    record_title_attribute = "email"
)]
impl SubscriberResource {
    fn form(form: Form<Subscriber>) -> Form<Subscriber> {
        form.components((
            TextInput::new(Subscriber::email).email().required().unique(),
            TextInput::new(Subscriber::first_name).required().max_length(100),
            TextInput::new(Subscriber::last_name).max_length(100),
            Select::new(Subscriber::status).enum_options().required(),
            CheckboxList::new(Subscriber::interests).options(EDITIONS),
            Hidden::new(Subscriber::source).default("panel"),
        ))
    }

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table
            .columns((
                TextColumn::new(Subscriber::email).sortable().searchable(),
                TextColumn::new(Subscriber::first_name).searchable(),
                TextColumn::new(Subscriber::status)
                    .badge()
                    .labels(SubscriberStatus::options())
                    .colors([
                        (SubscriberStatus::Subscribed, Color::Success),
                        (SubscriberStatus::Bounced, Color::Danger),
                    ]),
                TextColumn::new(Subscriber::created_at).date().sortable(),
            ))
            .cursor_paginate()
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add::<AudienceGrowth>().add::<SubscribersByStatus>()
    }
}
