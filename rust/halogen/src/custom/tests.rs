use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde::Serialize;
use serde_json::{Value, json};

use super::*;
use crate::action::Input;
use crate::entries::InfolistComponent;
use crate::form::{Form, FormComponent, HostLayout, Operation, RelatedValue};
use crate::i18n::Label;
use crate::i18n::tests::localized as application;
use crate::model_column::fixtures::Post;
use crate::ready::ready;
use crate::resource::ErasedRecord;
use crate::schema;
use crate::table::{LazyStates, Table, TableColumn, TableFilter, TableSpec};

#[derive(Serialize)]
struct PickerProps {
    zoom: u8,
}

struct Picker;

// Bound to `Post::BODY`, an `Option<String>`, and to `Post::TITLE`, a `String`.
impl CustomField for Picker {
    const COMPONENT: &'static str = "MapPicker";
    type Props = PickerProps;
    type Value = String;
}

impl CustomColumn for Picker {
    const COMPONENT: &'static str = "MapPreview";
    type Props = PickerProps;
    type Value = String;
}

impl CustomEntry for Picker {
    const COMPONENT: &'static str = "MapPreview";
    type Props = PickerProps;
    type Value = String;
}

#[test]
fn a_custom_field_is_a_field_of_its_column_with_its_props() {
    let picker = <Picker as CustomField>::new(Post::BODY, PickerProps { zoom: 12 })
        .label("Where")
        .required()
        .hidden_on(Operation::View);
    let picker = Box::new(picker).into_spec();
    assert_eq!(
        serde_json::to_value(picker.to_schema()).unwrap(),
        json!({
            "component": "MapPicker",
            "custom": "field",
            "name": "body",
            "label": "Where",
            "required": true,
            "hiddenOn": ["view"],
            "props": { "zoom": 12 },
        })
    );
    let fields = picker.fields();
    assert_eq!(fields[0].name(), "body");
    assert!(fields[0].is_nullable());
    assert!(!fields[0].rules().is_empty());

    let picker = <Picker as CustomField>::new(Post::TITLE, PickerProps { zoom: 12 });
    assert!(!Box::new(picker).into_spec().fields()[0].is_nullable());
}

#[test]
fn a_custom_fields_props_may_come_with_each_request() {
    let visits = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&visits);
    let picker = <Picker as CustomField>::new(Post::BODY, PickerProps { zoom: 12 }).props_with(move || {
        let visit = counted.fetch_add(1, Ordering::SeqCst);
        async move {
            Ok(PickerProps {
                zoom: if visit == 0 { 3 } else { 4 },
            })
        }
    });
    let form = Form::<Post>::new().components((picker,));
    let props = |schema: schema::Form| serde_json::to_value(schema).unwrap()["components"][0]["props"].clone();
    assert_eq!(
        props(form.to_schema()),
        json!({ "zoom": 12 }),
        "a schema without a request has those of `new`"
    );
    let first = ready(form.spec.access(&())).unwrap();
    let second = ready(form.spec.access(&())).unwrap();
    assert_eq!(props(form.spec.to_schema_for(&first)), json!({ "zoom": 3 }));
    assert_eq!(props(form.spec.to_schema_for(&second)), json!({ "zoom": 4 }));
    assert_ne!(first, second, "the props are part of what tells the schemas apart");
}

/// The labels of each post, which a table of their own would hold.
struct Labels;

impl CustomField for Labels {
    const COMPONENT: &'static str = "LabelPicker";
    type Props = ();
    type Value = Vec<String>;
}

impl RelatedValue<Post> for Labels {
    type Value = Vec<String>;

    async fn load(&self, records: &[&Post], _read: &crate::form::Read) -> laravel::Result<Vec<Vec<String>>> {
        Ok(records.iter().map(|_| Vec::new()).collect())
    }

    async fn save(
        &self,
        _record: &Post,
        _value: Vec<String>,
        _save: &crate::form::Save<'_>,
    ) -> laravel::Result<Option<crate::form::Change>> {
        Ok(None)
    }
}

