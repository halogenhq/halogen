use std::collections::BTreeMap;

use laravel::auth::Access;
use serde::{Deserialize, Serialize};
use serde_json::{Map, json};

use super::result::Redirect;
use super::run::RunInput;
use super::*;
use crate::entries::{Infolist, TextEntry};
use crate::form::{FileUpload, TextInput};
use crate::ready::ready;
use crate::resource::{ErasedRecord, RecordAbility};
use crate::schema::{self, BuiltinActionName};
use crate::{Badge, Color, Icon, ResourcePage};

#[derive(Clone)]
struct Note {
    title: String,
}

struct Notes;

impl ModelResource for Notes {
    type Model = Note;
    type User = ();

    async fn check(_user: &(), note: &Note, ability: RecordAbility) -> laravel::Result<Access> {
        Ok(match (ability, note.title.as_str()) {
            (RecordAbility::Delete, "kept") => Access::deny("Kept notes stay."),
            _ => Access::allow(),
        })
    }

    async fn check_create(_user: &()) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn page_url(page: ResourcePage<'_, Note>) -> laravel::Result<String> {
        Ok(match page {
            ResourcePage::Index => "/notes".into(),
            ResourcePage::Create => "/notes/create".into(),
            ResourcePage::Edit(note) => format!("/notes/{}/edit", note.title),
            ResourcePage::View(note) => format!("/notes/{}", note.title),
        })
    }

    async fn delete(_user: &(), _note: &Note) -> laravel::Result<()> {
        Ok(())
    }
}

struct Publish;

impl ActionName for Publish {
    const NAME: &'static str = "publish";
}

#[derive(Serialize, Deserialize)]
struct PublishInput {
    note: String,
}

impl Input for PublishInput {}

impl PublishInput {
    const NOTE: InputField<Self, String> = InputField::new("note");
}

impl Action for Publish {
    type Model = Note;
    type User = ();
    type Input = PublishInput;

    fn definition(definition: ActionDefinition<Note, PublishInput>) -> ActionDefinition<Note, PublishInput> {
        definition
            .requires_confirmation()
            .schema((TextInput::new(PublishInput::NOTE).required().max_length(10),))
            .visible_with(|note| note.title != "hidden")
            .disabled_with(|note| note.title == "locked")
    }

    async fn authorize(_user: &(), note: &Note) -> laravel::Result<Access> {
        Ok(match note.title.as_str() {
            "theirs" => Access::deny("Not yours."),
            _ => Access::allow(),
        })
    }

    async fn handle(note: &mut Note, _user: &(), input: PublishInput) -> laravel::Result<ActionResult> {
        note.title = input.note;
        Ok(ActionResult::none())
    }
}

struct Archive;

impl ActionName for Archive {
    const NAME: &'static str = "archive";
}

impl Action for Archive {
    type Model = Note;
    type User = ();
    type Input = ();

    fn definition(definition: ActionDefinition<Note>) -> ActionDefinition<Note> {
        definition.label("Put away").authorization_tooltip()
    }

    async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
        Ok(Access::deny("Archived notes stay."))
    }

    async fn handle(_note: &mut Note, _user: &(), _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

fn note(title: &str) -> Note {
    Note { title: title.into() }
}

fn record(title: &str) -> ErasedRecord<'static> {
    ErasedRecord::owned("notes", note(title))
}

fn title_of(record: &ErasedRecord<'_>) -> String {
    record.downcast_ref::<Note>().unwrap().title.clone()
}

fn actions() -> ActionsSpec<()> {
    Actions::<Notes>::new().add::<Publish>().add::<Archive>().into()
}

fn input(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => unreachable!(),
    }
}

#[test]
fn actions_are_the_table_record_actions() {
    let schema = serde_json::to_value(actions().to_schema()).unwrap();
    assert_eq!(schema[0]["name"], json!("publish"));
    assert_eq!(schema[0]["label"], json!("Publish"));
    assert_eq!(schema[0]["requiresConfirmation"], json!(true));
    assert_eq!(schema[0]["schema"][0]["name"], json!("note"));
    assert_eq!(
        schema[1],
        json!({ "name": "archive", "label": "Put away", "requiresConfirmation": false })
    );
}

#[test]
#[should_panic(expected = "the action `assign`'s modal opens no option form")]
fn an_action_outside_a_resource_opens_no_option_form() {
    use crate::form::{Form, Select};
    use crate::model_column::fixtures::{Post, User};

    let form = Form::<Post>::new().components((Select::relationship(Post::ID, User::NAME).create_option_form(),));
    super::run::check_modal("assign", Some(&form.spec));
    super::run::assert_no_option_forms("assign", Some(&form.spec));
}

#[test]
fn an_action_of_a_model_fits_each_of_its_resources() {
    struct Drafts;

    impl ModelResource for Drafts {
        type Model = Note;
        type User = ();

        async fn check(_user: &(), _note: &Note, _ability: RecordAbility) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn check_create(_user: &()) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        fn page_url(_page: ResourcePage<'_, Note>) -> laravel::Result<String> {
            Ok("/drafts".into())
        }

        async fn delete(_user: &(), _note: &Note) -> laravel::Result<()> {
            Ok(())
        }
    }

    let drafts: ActionsSpec<()> = Actions::<Drafts>::new().add::<Publish>().into();
    assert_eq!(json!(drafts.to_schema())[0], json!(actions().to_schema())[0]);
}

#[test]
#[should_panic(expected = "the action `publish` is added twice")]
fn an_action_is_added_once() {
    let _ = Actions::<Notes>::new().add::<Publish>().add::<Publish>();
}

#[test]
fn an_unknown_action_is_not_found() {
    let actions = actions();
    assert_eq!(
        actions.find("unpublish").err().map(|error| error.status().as_u16()),
        Some(404)
    );
}

#[test]
fn a_record_offers_an_action_that_its_closures_and_policy_allow() {
    let actions = actions();
    let (publish, archive) = (actions.find("publish").unwrap(), actions.find("archive").unwrap());
    let state = |action: &RecordAction<()>, title: &str| ready(action.state(&(), &record(title), None)).unwrap();
    assert_eq!(state(publish, "mine"), ActionState::Enabled);
    assert_eq!(state(publish, "hidden"), ActionState::Hidden);
    assert_eq!(state(publish, "theirs"), ActionState::Hidden);
    assert_eq!(state(publish, "locked"), ActionState::Disabled { tooltip: None });
    assert_eq!(
        state(archive, "mine"),
        ActionState::Disabled {
            tooltip: Some("Archived notes stay.".into())
        }
    );

    let denial = |title: &str| ready(publish.authorize(&(), &record(title))).err();
    assert!(denial("mine").is_none());
    for title in ["hidden", "theirs", "locked"] {
        assert_eq!(denial(title).map(|error| error.status().as_u16()), Some(403), "{title}");
    }
    assert_eq!(denial("theirs").unwrap().to_string(), "Not yours.");
}

