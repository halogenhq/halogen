use crate::support;
use std::collections::BTreeMap;

use halogen::form::{
    Callout, ColorPicker, Fieldset, Form, Group, KeyValue, Operation, TagsInput, TimePicker, Toggle, ToggleButtons,
    field,
};
use halogen::{Color, Icon, Status};
use laravel::db::Json;
use laravel::time::civil;

support::model!(Meetup {
    id: i64,
    published: bool,
    kind: String,
    color: Option<String>,
    topics: Json<Vec<String>>,
    keywords: Option<String>,
    details: Json<BTreeMap<String, String>>,
    starts_at: civil::Time,
    ends_at: Option<civil::Time>,
});

#[test]
fn inputs_and_groups_take_matching_columns() {
    let _ = Form::<Meetup>::new().components((
        Toggle::new(Meetup::published),
        Group::new()
            .visible_when(field(Meetup::published).is_true())
            .columns(2)
            .schema((
                ToggleButtons::new(Meetup::kind)
                    .options([("talk", "Talk"), ("workshop", "Workshop")])
                    .colors([("workshop", Color::Success)])
                    .icons([("talk", Icon::Megaphone)]),
                ColorPicker::new(Meetup::color),
            )),
        Fieldset::new("Topics").hidden_on(Operation::Create).schema((
            TagsInput::new(Meetup::topics).suggestions(["rust"]),
            TagsInput::separated(Meetup::keywords, ","),
            ToggleButtons::new(Meetup::topics)
                .options([("rust", "Rust")])
                .multiple(),
        )),
        Callout::new("Times are local").status(Status::Info),
        KeyValue::new(Meetup::details),
        TimePicker::new(Meetup::starts_at).without_seconds(),
        TimePicker::new(Meetup::ends_at),
    ));
}