#[test]
fn a_related_custom_field_keeps_its_value_under_its_name_alone() {
    let labels = Labels::related::<Post, _>("labels", (), Labels).required();
    let labels = Box::new(labels).into_spec();
    assert_eq!(serde_json::to_value(labels.to_schema()).unwrap()["name"], "labels");
    let fields = labels.fields();
    assert_eq!(fields[0].name(), "labels");
    assert_eq!(fields[0].related_value().map(|value| value.name()), Some("labels"));
    assert_eq!(fields[0].json_schema().as_value()["type"], "array");
    let picker = Box::new(<Picker as CustomField>::new(Post::BODY, PickerProps { zoom: 1 })).into_spec();
    assert!(picker.fields()[0].related_value().is_none());
}

#[test]
fn a_custom_columns_cells_and_a_custom_entry_carry_their_props() {
    let column = <Picker as CustomColumn>::new(Post::TITLE, PickerProps { zoom: 3 }).sortable();
    let column: Box<dyn TableColumn<Post>> = Box::new(column);
    let column = column.into_spec();
    let schema = serde_json::to_value(column.to_schema()).unwrap();
    assert_eq!(
        (
            &schema["component"],
            &schema["custom"],
            &schema["props"],
            &schema["sortable"]
        ),
        (
            &json!("MapPreview"),
            &json!("column"),
            &json!({ "zoom": 3 }),
            &json!(true)
        )
    );

    let entry = <Picker as CustomEntry>::new(Post::TITLE, PickerProps { zoom: 5 }).label("Map");
    let entry: Box<dyn InfolistComponent<Post>> = Box::new(entry);
    let entry = entry.into_spec();
    let schema = serde_json::to_value(entry.to_schema()).unwrap();
    assert_eq!(
        schema,
        json!({
            "component": "MapPreview",
            "custom": "entry",
            "name": "title",
            "label": "Map",
            "props": { "zoom": 5 },
        })
    );
    assert_eq!(entry.entries()[0].entry.base().name(), "title");
}

#[test]
fn a_computed_custom_column_and_entry_show_what_their_closure_returns() {
    let place = |_: &Post| Some("Hà Nội".to_owned());
    let column = <Picker as CustomColumn>::computed("place", PickerProps { zoom: 3 }, place)
        .sortable_by([Post::BODY])
        .searchable_by([Post::TITLE]);
    let column: Box<dyn TableColumn<Post>> = Box::new(column);
    let column = column.into_spec();
    let schema = serde_json::to_value(column.to_schema()).unwrap();
    assert_eq!(
        (
            &schema["name"],
            &schema["sortable"],
            &schema["searchable"],
            schema.get("lazy")
        ),
        (&json!("place"), &json!(true), &json!(true), None)
    );
    let record = ErasedRecord::new("posts", &Post);
    assert_eq!(column.state(&record), Some(json!("Hà Nội")));

    let entry = <Picker as CustomEntry>::computed("place", PickerProps { zoom: 5 }, place);
    let entry: Box<dyn InfolistComponent<Post>> = Box::new(entry);
    let entry = entry.into_spec();
    let shown = &entry.entries()[0].entry;
    assert_eq!(shown.base().name(), "place");
    assert!(shown.computes("place"));
    assert_eq!(shown.state(&record, &serde_json::Map::new()).unwrap(), json!("Hà Nội"));
}

/// Each post's scans, whose URLs carry a signature that each read signs again.
struct Scans;

impl RelatedValue<Post> for Scans {
    type Value = Vec<String>;

    async fn load(&self, records: &[&Post], _read: &crate::form::Read) -> laravel::Result<Vec<Vec<String>>> {
        Ok(records.iter().map(|_| Vec::new()).collect())
    }

    fn version(&self, urls: &Vec<String>) -> Value {
        json!(urls.iter().map(|url| url.split('?').next()).collect::<Vec<_>>())
    }