#[test]
fn a_run_validates_and_decodes_the_input() {
    let actions = actions();
    let publish = actions.find("publish").unwrap();
    let mut note = record("mine");
    for invalid in [json!({ "note": "far too long" }), json!({})] {
        let error = ready(publish.run(&(), &mut note, RunInput::new(input(invalid)), None)).unwrap_err();
        assert_eq!(error.status().as_u16(), 422);
    }
    assert_eq!(title_of(&note), "mine");

    let _ = ready(publish.run(
        &(),
        &mut note,
        RunInput::new(input(json!({ "note": "Done", "extra": 1 }))),
        None,
    ))
    .unwrap();
    assert_eq!(title_of(&note), "Done");
}

struct Tidy;

impl ActionName for Tidy {
    const NAME: &'static str = "tidy";
}

impl ResourceAction<Notes> for Tidy {
    type Input = PublishInput;

    fn definition(definition: ActionDefinition<(), PublishInput>) -> ActionDefinition<(), PublishInput> {
        definition
            .label("Tidy up")
            .schema((TextInput::new(PublishInput::NOTE).required(),))
    }

    async fn authorize(_user: &()) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &(), input: PublishInput) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success(input.note))
    }
}

struct Sweep;

impl ActionName for Sweep {
    const NAME: &'static str = "sweep";
}

