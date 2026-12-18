//! A record store's select filter whose options each visit reads for the user, as a plugin's page over a table of its
//! own offers the values that its rows hold: the list sends them in its `filters` prop, outside the schema that every
//! user shares, and the store's list receives the chosen value.

use halogen::store::{Capability, RecordStore};
use halogen::table::{FilterValue, SelectFilter, SourcePage, SourceQuery, Table, TableSource, TextColumn};
use halogen::testing::FixtureUser;
use halogen::testing::prelude::*;
use halogen::{Panel, Row, any_user};
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User, WRITER, boot_report};

#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Clipping {
    #[row(key)]
    name: String,
    desk: String,
}

/// The clippings of the newsroom's desks, in memory.
#[derive(Default)]
pub struct Clippings;

const CLIPPINGS: [(&str, &str); 3] = [
    ("budget.pdf", "news"),
    ("lineup.pdf", "events"),
    ("poster.png", "events"),
];

impl TableSource<User> for Clippings {
    type Row = Clipping;

    const SORTABLE: &'static [&'static str] = &["name"];
    const FILTERABLE: &'static [&'static str] = &["desk"];

    async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Clipping>> {
        let desk = query.filters.get("desk").and_then(FilterValue::as_str);
        let rows: Vec<Clipping> = CLIPPINGS
            .iter()
            .filter(|(_, held)| desk.is_none_or(|desk| desk == *held))
            .map(|(name, desk)| Clipping {
                name: (*name).to_owned(),
                desk: (*desk).to_owned(),
            })
            .collect();
        Ok(SourcePage {
            total: Some(rows.len() as u64),
            rows,
        })
    }
}

impl RecordStore<User> for Clippings {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Clipping>> {
        Ok(CLIPPINGS
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(name, desk)| Clipping {
                name: (*name).to_owned(),
                desk: (*desk).to_owned(),
            }))
    }
}

/// Everyone browses the clippings, which no one writes here.
pub struct ClippingPolicy;

impl ClippingPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _clipping: &Clipping) -> bool {
        false
    }

    pub fn delete(_user: &User, _clipping: &Clipping) -> bool {
        false
    }
}

#[halogen::resource(
    store = Clippings,
    policy = ClippingPolicy,
    user = User,
    without_create_page,
    without_edit_page
)]
impl halogen::StoreHooks for ClippingResource {
    // An editor sees every desk among the choices, a writer only the news desk.
    fn table(table: Table<Clipping>) -> Table<Clipping> {
        table
            .columns((TextColumn::new(Clipping::name), TextColumn::new(Clipping::desk)))
            .filters(
                (SelectFilter::new(Clipping::desk).options_with(|user: User| async move {
                    let mut desks: Vec<&str> = CLIPPINGS.iter().map(|(_, desk)| *desk).collect();
                    desks.sort_unstable();
                    desks.dedup();
                    desks.retain(|desk| user.is_editor || *desk == "news");
                    Ok(desks.into_iter().map(|desk| (desk, desk)).collect::<Vec<_>>())
                }),),
            )
    }
}

#[halogen::resource(
    store = Clippings,
    policy = ClippingPolicy,
    user = User,
    slug = "stranger-clippings",
    without_create_page,
    without_edit_page
)]
impl halogen::StoreHooks for StrangerClippingResource {
    fn table(table: Table<Clipping>) -> Table<Clipping> {
        table
            .columns((TextColumn::new(Clipping::name),))
            .filters((SelectFilter::new(Clipping::desk)
                .options_with(|_user: FixtureUser| async move { Ok([("news", "news")]) }),))
    }
}

fn create() -> Application {
    support::configure(
        Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<ClippingResource>(),
    )
    .with_services(|app| {
        app.instance(Clippings);
    })
    .create()
}

/// The options that the list's `desk` filter offers `user`, and whether the schema that every user shares holds any.
async fn offered(app: &Application, user: &User) -> (Value, bool) {
    let page = app
        .halogen::<User>()
        .index::<ClippingResource>()
        .acting_as(user)
        .await
        .assert_halogen();
    let desk = |filters: Option<&Value>| {
        filters
            .and_then(Value::as_array)
            .and_then(|filters| filters.iter().find(|filter| filter["name"] == "desk"))
            .cloned()
            .expect("the list's `desk` filter")
    };
    let options = desk(page.prop("filters"))["options"].clone();
    let in_schema = desk(page.prop("resource.table.filters")).get("options").is_some();
    (options, in_schema)
}

#[laravel::test(app = create)]
async fn a_stores_select_filter_offers_the_options_that_each_visit_reads_for_the_user(app: Application) {
    assert_eq!(
        offered(&app, &EDITOR).await,
        (json!({ "events": "events", "news": "news" }), false)
    );
    assert_eq!(offered(&app, &WRITER).await, (json!({ "news": "news" }), false));

    app.halogen::<User>()
        .filter_named("desk", "events")
        .index::<ClippingResource>()
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .equals("records.data.0.name", "lineup.pdf")
        .equals("records.data.1.name", "poster.png")
        .missing("records.data.2");
}

#[test]
fn a_stores_select_filter_whose_options_take_another_user_fails_to_boot() {
    let report = boot_report(
        &Panel::new(any_user::<User>)
            .renderer::<Fixture>()
            .resource::<StrangerClippingResource>(),
    );
    assert!(
        report.contains("StrangerClippingResource's `desk` filter's `options_with` takes a `"),
        "{report}"
    );
}