    async fn save(
        &self,
        _record: &Post,
        _value: Vec<String>,
        _save: &crate::form::Save<'_>,
    ) -> laravel::Result<Option<crate::form::Change>> {
        Ok(None)
    }
}

#[test]
fn a_related_value_versions_what_its_version_gives() {
    let scans = Box::new(Labels::related::<Post, _>("scans", (), Scans)).into_spec();
    let scans = scans.fields()[0].related_value().expect("a related value");
    let signed = |urls: Value| scans.versioned(urls);
    assert_eq!(
        signed(json!(["a.png?signature=1"])),
        signed(json!(["a.png?signature=2"])),
        "a signature that each read changes moves no version"
    );
    assert_ne!(
        signed(json!(["a.png?signature=1"])),
        signed(json!(["b.png?signature=1"]))
    );
    assert_eq!(
        signed(json!({ "a": 1 })),
        json!({ "a": 1 }),
        "a value that it doesn't read versions as it is"
    );

    let labels = Box::new(Labels::related::<Post, _>("labels", (), Labels)).into_spec();
    let labels = labels.fields()[0].related_value().expect("a related value");
    assert_eq!(
        labels.versioned(json!(["news"])),
        json!(["news"]),
        "a value versions its JSON by default"
    );
}

#[test]
fn a_custom_entry_of_a_related_value_is_named_after_its_field() {
    struct LabelList;

    impl CustomEntry for LabelList {
        const COMPONENT: &'static str = "LabelList";
        type Props = ();
        type Value = Vec<String>;
    }

    let entry = LabelList::related::<Labels, Post>("labels", ()).label("Labels");
    let entry: Box<dyn InfolistComponent<Post>> = Box::new(entry);
    let entry = entry.into_spec();
    assert_eq!(
        serde_json::to_value(entry.to_schema()).unwrap(),
        json!({
            "component": "LabelList",
            "custom": "entry",
            "name": "labels",
            "label": "Labels",
            "props": null,
        })
    );
    assert_eq!(entry.entries()[0].entry.base().name(), "labels");
}

#[test]
fn a_custom_field_is_live_as_a_built_in_is() {
    async fn keep(_: &mut crate::form::FormState<Post>, _: &()) -> laravel::Result<()> {
        Ok(())
    }
    let picker = <Picker as CustomField>::new(Post::BODY, PickerProps { zoom: 12 })
        .live_on_blur()
        .after_state_updated(keep);
    let schema = serde_json::to_value(Box::new(picker).into_spec().to_schema()).unwrap();
    assert_eq!(schema["live"], json!({ "onBlur": true }));
}

#[test]
fn a_custom_column_searches_aligns_and_describes_as_a_text_column_does() {
    let column = <Picker as CustomColumn>::new(Post::TITLE, PickerProps { zoom: 3 })
        .searchable_individually()
        .alignment(schema::Alignment::End)
        .tooltip("Where it is")
        .description(Post::BODY)
        .description_with(|_: &Post| Some("Hà Nội".to_owned()));
    let column: Box<dyn TableColumn<Post>> = Box::new(column);
    let column = column.into_spec();
    let schema = serde_json::to_value(column.to_schema()).unwrap();
    assert_eq!(
        (
            &schema["searchable"],
            &schema["searchableIndividually"],
            &schema["alignment"],
            &schema["tooltip"],
            &schema["description"],
        ),
        (
            &json!(true),
            &json!(true),
            &json!("end"),
            &json!("Where it is"),
            &json!("body")
        )
    );
    assert_eq!(column.column().description(), Some("body"));
    let cell = column.cell_state(&ErasedRecord::new("posts", &Post)).unwrap();
    assert_eq!(cell.description.as_deref(), Some("Hà Nội"));
    assert_eq!(cell.tooltip, None);
}

/// Where each note was written, which a table of their own would hold.
#[derive(Clone)]
struct Note(i64);

struct Places(Arc<AtomicUsize>);

impl RelatedValue<Note> for Places {
    type Value = Option<String>;