impl ResourceAction<Notes> for Sweep {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.authorization_tooltip()
    }

    async fn authorize(_user: &()) -> laravel::Result<Access> {
        Ok(Access::deny("Nothing to sweep."))
    }

    async fn handle(_user: &(), _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[test]
fn a_resource_action_runs_on_no_record_beside_the_record_actions() {
    let actions = ActionsSpec::from(
        Actions::<Notes>::new()
            .add::<Archive>()
            .add_resource_action::<Tidy>()
            .add_resource_action::<Sweep>(),
    );
    let schema = serde_json::to_value(actions.to_schema()).unwrap();
    assert_eq!(schema[1]["name"], json!("tidy"));
    assert_eq!(schema[1]["label"], json!("Tidy up"));
    assert_eq!(schema[1]["resourceAction"], json!(true));
    assert!(schema[0].get("resourceAction").is_none());
    assert_eq!(actions.record_action_names(), ["archive"]);
    assert_eq!(actions.record_less_names(), ["tidy", "sweep"]);

    // The record's states hold the record-less actions' too, as the edit and View pages show both.
    let states = ready(actions.states(&(), &record("mine"), None)).unwrap();
    assert_eq!(states["tidy"], schema::RecordActionState::default());
    assert_eq!(states["sweep"].tooltip.as_deref(), Some("Nothing to sweep."));
    assert!(states["sweep"].disabled);

    assert_eq!(
        actions.find("tidy").err().map(|error| error.status().as_u16()),
        Some(404)
    );
    assert_eq!(
        actions
            .find_record_less("archive")
            .err()
            .map(|error| error.status().as_u16()),
        Some(404)
    );
    let tidy = actions.find_record_less("tidy").unwrap();
    let error = ready(tidy.run(&(), RunInput::new(input(json!({}))), None)).unwrap_err();
    assert_eq!(error.status().as_u16(), 422);
    let ran = ready(tidy.run(&(), RunInput::new(input(json!({ "note": "Swept" }))), None)).unwrap();
    assert_eq!(ran.notification, ActionResult::success("Swept").notification);

    let sweep = actions.find_record_less("sweep").unwrap();
    let denial = ready(sweep.authorize(&())).unwrap_err();
    assert_eq!(
        (denial.status().as_u16(), denial.to_string()),
        (403, "Nothing to sweep.".into())
    );
}

#[test]
#[should_panic(expected = "the action `tidy` is added twice")]
fn a_resource_action_is_added_once() {
    let _ = Actions::<Notes>::new()
        .add_resource_action::<Tidy>()
        .add_resource_action::<Tidy>();
}

#[test]
fn the_export_and_the_import_are_placed_as_actions_and_run_at_their_own_endpoints() {
    let actions = ActionsSpec::from(Actions::<Notes>::new().add_import().add_export());
    let schema = serde_json::to_value(actions.to_schema()).unwrap();
    assert_eq!(
        schema,
        json!([
            { "name": "import", "label": "Import", "requiresConfirmation": false, "resourceAction": true },
            { "name": "export", "label": "Export", "requiresConfirmation": false, "resourceAction": true },
        ])
    );
    assert!(actions.has_builtin(BuiltinActionName::Export));
    assert!(!ActionsSpec::<()>::default().has_builtin(BuiltinActionName::Export));
    assert_eq!(ready(actions.record_less_states(&())).unwrap().len(), 2);
    assert_eq!(
        actions
            .find_record_less("export")
            .err()
            .map(|error| error.status().as_u16()),
        Some(404)
    );

    let toolbar = BulkActionsSpec::from(
        BulkActions::<Notes>::new()
            .add_export()
            .add_resource_action::<Tidy>()
            .add::<DeleteBulkAction>(),
    );
    assert!(toolbar.has_builtin(BuiltinActionName::Export));
    assert!(toolbar.find_record_less("tidy").is_ok());
    assert_eq!(
        toolbar.find("tidy").err().map(|error| error.status().as_u16()),
        Some(404)
    );
    assert_eq!(
        ready(toolbar.record_less_states(&()))
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        ["export", "tidy"]
    );
}

#[test]
fn an_export_and_an_import_take_words_of_their_own() {
    let actions = ActionsSpec::from(
        Actions::<Notes>::new()
            .add_export_with(|definition| {
                definition
                    .label("Take the list home")
                    .icon(Icon::Archive)
                    .modal_description("The file holds personal data.")
            })
            .add_import_with(|definition| definition.modal_heading("Add notes from a file")),
    );
    assert_eq!(
        serde_json::to_value(actions.to_schema()).unwrap(),
        json!([
            {
                "name": "export",
                "label": "Take the list home",
                "icon": "archive",
                "modalDescription": "The file holds personal data.",
                "requiresConfirmation": false,
                "resourceAction": true,
            },
            {
                "name": "import",
                "label": "Import",
                "modalHeading": "Add notes from a file",
                "requiresConfirmation": false,
                "resourceAction": true,
            },
        ])
    );
}

#[test]
#[should_panic(expected = "the built-in action `export` runs from a dialog of its own")]
fn an_export_takes_no_password_that_its_dialog_would_not_ask() {
    let _ = Actions::<Notes>::new().add_export_with(ActionDefinition::requires_password_confirmation);
}

#[test]
fn a_built_in_is_in_the_panels_words_until_the_host_words_it() {
    let key = crate::action::builtin_label_key;
    assert_eq!(key("force-delete", "Delete permanently"), Some("actions.force_delete"));
    assert_eq!(key("export", "Export"), Some("table.export"));
    assert_eq!(key("export", "Take the list home"), None);
    assert_eq!(key("replicate", "Duplicate"), Some("actions.replicate"));
    assert_eq!(key("replicate", "Copy to June"), None);
    assert_eq!(key("publish", "Publish"), None);
}

struct Tally;

impl ActionName for Tally {
    const NAME: &'static str = "tally";
}

impl Action for Tally {
    type Model = Note;
    type User = ();
    type Input = ();

    fn definition(definition: ActionDefinition<Note>) -> ActionDefinition<Note> {
        definition.count_badge_with(|_user: ()| async { Ok(Some(Badge::new(1))) })
    }

    async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_note: &mut Note, _user: &(), _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[test]
#[should_panic(expected = "the action `tally` reads its badge per request with `count_badge_with`")]
fn a_record_action_reads_its_badge_per_record() {
    let _ = Actions::<Notes>::new().add::<Tally>();
}

struct Recount;

impl ActionName for Recount {
    const NAME: &'static str = "recount";
}

impl ResourceAction<Notes> for Recount {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .count_badge(Badge::new("?"))
            .count_badge_with(|_user: ()| async { Ok(Some(Badge::new(3).color(Color::Warning))) })
    }

    async fn authorize(_user: &()) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &(), _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[test]
fn a_resource_actions_badge_is_read_for_the_user_apart_from_its_state() {
    let actions = ActionsSpec::from(Actions::<Notes>::new().add_resource_action::<Recount>());
    let schema = serde_json::to_value(actions.to_schema()).unwrap();
    assert_eq!(schema[0]["badge"], json!({ "label": "?" }));
    assert_eq!(schema[0]["countBadge"], json!(true));
    let states = ready(actions.record_less_states(&())).unwrap();
    assert_eq!(states["recount"].badge, None);
    let badges = ready(actions.badges(&(), &states).read()).unwrap();
    assert_eq!(
        serde_json::to_value(&badges).unwrap(),
        json!({ "recount": { "label": "3", "color": "warning" } })
    );
}

#[test]
fn a_page_without_an_action_that_reads_a_badge_has_no_prop_for_them() {
    assert!(!actions().has_count_badges());
    let actions = ActionsSpec::from(Actions::<Notes>::new().add_resource_action::<Recount>());
    assert!(actions.has_count_badges());
    let hidden = BTreeMap::new();
    assert!(actions.badges(&(), &hidden).prop().is_none());
    let states = ready(actions.record_less_states(&())).unwrap();
    assert!(actions.badges(&(), &states).prop().is_some());
}

fn waiting() -> ResourceUrlAction<Notes> {
    ResourceUrlAction::new("Waiting")
        .badge()
        .color(Color::Warning)
        .url_with(|_user: &()| Ok("/notes?tab=waiting".to_owned()))
        .count_badge_with(|_user: ()| async { Ok(Some(Badge::new(2))) })
}

#[test]
fn a_resource_url_action_opens_its_url_with_the_users_count_and_has_no_endpoint() {
    let actions = ActionsSpec::from(Actions::<Notes>::new().add_resource_url(waiting()));
    let schema = serde_json::to_value(actions.to_schema()).unwrap();
    assert_eq!(schema[0]["name"], json!("waiting"));
    assert_eq!(schema[0]["view"], json!("badge"));
    assert_eq!(schema[0]["resourceAction"], json!(true));
    assert_eq!(schema[0]["countBadge"], json!(true));
    let states = ready(actions.record_less_states(&())).unwrap();
    assert_eq!(states["waiting"].url.as_deref(), Some("/notes?tab=waiting"));
    let badges = ready(actions.badges(&(), &states).read()).unwrap();
    assert_eq!(
        serde_json::to_value(&badges["waiting"]).unwrap(),
        json!({ "label": "2" })
    );
    assert_eq!(
        actions
            .find_record_less("waiting")
            .err()
            .map(|error| error.status().as_u16()),
        Some(404)
    );
}

#[test]
fn a_resource_url_action_hides_from_whom_its_ability_denies_and_with_an_unsafe_url() {
    fn nobody(_user: &()) -> Access {
        Access::deny("Nobody waits.")
    }

    let denied = ActionsSpec::from(Actions::<Notes>::new().add_resource_url(waiting().visible_for(nobody)));
    assert!(ready(denied.record_less_states(&())).unwrap().is_empty());
    let unsafe_url =
        ActionsSpec::from(Actions::<Notes>::new().add_resource_url(
            ResourceUrlAction::new("Run").url_with(|_user: &()| Ok("javascript:alert(1)".to_owned())),
        ));
    assert!(ready(unsafe_url.record_less_states(&())).unwrap().is_empty());
}

#[test]
#[should_panic(expected = "the URL action `waiting` has no URL: give it one with `.url_with(|user| ..)`")]
fn a_resource_url_action_has_a_url() {
    let _ = Actions::<Notes>::new().add_resource_url(ResourceUrlAction::new("Waiting"));
}

fn view() -> UrlAction<Note> {
    UrlAction::new("View on blog")
        .url_with(|note: &Note| (note.title != "draft").then(|| format!("/blog/{}", note.title)))
        .open_url_in_new_tab()
}

fn grouped() -> ActionsSpec<()> {
    Actions::<Notes>::new()
        .add::<Archive>()
        .group(ActionGroup::new().label("More").add::<Publish>().add_url(view()))
        .into()
}

#[test]
fn a_group_shows_its_actions_in_one_menu() {
    let schema = serde_json::to_value(grouped().to_schema()).unwrap();
    assert_eq!(schema[0]["name"], json!("archive"));
    assert_eq!(schema[1]["label"], json!("More"));
    assert_eq!(schema[1]["group"][0]["name"], json!("publish"));
    assert_eq!(schema[1]["group"][1]["name"], json!("view-on-blog"));
    assert_eq!(schema[1]["group"][1]["openUrlInNewTab"], json!(true));
}

#[test]
#[should_panic(expected = "the action `publish` is added twice")]
fn a_grouped_action_is_added_once() {
    let _ = Actions::<Notes>::new()
        .add::<Publish>()
        .group(ActionGroup::new().add::<Publish>());
}

#[test]
#[should_panic(expected = "the URL action `view-on-blog` has no URL")]
fn a_url_action_has_a_url() {
    let _ = Actions::<Notes>::new().add_url(UrlAction::new("View on blog"));
}

#[test]
fn a_url_action_has_no_endpoint() {
    let actions = grouped();
    assert!(actions.find("publish").is_ok());
    assert_eq!(
        actions.find("view-on-blog").err().map(|error| error.status().as_u16()),
        Some(404)
    );
}

#[test]
fn each_record_gets_the_state_of_the_actions_it_shows() {
    let actions = grouped();
    let states = |title: &str| serde_json::to_value(ready(actions.states(&(), &record(title), None)).unwrap()).unwrap();
    assert_eq!(
        states("mine"),
        json!({
            "archive": { "disabled": true, "tooltip": "Archived notes stay." },
            "publish": {},
            "view-on-blog": { "url": "/blog/mine" },
        })
    );
    assert_eq!(
        states("draft"),
        json!({
            "archive": { "disabled": true, "tooltip": "Archived notes stay." },
            "publish": {},
        })
    );
    assert_eq!(
        states("hidden"),
        json!({
            "archive": { "disabled": true, "tooltip": "Archived notes stay." },
            "view-on-blog": { "url": "/blog/hidden" },
        })
    );
}

struct Edit;

impl ActionName for Edit {
    const NAME: &'static str = "edit";
}

impl Action for Edit {
    type Model = Note;
    type User = ();
    type Input = ();

    async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_note: &mut Note, _user: &(), _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[test]
#[should_panic(expected = "the action `edit` takes the name of a built-in action")]
fn an_action_does_not_take_a_builtin_name() {
    let _ = Actions::<Notes>::new().add::<Edit>();
}

#[test]
#[should_panic(expected = "the action `view` takes the name of a built-in action")]
fn a_url_action_does_not_take_a_builtin_name() {
    let _ = Actions::<Notes>::new().add_url(UrlAction::new("View").url_with(|_: &Note| None::<String>));
}

#[test]
fn the_builtin_page_actions_open_their_pages() {
    let actions = ActionsSpec::from(Actions::<Notes>::new().add::<EditAction>().add::<ViewAction>());
    let schema = serde_json::to_value(actions.to_schema()).unwrap();
    assert_eq!(
        schema[0],
        json!({ "name": "edit", "label": "Edit", "icon": "pencil", "requiresConfirmation": false })
    );
    assert_eq!(schema[1]["name"], json!("view"));

    let states = |title: &str| serde_json::to_value(ready(actions.states(&(), &record(title), None)).unwrap()).unwrap();
    assert_eq!(
        states("mine"),
        json!({
            "edit": { "url": "/notes/mine/edit" },
            "view": { "url": "/notes/mine" },
        })
    );

    let edit = actions.find("edit").unwrap();
    let (result, _) = ready(edit.run(&(), &mut record("mine"), RunInput::new(Map::new()), None)).unwrap();
    assert_eq!(result.redirect, Some(Redirect::Visit("/notes/mine/edit".into())));
}

#[test]
fn a_modal_shows_each_user_the_fields_they_may_see_and_change() {
    fn nobody(_: &()) -> bool {
        false
    }
    let hidden = ActionsSpec::from(Actions::<Notes>::new().add_with::<Publish>(|definition| {
        definition.schema((TextInput::new(PublishInput::NOTE).visible_for(nobody),))
    }));
    assert_eq!(
        serde_json::to_value(hidden.to_schema()).unwrap()[0]["schema"][0]["name"],
        json!("note")
    );
    let schema = serde_json::to_value(ready(hidden.schema_for(&())).unwrap()).unwrap();
    assert_eq!(schema[0]["schema"], json!([]));

    let locked = ActionsSpec::from(Actions::<Notes>::new().group(ActionGroup::new().add_with::<Publish>(
        |definition| definition.schema((TextInput::new(PublishInput::NOTE).editable_for(nobody),)),
    )));
    let schema = serde_json::to_value(ready(locked.schema_for(&())).unwrap()).unwrap();
    assert_eq!(schema[0]["group"][0]["schema"][0]["readOnly"], json!(true));
}

#[test]
fn a_modal_content_shows_each_user_the_entries_they_may_see() {
    fn nobody(_: &()) -> bool {
        false
    }
    let actions = ActionsSpec::from(Actions::<Notes>::new().add_with::<Publish>(|definition| {
        definition.content(Infolist::new().components((
            TextEntry::computed("heading", |note: &Note| note.title.clone()),
            TextEntry::computed("draft", |note: &Note| note.title.clone()).visible_for(nobody),
        )))
    }));
    let declared = serde_json::to_value(actions.to_schema()).unwrap();
    assert_eq!(declared[0]["modalContent"]["components"][1]["name"], json!("draft"));
    let schema = serde_json::to_value(ready(actions.schema_for(&())).unwrap()).unwrap();
    let components = &schema[0]["modalContent"]["components"];
    assert_eq!(components.as_array().map(Vec::len), Some(1));
    assert_eq!(components[0]["name"], json!("heading"));
}

#[test]
fn a_disabled_page_action_has_no_url() {
    let actions = ActionsSpec::from(
        Actions::<Notes>::new()
            .add_with::<EditAction>(|definition| definition.disabled_with(|note| note.title == "locked")),
    );
    let states = |title: &str| serde_json::to_value(ready(actions.states(&(), &record(title), None)).unwrap()).unwrap();
    assert_eq!(states("mine"), json!({ "edit": { "url": "/notes/mine/edit" } }));
    assert_eq!(states("locked"), json!({ "edit": { "disabled": true } }));
}

#[test]
fn view_shows_the_record_in_a_modal_when_asked() {
    let actions = ActionsSpec::from(
        Actions::<Notes>::new()
            .add_with::<ViewAction>(|definition| definition.in_modal())
            .group(ActionGroup::new().add::<EditAction>()),
    );
    let schema = serde_json::to_value(actions.to_schema()).unwrap();
    assert_eq!(schema[0]["inModal"], json!(true));
    assert!(schema[1]["group"][0].get("inModal").is_none());
}

#[test]
#[should_panic(expected = "the built-in action `view` writes as its resource does")]
fn a_builtin_action_keeps_its_resources_transaction() {
    let _ = Actions::<Notes>::new().add_with::<ViewAction>(ActionDefinition::without_database_transactions);
}

#[test]
#[should_panic(expected = "the action `rename-selected` is `atomic`, so it runs in a transaction")]
fn an_atomic_bulk_action_keeps_its_transaction() {
    let definition = ActionDefinition::<Note>::new().atomic().without_database_transactions();
    let _ = definition.spec.to_schema("rename-selected");
}

#[test]
#[should_panic(
    expected = "the action `publish` runs on the queue, whose jobs have no session for the files that its modal uploads: \
                drop its `queued()` or its file fields"
)]
fn a_queued_action_takes_no_upload() {
    let _ = Actions::<Notes>::new().add_with::<Publish>(|definition| {
        definition
            .queued()
            .schema((FileUpload::new(PublishInput::NOTE).disk("local").directory("notes"),))
    });
}

#[test]
#[should_panic(expected = "the action `publish` can't open in a modal")]
fn only_view_opens_in_a_modal() {
    let _ = Actions::<Notes>::new().add_with::<Publish>(|definition| definition.in_modal());
}

struct RenameSelected;

impl ActionName for RenameSelected {
    const NAME: &'static str = "rename-selected";
}

#[derive(Serialize, Deserialize)]
struct RenameInput {
    title: String,
}

impl Input for RenameInput {}

impl RenameInput {
    const TITLE: InputField<Self, String> = InputField::new("title");
}

impl BulkAction for RenameSelected {
    type Model = Note;
    type User = ();
    type Input = RenameInput;

    fn definition(definition: ActionDefinition<Note, RenameInput>) -> ActionDefinition<Note, RenameInput> {
        definition
            .schema((TextInput::new(RenameInput::TITLE).required(),))
            .visible_with(|note| note.title != "hidden")
            .deselect_records_after_completion()
    }

    async fn authorize(_user: &(), note: &Note) -> laravel::Result<Access> {
        Ok(match note.title.as_str() {
            "theirs" => Access::deny("Not yours."),
            _ => Access::allow(),
        })
    }

    async fn handle(note: &mut Note, _user: &(), input: &RenameInput) -> laravel::Result<()> {
        note.title.clone_from(&input.title);
        Ok(())
    }
}

/// Archives the selected notes on the queue, every one or none.
struct ArchiveSelected;

impl ActionName for ArchiveSelected {
    const NAME: &'static str = "archive-selected";
}

impl BulkAction for ArchiveSelected {
    type Model = Note;
    type User = ();
    type Input = ();

    fn definition(definition: ActionDefinition<Note, ()>) -> ActionDefinition<Note, ()> {
        definition.atomic().queued()
    }

    async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_note: &mut Note, _user: &(), _input: &()) -> laravel::Result<()> {
        Ok(())
    }
}

