//! A plugin's field that keeps its value in rows of its own and searches its options. The Forge has no such field
//! until the Tags plugin, and Shop's reorder point offers no options, so a fixture field shows that its options keep
//! the gates of a select's: a user whom the field isn't shown to finds nothing through it. A copy that leaves out a
//! related value names a field of the form, or the panel fails to boot.

use halogen::action::{Actions, Attribute, ReplicateAction};
use halogen::custom::CustomField;
use halogen::form::{Change, Form, Read, RelatedOption, RelatedValue, Save, TagsInput, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::{AssertsHalogenPages, assert_panel_boots};
use halogen::{AssetModule, CustomElements, Panel, any_user};
use laravel::model::model;
use laravel::testing::prelude::*;
use serde_json::json;

pub mod support;

use support::renderer::Fixture;
use support::{EDITOR, User, WRITER};

/// A workshop of the catalog, which no test reads from a database.
#[model]
pub struct Workshop {
    pub id: i64,
    pub title: String,
}

pub struct WorkshopPolicy;

impl WorkshopPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _workshop: &Workshop) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _workshop: &Workshop) -> bool {
        true
    }

    pub fn delete(_user: &User, _workshop: &Workshop) -> bool {
        false
    }

    pub fn pick_topics(user: &User) -> bool {
        user.is_editor
    }
}

struct TopicsInput;

impl CustomField for TopicsInput {
    const COMPONENT: &'static str = "TopicsInput";
    type Props = ();
    type Value = Vec<String>;
}

/// A workshop's topics, which a plugin's table would hold.
struct Topics;

impl RelatedValue<Workshop> for Topics {
    type Value = Vec<String>;

    const SEARCHES: bool = true;

    async fn load(&self, records: &[&Workshop], _read: &Read) -> laravel::Result<Vec<Vec<String>>> {
        Ok(vec![Vec::new(); records.len()])
    }

    async fn search(&self, _search: &str, read: &Read) -> laravel::Result<Vec<RelatedOption>> {
        let user = read.user::<User>().expect("a request has its user");
        Ok(vec![
            RelatedOption::new("1", "Rust")
                .description(format!("Of {}", user.name))
                .image("/rust.svg")
                .props(json!({ "lessons": 12 }))?,
        ])
    }

    async fn labels(&self, keys: &[String], _read: &Read) -> laravel::Result<Vec<RelatedOption>> {
        Ok(keys
            .iter()
            .filter(|key| *key == "2")
            .map(|key| RelatedOption::new(key, "Go"))
            .collect())
    }

    async fn save(&self, _record: &Workshop, _value: Vec<String>, _save: &Save<'_>) -> laravel::Result<Option<Change>> {
        Ok(None)
    }
}

#[halogen::resource(model = Workshop, policy = WorkshopPolicy, user = User)]
impl halogen::ResourceHooks for WorkshopResource {
    fn form(form: Form<Workshop>) -> Form<Workshop> {
        form.components((
            TextInput::new(Workshop::title).required(),
            TopicsInput::related("topics", (), Topics).visible_for(WorkshopPolicy::pick_topics),
        ))
    }

    fn table(table: Table<Workshop>) -> Table<Workshop> {
        table.columns((TextColumn::new(Workshop::title),))
    }
}

/// The workshops again, whose copy leaves out `topic`, a name that no field of the form has.
#[halogen::resource(model = Workshop, policy = WorkshopPolicy, user = User, slug = "misnamed-workshops")]
impl halogen::ResourceHooks for MisnamedWorkshopResource {
    fn form(form: Form<Workshop>) -> Form<Workshop> {
        form.components((
            TextInput::new(Workshop::title).required(),
            TopicsInput::related("topics", (), Topics),
        ))
    }

    fn table(table: Table<Workshop>) -> Table<Workshop> {
        table.columns((TextColumn::new(Workshop::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_with::<ReplicateAction>(|definition| {
            definition.excluded_attributes((Attribute::related_value("topic"),))
        })
    }
}

/// The workshops again, whose topics are tags, which an editor alone adds.
#[halogen::resource(model = Workshop, policy = WorkshopPolicy, user = User, slug = "tagged-workshops")]
impl halogen::ResourceHooks for TaggedWorkshopResource {
    fn form(form: Form<Workshop>) -> Form<Workshop> {
        form.components((
            TextInput::new(Workshop::title).required(),
            TagsInput::related("topics", Topics)
                .suggestions(["Rust"])
                .new_tags_for(WorkshopPolicy::pick_topics),
        ))
    }

    fn table(table: Table<Workshop>) -> Table<Workshop> {
        table.columns((TextColumn::new(Workshop::title),))
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<WorkshopResource>()
        .resource::<TaggedWorkshopResource>()
        .asset_module(
            AssetModule::embedded(
                CustomElements,
                "elements",
                laravel::embed!("tests/support/elements"),
                "elements.js",
            )
            .components(["TopicsInput"]),
        )
}

fn create() -> Application {
    support::create(panel())
}

#[laravel::test(app = create)]
async fn a_related_fields_options_answer_whom_the_field_shows_to_alone(app: Application) {
    let options = |query: &str, user: &User| {
        app.get(format!("/admin/workshops/fields/topics/options?{query}"))
            .acting_as(user)
    };
    options("search=Ru", &EDITOR)
        .await
        .assert_ok()
        .assert_exact_json(json!([{
            "value": "1",
            "label": "Rust",
            "description": format!("Of {}", EDITOR.name),
            "image": "/rust.svg",
            "props": { "lessons": 12 },
        }]));
    options("values[]=2&values[]=9", &EDITOR)
        .await
        .assert_ok()
        .assert_exact_json(json!([{ "value": "2", "label": "Go" }]));
    options("search=Ru", &WRITER).await.assert_forbidden();
    options("values[]=2", &WRITER).await.assert_forbidden();
}

#[laravel::test(app = create)]
async fn a_tags_input_takes_a_tag_that_it_doesnt_suggest_from_whom_its_ability_allows_alone(app: Application) {
    let create = async |user: &User| {
        app.get("/admin/tagged-workshops/create")
            .acting_as(user)
            .await
            .assert_ok()
            .assert_halogen()
    };
    create(&EDITOR)
        .await
        .equals("resource.form.components.1.searchResults", true)
        .missing("resource.form.components.1.withoutNewTags");
    create(&WRITER)
        .await
        .equals("resource.form.components.1.withoutNewTags", true);

    let write = |topics: [&str; 2], user: &User| {
        app.post("/admin/tagged-workshops")
            .json(json!({ "title": "Systems", "topics": topics }))
            .precognitive()
            .acting_as(user)
    };
    write(["Rust", "2"], &WRITER).await.assert_successful_precognition();
    write(["Rust", "Zig"], &WRITER).await.assert_invalid(&["topics.1"]);
    write(["Rust", "Zig"], &EDITOR).await.assert_successful_precognition();
}

#[test]
#[should_panic(
    expected = "the resource `misnamed-workshops`'s `replicate` action leaves the related value `topic` out of its \
                copies, but no field of its form keeps one under that name"
)]
fn a_copy_that_leaves_out_a_related_value_names_a_field_of_the_form() {
    assert_panel_boots(&panel().resource::<MisnamedWorkshopResource>());
}