    async fn load(&self, notes: &[&Note], _read: &crate::form::Read) -> laravel::Result<Vec<Option<String>>> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(notes
            .iter()
            .map(|note| (note.0 == 1).then(|| "Hà Nội".to_owned()))
            .collect())
    }

    async fn save(
        &self,
        _note: &Note,
        _value: Option<String>,
        _save: &crate::form::Save<'_>,
    ) -> laravel::Result<Option<crate::form::Change>> {
        Ok(None)
    }
}

#[tokio::test]
async fn a_related_custom_column_loads_a_pages_values_after_the_rows_in_one_call() {
    let calls = Arc::new(AtomicUsize::new(0));
    let place =
        <Picker as CustomColumn>::related::<Note, _>("place", PickerProps { zoom: 4 }, Places(Arc::clone(&calls)))
            .label("Written in")
            .tooltip("Where the note was written");
    let table = TableSpec::from(Table::<Note>::new().columns((place,)));
    let schema = serde_json::to_value(&table.to_schema().columns[0]).unwrap();
    assert_eq!(
        (&schema["component"], &schema["name"], &schema["props"], &schema["lazy"]),
        (
            &json!("MapPreview"),
            &json!("place"),
            &json!({ "zoom": 4 }),
            &json!(true)
        )
    );
    assert!(table.has_lazy_columns());
    let first = Note(1);
    let second = Note(2);
    let records = [ErasedRecord::new("notes", &first), ErasedRecord::new("notes", &second)];
    assert!(
        table.computed_states(&records[0], LazyStates::Loaded).is_empty(),
        "the rows leave the value out"
    );
    assert_eq!(
        table.computed_states(&records[0], LazyStates::Inline)["place"],
        Value::Null,
        "rows that carry their lazy values show none"
    );
    let states = table.loaded_states(&records).await.expect("the values");
    assert_eq!(
        states.into_iter().map(Value::Object).collect::<Vec<_>>(),
        [json!({ "place": "Hà Nội" }), json!({ "place": null })]
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1, "one load reads the page");

    let stored = Table::<Post>::new().columns((<Picker as CustomColumn>::new(Post::TITLE, PickerProps { zoom: 3 }),));
    let stored = TableSpec::from(stored);
    assert!(!stored.has_lazy_columns());
    assert!(stored.to_schema().columns[0].props.get("lazy").is_none());
}

#[test]
fn custom_filters_and_layouts_name_their_component() {
    #[derive(Serialize, serde::Deserialize)]
    struct Near {
        km: u32,
    }

    impl Input for Near {
        fn decode(values: serde_json::Map<String, Value>) -> laravel::Result<Self> {
            Ok(serde_json::from_value(Value::Object(values))?)
        }
    }

    struct Radius;

    impl CustomFilter for Radius {
        const COMPONENT: &'static str = "VenueRadius";
        type Props = PickerProps;
        type Value = Near;
    }

    impl CustomLayout for Radius {
        const COMPONENT: &'static str = "Postcard";
        type Props = ();
    }

    let filter = <Radius as CustomFilter>::new::<Post>("near", PickerProps { zoom: 11 });
    let schema = serde_json::to_value(TableFilter::into_spec(Box::new(filter)).to_schema()).unwrap();
    assert_eq!(
        (&schema["component"], &schema["custom"], &schema["props"]),
        (&json!("VenueRadius"), &json!("filter"), &json!({ "zoom": 11 }))
    );

    let layout: HostLayout<dyn FormComponent<Post>> = <Radius as CustomLayout>::new(());
    let schema = serde_json::to_value(Box::new(layout).into_spec().to_schema()).unwrap();
    assert_eq!(
        schema,
        json!({ "component": "Postcard", "custom": "layout", "props": null, "children": [] })
    );
}

/// A plugin's words, which its component shows.
#[derive(Serialize)]
struct WordedProps {
    heading: Label,
    count: Label,
}

fn worded() -> WordedProps {
    WordedProps {
        heading: "Calendar".into(),
        count: ":count meetups this week".into(),
    }
}