#[test]
fn a_queued_atomic_run_is_one_job_over_the_whole_selection() {
    let actions: BulkActionsSpec<()> = BulkActions::<Notes>::new()
        .add::<RenameSelected>()
        .add::<ArchiveSelected>()
        .into();
    let planned = |action: &str| {
        let run: QueuedRun = serde_json::from_value(json!({
            "id": "run", "resource": "notes", "action": action, "label": "Run", "owner": "1", "kind": "Bulk",
            "keys": (0..250).map(|key| key.to_string()).collect::<Vec<_>>(), "versions": {}, "input": {}, "chunk": 1,
        }))
        .unwrap();
        actions.find(action).unwrap().plan(run).chunks()
    };
    assert_eq!(
        planned("rename-selected"),
        3,
        "a bulk run takes a job for each 100 records"
    );
    assert_eq!(
        planned("archive-selected"),
        1,
        "an atomic run writes them all in one transaction"
    );
}

#[derive(Serialize, Deserialize)]
struct SealInput {
    password: String,
    note: String,
}

impl Input for SealInput {}

struct SealSelected;

impl ActionName for SealSelected {
    const NAME: &'static str = "seal-selected";
}

impl BulkAction for SealSelected {
    type Model = Note;
    type User = ();
    type Input = SealInput;

    fn definition(definition: ActionDefinition<Note, SealInput>) -> ActionDefinition<Note, SealInput> {
        definition.queued().schema((
            TextInput::new(InputField::<SealInput, String>::new("password"))
                .password()
                .current_password()
                .required(),
            TextInput::new(InputField::<SealInput, String>::new("note")),
        ))
    }

    async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_note: &mut Note, _user: &(), _input: &SealInput) -> laravel::Result<()> {
        Ok(())
    }
}

#[test]
fn a_queued_run_keeps_no_current_password() {
    let actions: BulkActionsSpec<()> = BulkActions::<Notes>::new().add::<SealSelected>().into();
    let run: QueuedRun = serde_json::from_value(json!({
        "id": "run", "resource": "notes", "action": "seal-selected", "label": "Seal", "owner": "1", "kind": "Bulk",
        "keys": ["1"], "versions": {}, "input": { "password": "secret", "note": "Soon" }, "chunk": 1,
    }))
    .unwrap();
    let planned = serde_json::to_value(actions.find("seal-selected").unwrap().plan(run)).unwrap();
    assert_eq!(planned["input"], json!({ "password": "", "note": "Soon" }));
}

fn bulk_actions() -> BulkActionsSpec<()> {
    BulkActions::<Notes>::new()
        .add::<RenameSelected>()
        .add::<DeleteBulkAction>()
        .into()
}

#[test]
fn bulk_actions_are_the_table_toolbar_actions() {
    let schema = serde_json::to_value(bulk_actions().to_schema()).unwrap();
    assert_eq!(schema[0]["name"], json!("rename-selected"));
    assert_eq!(schema[0]["schema"][0]["name"], json!("title"));
    assert_eq!(schema[0]["deselectRecordsAfterCompletion"], json!(true));
    assert!(schema[0].get("queued").is_none());
    assert_eq!(schema[1]["name"], json!("delete"));
    assert_eq!(schema[1]["label"], json!("Delete"));
    assert_eq!(schema[1]["deselectRecordsAfterCompletion"], json!(true));
}

#[test]
fn a_bulk_action_group_shows_its_actions_in_one_menu() {
    let actions = BulkActionsSpec::from(
        BulkActions::<Notes>::new().group(
            BulkActionGroup::new()
                .label("More")
                .add::<RenameSelected>()
                .add::<DeleteBulkAction>(),
        ),
    );
    let schema = serde_json::to_value(actions.to_schema()).unwrap();
    assert_eq!(schema[0]["label"], json!("More"));
    assert_eq!(schema[0]["group"][0]["name"], json!("rename-selected"));
    assert_eq!(schema[0]["group"][1]["name"], json!("delete"));
    assert!(actions.find("rename-selected").is_ok());
    assert_eq!(
        ready(actions.allowed(&(), &record("mine"))).unwrap(),
        ["rename-selected", "delete"]
    );
}

#[test]
#[should_panic(expected = "the bulk action `delete` is added twice")]
fn a_grouped_bulk_action_is_added_once() {
    let _ = BulkActions::<Notes>::new()
        .add::<DeleteBulkAction>()
        .group(BulkActionGroup::new().add::<DeleteBulkAction>());
}

#[test]
#[should_panic(expected = "the bulk action `rename-selected` is added twice")]
fn a_bulk_action_is_added_once() {
    let _ = BulkActions::<Notes>::new()
        .add::<RenameSelected>()
        .add::<RenameSelected>();
}