struct Worded;

impl CustomField for Worded {
    const COMPONENT: &'static str = "WordedField";
    type Props = WordedProps;
    type Value = String;
}

impl CustomColumn for Worded {
    const COMPONENT: &'static str = "WordedColumn";
    type Props = WordedProps;
    type Value = String;
}

impl CustomEntry for Worded {
    const COMPONENT: &'static str = "WordedEntry";
    type Props = WordedProps;
    type Value = String;
}

impl CustomLayout for Worded {
    const COMPONENT: &'static str = "WordedLayout";
    type Props = WordedProps;
}

#[derive(Serialize, serde::Deserialize)]
struct Within {
    km: u32,
}

impl Input for Within {}

impl CustomFilter for Worded {
    const COMPONENT: &'static str = "WordedFilter";
    type Props = WordedProps;
    type Value = Within;
}

#[laravel::test(app = application)]
fn a_label_in_a_custom_components_props_reads_in_the_requests_locale(_app: laravel::Application) {
    let field = Box::new(<Worded as CustomField>::new(Post::TITLE, worded())).into_spec();
    let column: Box<dyn TableColumn<Post>> = Box::new(<Worded as CustomColumn>::new(Post::TITLE, worded()));
    let column = column.into_spec();
    let entry: Box<dyn InfolistComponent<Post>> = Box::new(<Worded as CustomEntry>::new(Post::TITLE, worded()));
    let entry = entry.into_spec();
    let filter = TableFilter::into_spec(Box::new(<Worded as CustomFilter>::new::<Post>("near", worded())));
    let layout: HostLayout<dyn FormComponent<Post>> = <Worded as CustomLayout>::new(worded());
    let layout = Box::new(layout).into_spec();
    let props = || {
        [
            serde_json::to_value(field.to_schema()).unwrap(),
            serde_json::to_value(column.to_schema()).unwrap(),
            serde_json::to_value(entry.to_schema()).unwrap(),
            serde_json::to_value(filter.to_schema()).unwrap(),
            serde_json::to_value(layout.to_schema()).unwrap(),
        ]
        .map(|schema| schema["props"].clone())
    };
    assert_eq!(
        props(),
        [(); 5].map(|()| json!({ "heading": "Calendar", "count": ":count meetups this week" }))
    );
    crate::i18n::set_locale("vi");
    assert_eq!(
        props(),
        [(); 5].map(|()| json!({ "heading": "Lịch", "count": ":count buổi gặp tuần này" })),
        "each schema serializes the props again, in the request's locale"
    );
}

#[test]
#[should_panic(expected = "a custom component's props must serialize to JSON")]
fn props_that_dont_serialize_keep_the_panel_from_booting() {
    struct Keyed;
    impl CustomColumn for Keyed {
        const COMPONENT: &'static str = "Keyed";
        type Props = std::collections::BTreeMap<(u8, u8), u8>;
        type Value = String;
    }
    let _ = Keyed::new(Post::TITLE, [((1, 2), 3)].into());
}

#[test]
fn a_custom_widget_loads_when_visible_as_a_chart_does() {
    use crate::widgets::{CustomWidget, WidgetContent};

    #[derive(Serialize)]
    struct ReadersMap;

    impl CustomWidget for ReadersMap {
        const COMPONENT: &'static str = "ReadersMap";
        const WHEN_VISIBLE: bool = true;
    }

    const { assert!(<ReadersMap as WidgetContent>::WHEN_VISIBLE) };
    assert_eq!(<ReadersMap as WidgetContent>::COMPONENT, "ReadersMap");
}

#[test]
#[should_panic(expected = "`COMPONENT` is empty")]
fn a_custom_component_needs_a_name() {
    struct Nameless;
    impl CustomColumn for Nameless {
        const COMPONENT: &'static str = " ";
        type Props = ();
        type Value = String;
    }
    let _ = Nameless::new(Post::TITLE, ());
}