#[test]
fn a_record_allows_the_bulk_actions_that_its_closures_and_policy_allow() {
    let actions = bulk_actions();
    let allowed = |title: &str| ready(actions.allowed(&(), &record(title))).unwrap();
    assert_eq!(allowed("mine"), ["rename-selected", "delete"]);
    assert_eq!(allowed("hidden"), ["delete"]);
    assert_eq!(allowed("theirs"), ["delete"]);
    assert_eq!(allowed("kept"), ["rename-selected"]);
    assert_eq!(
        actions
            .find("publish-selected")
            .err()
            .map(|error| error.status().as_u16()),
        Some(404)
    );
}

#[test]
fn a_bulk_run_validates_its_input_once_and_runs_on_each_record() {
    let actions = bulk_actions();
    let rename = actions.find("rename-selected").unwrap();
    let error = ready(rename.prepare(&(), RunInput::new(Map::new()))).err().unwrap();
    assert_eq!(error.status().as_u16(), 422);

    let run = ready(rename.prepare(&(), RunInput::new(input(json!({ "title": "Done" }))))).unwrap();
    let mut notes = [record("a"), record("b")];
    for note in &mut notes {
        ready(run.run(note)).unwrap();
    }
    assert!(notes.iter().all(|note| title_of(note) == "Done"));
}

struct Rename;

impl ActionName for Rename {
    const NAME: &'static str = "rename";
}

impl Action for Rename {
    type Model = Note;
    type User = ();
    type Input = PublishInput;

    fn definition(definition: ActionDefinition<Note, PublishInput>) -> ActionDefinition<Note, PublishInput> {
        definition
            .schema((TextInput::new(PublishInput::NOTE).required().max_length(10),))
            .fill_with(|note: &Note, _: &()| PublishInput {
                note: note.title.clone(),
            })
            .modal_heading_with(|note| format!("Rename {}", note.title))
            .extra_footer_action::<Duplicate>()
    }

    async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(note: &mut Note, _user: &(), input: PublishInput) -> laravel::Result<ActionResult> {
        note.title = input.note;
        Ok(ActionResult::none())
    }
}

struct Duplicate;

impl ActionName for Duplicate {
    const NAME: &'static str = "duplicate";
}

#[derive(Serialize, Deserialize)]
struct DuplicateInput {
    title: String,
}

impl Input for DuplicateInput {}

impl DuplicateInput {
    const TITLE: InputField<Self, String> = InputField::new("title");
}

impl Action for Duplicate {
    type Model = Note;
    type User = ();
    type Input = DuplicateInput;

    fn definition(definition: ActionDefinition<Note, DuplicateInput>) -> ActionDefinition<Note, DuplicateInput> {
        definition.schema((TextInput::new(DuplicateInput::TITLE).required(),))
    }

    async fn authorize(_user: &(), note: &Note) -> laravel::Result<Access> {
        Ok(match note.title.as_str() {
            "sealed" => Access::deny("Sealed notes stay single."),
            _ => Access::allow(),
        })
    }

    async fn handle(note: &mut Note, _user: &(), input: DuplicateInput) -> laravel::Result<ActionResult> {
        note.title = input.title;
        Ok(ActionResult::none())
    }
}

impl FooterAction<PublishInput> for Duplicate {
    fn fill(note: &Note, _user: &(), rename: PublishInput) -> DuplicateInput {
        DuplicateInput {
            title: format!("{} of {}", rename.note, note.title),
        }
    }
}

fn renames() -> ActionsSpec<()> {
    Actions::<Notes>::new().add::<Rename>().into()
}

fn opened(name: &str, title: &str, parent: Option<Value>) -> laravel::Result<schema::ActionModal> {
    let attributes = json!({ "title": title });
    ready(renames().modal(&(), &record(title), &attributes, name, parent.map(input)))
}

#[test]
fn a_modal_that_depends_on_its_record_says_so_and_offers_its_footer_actions() {
    let schema = serde_json::to_value(renames().to_schema()).unwrap();
    assert_eq!(schema[0]["recordModal"], json!(true));
    assert_eq!(schema[0]["extraFooterActions"][0]["name"], json!("duplicate"));
    assert_eq!(schema[0]["extraFooterActions"][0]["recordModal"], json!(true));
    assert_eq!(schema[0]["extraFooterActions"][0]["schema"][0]["name"], json!("title"));
    assert_eq!(
        serde_json::to_value(actions().to_schema()).unwrap()[0].get("recordModal"),
        None
    );
}

#[test]
fn a_modal_gives_what_each_footer_action_is_on_the_record() {
    let draft = opened("rename", "draft", None).unwrap();
    assert_eq!(
        serde_json::to_value(draft.footer_actions).unwrap(),
        json!({ "duplicate": {} })
    );
    // Duplicate's `authorize` refuses a sealed note, which hides it from the modal.
    let sealed = opened("rename", "sealed", None).unwrap();
    assert_eq!(serde_json::to_value(sealed.footer_actions).unwrap(), json!({}));
}

#[test]
fn a_modal_opens_with_its_fill_and_heading_for_the_record() {
    let modal = opened("rename", "draft", None).unwrap();
    assert_eq!(modal.fill, Some(input(json!({ "note": "draft" }))));
    assert_eq!(modal.heading.as_deref(), Some("Rename draft"));
    assert_eq!(modal.description, None);
}

#[test]
fn a_footer_action_opens_from_its_parents_valid_input() {
    let modal = opened("rename.duplicate", "draft", Some(json!({ "note": "Copy" }))).unwrap();
    assert_eq!(modal.fill, Some(input(json!({ "title": "Copy of draft" }))));

    let status = |result: laravel::Result<schema::ActionModal>| result.err().map(|error| error.status().as_u16());
    assert_eq!(status(opened("rename.duplicate", "draft", Some(json!({})))), Some(422));
    assert_eq!(
        status(opened(
            "rename.duplicate",
            "draft",
            Some(json!({ "note": "far too long" }))
        )),
        Some(422)
    );
    assert_eq!(
        status(opened("rename.duplicate", "sealed", Some(json!({ "note": "Copy" })))),
        Some(403)
    );
    assert_eq!(status(opened("rename.unknown", "draft", None)), Some(404));
    assert_eq!(status(opened("unknown.duplicate", "draft", None)), Some(404));
}

#[test]
fn a_footer_action_runs_at_its_parents_endpoint_under_its_own_authorization() {
    let actions = renames();
    let duplicate = actions.find("rename.duplicate").unwrap();
    assert_eq!(duplicate.name(), "duplicate");
    let mut note = record("draft");
    let _ = ready(duplicate.run(&(), &mut note, RunInput::new(input(json!({ "title": "Copy" }))), None)).unwrap();
    assert_eq!(title_of(&note), "Copy");
    let denial = ready(duplicate.authorize(&(), &record("sealed"))).unwrap_err();
    assert_eq!(denial.to_string(), "Sealed notes stay single.");
}

#[test]
fn steps_lay_the_modal_out_as_a_wizard_that_a_run_validates_whole() {
    struct Rewrite;

    impl ActionName for Rewrite {
        const NAME: &'static str = "rewrite";
    }

    impl Action for Rewrite {
        type Model = Note;
        type User = ();
        type Input = PublishInput;

        fn definition(definition: ActionDefinition<Note, PublishInput>) -> ActionDefinition<Note, PublishInput> {
            definition
                .steps([crate::form::Step::new("Note")
                    .schema((TextInput::new(PublishInput::NOTE).required().max_length(10),))])
        }

        async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(note: &mut Note, _user: &(), input: PublishInput) -> laravel::Result<ActionResult> {
            note.title = input.note;
            Ok(ActionResult::none())
        }
    }

    let actions = ActionsSpec::from(Actions::<Notes>::new().add::<Rewrite>());
    let schema = serde_json::to_value(actions.to_schema()).unwrap();
    assert_eq!(schema[0]["schema"][0]["component"], json!("Wizard"));
    assert_eq!(schema[0]["schema"][0]["children"][0]["label"], json!("Note"));
    let rewrite = actions.find("rewrite").unwrap();
    let mut note = record("draft");
    let error = ready(rewrite.run(&(), &mut note, RunInput::new(Map::new()), None)).unwrap_err();
    assert_eq!(error.status().as_u16(), 422);
    let _ = ready(rewrite.run(&(), &mut note, RunInput::new(input(json!({ "note": "Done" }))), None)).unwrap();
    assert_eq!(title_of(&note), "Done");
}

#[test]
#[should_panic(expected = "of `refer` runs for a `u8`, but its resource's user is a `()`")]
fn a_footer_action_runs_for_its_parents_user() {
    struct Refer;
    struct Forward;

    impl ActionName for Refer {
        const NAME: &'static str = "refer";
    }

    impl ActionName for Forward {
        const NAME: &'static str = "forward";
    }

    impl Action for Refer {
        type Model = Note;
        type User = ();
        type Input = PublishInput;

        fn definition(definition: ActionDefinition<Note, PublishInput>) -> ActionDefinition<Note, PublishInput> {
            definition.extra_footer_action::<Forward>()
        }

        async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(_note: &mut Note, _user: &(), _input: PublishInput) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }

    impl Action for Forward {
        type Model = Note;
        type User = u8;
        type Input = ();

        async fn authorize(_user: &u8, _note: &Note) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(_note: &mut Note, _user: &u8, _input: ()) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }

    impl FooterAction<PublishInput> for Forward {
        fn fill(_note: &Note, _user: &u8, _refer: PublishInput) {}
    }

    drop(Actions::<Notes>::new().add::<Refer>());
}

#[test]
#[should_panic(expected = "the action `rename`'s `fill` takes a `u8`, but its resource's user is a `()`")]
fn a_fill_takes_the_resources_user() {
    struct Misfilled;

    impl ActionName for Misfilled {
        const NAME: &'static str = "rename";
    }

    impl Action for Misfilled {
        type Model = Note;
        type User = ();
        type Input = PublishInput;

        fn definition(definition: ActionDefinition<Note, PublishInput>) -> ActionDefinition<Note, PublishInput> {
            definition
                .schema((TextInput::new(PublishInput::NOTE),))
                .fill_with(|note: &Note, _: &u8| PublishInput {
                    note: note.title.clone(),
                })
        }

        async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
            Ok(Access::allow())
        }

        async fn handle(_note: &mut Note, _user: &(), _input: PublishInput) -> laravel::Result<ActionResult> {
            Ok(ActionResult::none())
        }
    }

    let _ = Actions::<Notes>::new().add::<Misfilled>();
}

struct Pin;

impl ActionName for Pin {
    const NAME: &'static str = "pin";
}

impl Action for Pin {
    type Model = Note;
    type User = ();
    type Input = ();

    async fn authorize(_user: &(), note: &Note) -> laravel::Result<Access> {
        Ok(match note.title.as_str() {
            "theirs" => Access::deny("Not yours."),
            "anyone's" => Access::from(false),
            "gone" => Access::deny_as_not_found(),
            _ => Access::allow(),
        })
    }

    async fn handle(_note: &mut Note, _user: &(), _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[test]
fn a_record_words_draws_and_badges_the_trigger_of_its_action() {
    let actions = ActionsSpec::from(Actions::<Notes>::new().add_with::<Pin>(|definition| {
        definition
            .label("Pin")
            .label_with(|note| if note.title == "pinned" { "Unpin" } else { "Pin" })
            .icon_with(|note| {
                if note.title == "pinned" {
                    Icon::PinOff
                } else {
                    Icon::Pin
                }
            })
            .color_with(|note| {
                if note.title == "pinned" {
                    Color::Gray
                } else {
                    Color::Primary
                }
            })
            .badge_with(|note| (note.title == "pinned").then(|| crate::Badge::new(1)))
    }));
    let states = |title: &str| serde_json::to_value(ready(actions.states(&(), &record(title), None)).unwrap()).unwrap();
    assert_eq!(
        states("pinned"),
        json!({ "pin": { "label": "Unpin", "icon": "pin-off", "color": "gray", "badge": { "label": "1" } } })
    );
    assert_eq!(
        states("mine"),
        json!({ "pin": { "label": "Pin", "icon": "pin", "color": "primary" } })
    );
    assert_eq!(
        serde_json::to_value(actions.to_schema()).unwrap()[0]["label"],
        json!("Pin")
    );
}

#[test]
fn a_denial_shows_as_a_toast_or_a_tooltip_with_its_own_message_or_the_fallback() {
    let notified =
        ActionsSpec::from(Actions::<Notes>::new().add_with::<Pin>(ActionDefinition::authorization_notification));
    let states = |actions: &ActionsSpec<()>, title: &str| {
        serde_json::to_value(ready(actions.states(&(), &record(title), None)).unwrap()).unwrap()
    };
    assert_eq!(
        states(&notified, "theirs"),
        json!({ "pin": { "authorizationNotification": "Not yours." } })
    );
    assert_eq!(states(&notified, "anyone's"), json!({}));
    assert_eq!(states(&notified, "gone"), json!({}));
    assert_eq!(states(&notified, "mine"), json!({ "pin": {} }));
    let denial = ready(notified.find("pin").unwrap().authorize(&(), &record("theirs"))).unwrap_err();
    assert_eq!(denial.status().as_u16(), 403);

    let fallback = ActionsSpec::from(Actions::<Notes>::new().add_with::<Pin>(|definition| {
        definition
            .authorization_tooltip()
            .authorization_message("Ask an editor.")
    }));
    assert_eq!(
        states(&fallback, "anyone's"),
        json!({ "pin": { "disabled": true, "tooltip": "Ask an editor." } })
    );
    assert_eq!(
        states(&fallback, "theirs"),
        json!({ "pin": { "disabled": true, "tooltip": "Not yours." } })
    );
    let hidden = ActionsSpec::from(Actions::<Notes>::new().add_with::<Pin>(ActionDefinition::authorization_tooltip));
    assert_eq!(states(&hidden, "anyone's"), json!({}));
}

#[test]
fn a_group_holds_sections_of_its_own() {
    let actions = ActionsSpec::from(
        Actions::<Notes>::new().group(
            ActionGroup::new()
                .add::<Publish>()
                .group(ActionGroup::new().label("Danger zone").add::<Archive>())
                .dropdown_placement(schema::DropdownPlacement::TopEnd)
                .max_height(240),
        ),
    );
    let schema = serde_json::to_value(actions.to_schema()).unwrap();
    assert_eq!(schema[0]["group"][0]["name"], json!("publish"));
    assert_eq!(schema[0]["group"][1]["label"], json!("Danger zone"));
    assert_eq!(schema[0]["group"][1]["group"][0]["name"], json!("archive"));
    assert_eq!(schema[0]["dropdownPlacement"], json!("top-end"));
    assert_eq!(schema[0]["maxHeight"], json!(240));
    assert!(actions.find("archive").is_ok());
    let states = serde_json::to_value(ready(actions.states(&(), &record("mine"), None)).unwrap()).unwrap();
    assert!(states.get("archive").is_some() && states.get("publish").is_some());
    let shown = serde_json::to_value(ready(actions.schema_for(&())).unwrap()).unwrap();
    assert_eq!(shown[0]["group"][1]["group"][0]["name"], json!("archive"));
}

#[test]
#[should_panic(expected = "the action `archive` is added twice")]
fn a_section_does_not_repeat_its_group() {
    let _ = ActionGroup::<Notes>::new()
        .add::<Archive>()
        .group(ActionGroup::new().add::<Archive>());
}

#[test]
fn a_button_group_shows_its_actions_in_a_row() {
    let schema = serde_json::to_value(
        ActionsSpec::from(Actions::<Notes>::new().group(ActionGroup::new().button_group().add::<Publish>()))
            .to_schema(),
    )
    .unwrap();
    assert_eq!(schema[0]["buttonGroup"], json!(true));
}

struct Republish;

impl ActionName for Republish {
    const NAME: &'static str = "publish";
}

impl Action for Republish {
    type Model = Note;
    type User = ();
    type Input = ();

    async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_note: &mut Note, _user: &(), _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

struct RenameEach;

impl ActionName for RenameEach {
    const NAME: &'static str = "rename-selected";
}

impl BulkAction for RenameEach {
    type Model = Note;
    type User = ();
    type Input = ();

    async fn authorize(_user: &(), _note: &Note) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_note: &mut Note, _user: &(), _input: &()) -> laravel::Result<()> {
        Ok(())
    }
}

#[test]
#[should_panic(
    expected = "the actions `halogen::action::tests::Publish` and `halogen::action::tests::Republish` share \
                           the ID `publish`: declare another for one of them with `#[action(id = \"..\")]`"
)]
fn two_actions_of_one_id_are_named_both() {
    let _ = Actions::<Notes>::new()
        .add::<Publish>()
        .group(ActionGroup::new().add::<Republish>());
}

#[test]
#[should_panic(
    expected = "the actions `halogen::action::tests::Publish` and `UrlAction::new(\"Publish\")` share the ID \
                           `publish`: give the URL action another label"
)]
fn an_action_and_a_url_action_of_one_id_are_named_both() {
    let _ = Actions::<Notes>::new()
        .add::<Publish>()
        .add_url(UrlAction::new("Publish").url_with(|note: &Note| Some(format!("/notes/{}", note.title))));
}

#[test]
#[should_panic(expected = "the bulk actions `halogen::action::tests::RenameSelected` and \
                           `halogen::action::tests::RenameEach` share the ID `rename-selected`")]
fn two_bulk_actions_of_one_id_are_named_both() {
    let _ = BulkActions::<Notes>::new().add::<RenameSelected>().add::<RenameEach>();
}

#[test]
fn a_modal_checks_a_unique_value_in_the_table_that_unique_in_names() {
    use crate::model_column::fixtures::{Post, User};

    let form = crate::form::Form::<Post>::new().components((TextInput::new(Post::TITLE).unique_in(User::EMAIL),));
    super::run::check_modal("invite", Some(&form.into()));
}

#[test]
#[should_panic(expected = "the action `invite` can't check that `title` is unique: an action's input has no table")]
fn a_modal_refuses_a_unique_value_with_no_table_to_check() {
    use crate::model_column::fixtures::Post;

    let form = crate::form::Form::<Post>::new().components((TextInput::new(Post::TITLE).unique(),));
    super::run::check_modal("invite", Some(&form.into()));
}

#[test]
fn an_action_says_whether_it_destroys_and_what_input_a_run_takes() {
    let actions = ActionsSpec::from(
        Actions::<Notes>::new()
            .add_with::<Archive>(|definition| definition.destructive())
            .add::<Publish>()
            .add_resource_action::<Tidy>(),
    );
    let (archive, publish) = (actions.find("archive").unwrap(), actions.find("publish").unwrap());
    assert!(archive.is_destructive());
    assert!(!publish.is_destructive());
    assert_eq!(
        ready(publish.input_json_schema(&())).unwrap().unwrap().to_value(),
        json!({
            "type": "object",
            "properties": { "note": { "type": "string", "maxLength": 10, "title": "Note" } },
            "required": ["note"],
            "additionalProperties": false,
        })
    );
    assert_eq!(
        ready(archive.input_json_schema(&())).unwrap().unwrap().to_value(),
        json!({ "type": "object", "properties": {}, "additionalProperties": false })
    );

    let tidy = actions.find_record_less("tidy").unwrap();
    assert!(!tidy.is_destructive());
    let tidy = ready(tidy.input_json_schema(&())).unwrap().unwrap();
    assert_eq!(tidy.get("required"), Some(&json!(["note"])));

    let bulk = bulk_actions();
    assert!(bulk.find("delete").unwrap().is_destructive());
    let rename = bulk.find("rename-selected").unwrap();
    assert!(!rename.is_destructive());
    assert!(
        ready(rename.input_json_schema(&()))
            .unwrap()
            .get("properties")
            .unwrap()
            .get("title")
            .is_some()
    );
}
