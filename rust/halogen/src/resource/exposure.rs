// Each interface is declared on its own, so opening a record to one never opens it to the other.

use std::fmt;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::ai::Operation;
use crate::form::FormData;
use crate::{ErasedRecord, Input};

type Values = Map<String, Value>;

/// What a resource opens to AI or to the panel's HTTP API, as
/// [`AiAccess`](crate::ai::AiAccess) and [`ApiAccess`](crate::api::ApiAccess) declare it: its
/// operations, its actions and bulk actions by wire name, its relation managers by relation, and the
/// fields kept out of every answer. A call is checked against it before the credential's grant and
/// the user's policies, so it never widens what a user may do.
///
/// [`ResourceSchema::ai_access`](crate::resource::ResourceSchema::ai_access) and
/// [`ResourceSchema::api_access`](crate::resource::ResourceSchema::api_access) hand it out.
#[derive(Clone)]
pub struct Exposure {
    pub(crate) reads: bool,
    pub(crate) creates: bool,
    pub(crate) updates: bool,
    pub(crate) deletes: bool,
    pub(crate) actions: Vec<&'static str>,
    pub(crate) bulk_actions: Vec<&'static str>,
    pub(crate) relation_managers: Vec<&'static str>,
    pub(crate) excluded_fields: Vec<&'static str>,
    pub(crate) discussion_fields: Option<Vec<&'static str>>,
    pub(crate) description: Option<String>,
    pub(crate) representation: Option<Representation>,
    pub(crate) input: Option<InputMapping>,
    pub(crate) action_tools: Vec<ActionToolSpec>,
    // Everything that the resource has is open, as it is to the application's own code.
    pub(crate) is_whole: bool,
    // The resource says nothing of its own, so the panel may open its reads.
    pub(crate) is_undeclared: bool,
}

impl Default for Exposure {
    fn default() -> Self {
        Self::none()
    }
}

impl Exposure {
    pub(crate) const fn none() -> Self {
        Self {
            reads: false,
            creates: false,
            updates: false,
            deletes: false,
            actions: Vec::new(),
            bulk_actions: Vec::new(),
            relation_managers: Vec::new(),
            excluded_fields: Vec::new(),
            discussion_fields: None,
            description: None,
            representation: None,
            input: None,
            action_tools: Vec::new(),
            is_whole: false,
            is_undeclared: false,
        }
    }

    pub(crate) const fn undeclared() -> Self {
        let mut exposure = Self::none();
        exposure.is_undeclared = true;
        exposure
    }

    /// What a panel opens that opens the resource to AI: what the resource declares, or its reads.
    pub(crate) fn opened(&self) -> Self {
        let mut exposure = self.clone();
        exposure.reads |= exposure.is_undeclared;
        exposure.is_undeclared = false;
        exposure
    }

    pub(crate) const fn whole() -> Self {
        let mut exposure = Self::none();
        exposure.is_whole = true;
        exposure.reads = true;
        exposure.creates = true;
        exposure.updates = true;
        exposure.deletes = true;
        exposure
    }

    pub(crate) const fn read() -> Self {
        let mut exposure = Self::none();
        exposure.reads = true;
        exposure
    }

    /// Whether the resource opens anything at all: a resource that doesn't is left out of what the
    /// interface describes.
    pub fn is_open(&self) -> bool {
        self.reads
            || self.creates
            || self.updates
            || self.deletes
            || self.has_actions()
            || !self.relation_managers.is_empty()
    }

    /// Whether it opens an action or a bulk action.
    pub fn has_actions(&self) -> bool {
        !self.actions.is_empty() || !self.bulk_actions.is_empty()
    }

    /// Whether it opens `operation`: a client describes a resource that opens anything, and lists,
    /// reads and searches its records when it opens reads.
    pub fn allows(&self, operation: &Operation<'_>) -> bool {
        match operation {
            Operation::Describe => self.is_open(),
            Operation::List | Operation::Read | Operation::Search => self.reads,
            Operation::Create => self.creates,
            Operation::Update => self.updates,
            Operation::Delete => self.deletes,
            Operation::Action(name) => self.actions.iter().any(|action| action == name),
            Operation::BulkAction(name) => self.bulk_actions.iter().any(|action| action == name),
            Operation::Relationship(name) => self.relation_managers.iter().any(|relation| relation == name),
        }
    }

    /// The wire names of the actions that it opens, which run on one record or on none.
    pub fn actions(&self) -> &[&'static str] {
        &self.actions
    }

    /// The wire names of the bulk actions that it opens.
    pub fn bulk_actions(&self) -> &[&'static str] {
        &self.bulk_actions
    }

    /// The relations whose managers it opens.
    pub fn relation_managers(&self) -> &[&'static str] {
        &self.relation_managers
    }

    /// The columns of the fields that it keeps out of every answer, whoever asks, and that a client
    /// may then never search, filter, sort or aggregate either, since a match would tell their value.
    pub fn excluded_fields(&self) -> &[&'static str] {
        &self.excluded_fields
    }

    /// The columns that the assistant reads in a record's discussion, or none where nobody asks it
    /// there.
    pub fn discussion_fields(&self) -> Option<&[&'static str]> {
        self.discussion_fields.as_deref()
    }

    /// What the resource is for, in the words that a client reads.
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// `record`'s representation as the host's type replaces the pages' projection with, or none
    /// when the resource keeps the projection.
    ///
    /// # Errors
    ///
    /// Fails with a `500` when `record` isn't one of the resource's model's records, or when the
    /// representation doesn't serialize.
    pub fn represent(&self, record: &ErasedRecord<'_>) -> Option<laravel::Result<Value>> {
        self.representation
            .map(|representation| (representation.serialize)(record))
    }

    /// The JSON Schema 2020-12 of the representation that replaces the pages' projection, or none
    /// when the resource keeps the projection.
    pub fn representation_schema(&self) -> Option<schemars::Schema> {
        self.representation.map(|representation| (representation.schema)())
    }

    /// The form's values that a write's input `values` maps to, when the resource takes its own
    /// input in place of the form's, or none when it takes the form's.
    ///
    /// # Errors
    ///
    /// Fails when `values` don't decode as the input.
    pub fn form_values(&self, values: Values) -> Option<laravel::Result<Values>> {
        self.input.map(|input| (input.decode)(values))
    }

    /// The JSON Schema 2020-12 of the input that a write takes in place of the form's, or none when
    /// it takes the form's.
    pub fn input_schema(&self) -> Option<schemars::Schema> {
        self.input.map(|input| (input.schema)())
    }

    pub(crate) fn push_action(&mut self, name: &'static str) {
        push(&mut self.actions, name);
    }

    /// The tool of its own that the action named `name` runs with, which `AiAccess::action_with` gives
    /// it: none for an action that runs as its modal does.
    pub(crate) fn action_tool(&self, name: &str) -> Option<&ActionToolSpec> {
        self.action_tools.iter().find(|tool| tool.action == name)
    }

    pub(crate) fn push_action_tool(&mut self, tool: ActionToolSpec) {
        self.push_action(tool.action);
        self.action_tools.retain(|declared| declared.action != tool.action);
        self.action_tools.push(tool);
    }

    pub(crate) fn push_bulk_action(&mut self, name: &'static str) {
        push(&mut self.bulk_actions, name);
    }

    pub(crate) fn push_relation_manager(&mut self, relationship: &'static str) {
        push(&mut self.relation_managers, relationship);
    }

    pub(crate) fn exclude_fields(&mut self, columns: Vec<&'static str>) {
        for column in columns {
            push(&mut self.excluded_fields, column);
        }
    }
}

fn push(names: &mut Vec<&'static str>, name: &'static str) {
    if !names.contains(&name) {
        names.push(name);
    }
}

impl fmt::Debug for Exposure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Exposure")
            .field("reads", &self.reads)
            .field("creates", &self.creates)
            .field("updates", &self.updates)
            .field("deletes", &self.deletes)
            .field("actions", &self.actions)
            .field("bulk_actions", &self.bulk_actions)
            .field("relation_managers", &self.relation_managers)
            .field("excluded_fields", &self.excluded_fields)
            .field("discussion_fields", &self.discussion_fields)
            .field("description", &self.description)
            .field("has_representation", &self.representation.is_some())
            .field("has_input", &self.input.is_some())
            .field(
                "action_tools",
                &self.action_tools.iter().map(|tool| tool.action).collect::<Vec<_>>(),
            )
            .finish()
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Representation {
    serialize: fn(&ErasedRecord<'_>) -> laravel::Result<Value>,
    schema: fn() -> schemars::Schema,
}

impl Representation {
    pub(crate) fn of<M, T>() -> Self
    where
        M: Send + Sync + 'static,
        T: Serialize + schemars::JsonSchema + for<'a> From<&'a M>,
    {
        Self {
            serialize: crate::macro_support::represent::<M, T>,
            schema: || {
                schemars::SchemaGenerator::new(schemars::generate::SchemaSettings::draft2020_12())
                    .into_root_schema_for::<T>()
            },
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct InputMapping {
    decode: fn(Values) -> laravel::Result<Values>,
    schema: fn() -> schemars::Schema,
}

impl InputMapping {
    pub(crate) fn of<M, I>() -> Self
    where
        I: Input + Into<FormData<M>>,
    {
        Self {
            decode: |values| Ok(I::decode(values)?.into().into_values()),
            schema: I::json_schema,
        }
    }

    // The whole input of a resource without pages, whose write checks and decodes it.
    pub(crate) fn whole<I: Input>() -> Self {
        Self {
            decode: Ok,
            schema: I::json_schema,
        }
    }
}

/// What an action's tool says and takes in place of the action's modal.
#[derive(Clone)]
pub(crate) struct ActionToolSpec {
    pub(crate) action: &'static str,
    pub(crate) description: Option<String>,
    pub(crate) input: Option<ActionInput>,
}

/// An input that a client fills in place of an action's modal, which turns into the modal's.
#[derive(Clone, Copy)]
pub(crate) struct ActionInput {
    decode: fn(Values) -> laravel::Result<Values>,
    schema: fn() -> schemars::Schema,
}

impl ActionInput {
    pub(crate) fn of<I, T>() -> Self
    where
        I: Input,
        T: Input + Into<I>,
    {
        Self {
            decode: |values| {
                let modal: I = T::decode(values)?.into();
                match serde_json::to_value(modal)? {
                    Value::Object(values) => Ok(values),
                    _ => Ok(Values::new()),
                }
            },
            schema: T::json_schema,
        }
    }

    /// `values`, the client's, decoded and turned into the modal's values, which the modal's own rules check after.
    pub(crate) fn decode(&self, values: Values) -> laravel::Result<Values> {
        (self.decode)(values)
    }

    /// The JSON Schema of the values that a client sends.
    pub(crate) fn schema(&self) -> Value {
        (self.schema)().to_value()
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::json;

    use super::*;

    struct Note {
        title: String,
        fee: i64,
    }

    #[derive(Serialize)]
    struct NoteSummary {
        title: String,
    }

    impl From<&Note> for NoteSummary {
        fn from(note: &Note) -> Self {
            Self {
                title: note.title.clone(),
            }
        }
    }

    impl schemars::JsonSchema for NoteSummary {
        fn schema_name() -> std::borrow::Cow<'static, str> {
            "NoteSummary".into()
        }

        fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
            schemars::json_schema!({
                "type": "object",
                "properties": { "title": { "type": "string" } },
                "required": ["title"],
            })
        }
    }

    #[derive(Serialize, Deserialize)]
    struct NewNote {
        heading: String,
    }

    impl Input for NewNote {
        fn json_schema() -> schemars::Schema {
            schemars::json_schema!({
                "type": "object",
                "properties": { "heading": { "type": "string" } },
                "required": ["heading"],
            })
        }
    }

    impl From<NewNote> for FormData<Note> {
        fn from(note: NewNote) -> Self {
            Self::from_values(Map::from_iter([("title".to_owned(), Value::String(note.heading))]))
        }
    }

    #[test]
    fn reads_open_every_read_and_nothing_else() {
        let exposure = Exposure::read();
        for operation in [Operation::Describe, Operation::List, Operation::Read, Operation::Search] {
            assert!(exposure.allows(&operation), "{operation:?}");
        }
        for operation in [
            Operation::Create,
            Operation::Update,
            Operation::Delete,
            Operation::Action("publish"),
            Operation::BulkAction("publish"),
        ] {
            assert!(!exposure.allows(&operation), "{operation:?}");
        }
        assert!(!Exposure::none().is_open());
        assert!(!Exposure::none().allows(&Operation::Describe));
    }

    #[test]
    fn an_action_opens_by_its_wire_name_and_where_it_runs() {
        let mut exposure = Exposure::none();
        exposure.push_action("send-issue");
        exposure.push_action("send-issue");
        assert_eq!(exposure.actions(), ["send-issue"]);
        assert!(exposure.is_open());
        assert!(
            exposure.allows(&Operation::Describe),
            "the client learns the action's input"
        );
        assert!(exposure.allows(&Operation::Action("send-issue")));
        assert!(!exposure.allows(&Operation::BulkAction("send-issue")));
        assert!(!exposure.allows(&Operation::List));
    }

    #[test]
    fn a_representation_answers_for_the_record_with_its_schema() {
        let mut exposure = Exposure::read();
        assert!(
            exposure.represent(&ErasedRecord::new("notes", &())).is_none(),
            "the projection answers by default"
        );
        exposure.representation = Some(Representation::of::<Note, NoteSummary>());
        let note = Note {
            title: "Rust in production".to_owned(),
            fee: 300,
        };
        assert_eq!(note.fee, 300);
        assert_eq!(
            exposure.represent(&ErasedRecord::new("notes", &note)).unwrap().unwrap(),
            json!({ "title": "Rust in production" })
        );
        assert_eq!(
            exposure
                .represent(&ErasedRecord::new("notes", &"another model"))
                .unwrap()
                .unwrap_err()
                .status(),
            500
        );
        let schema = exposure.representation_schema().unwrap();
        assert_eq!(
            schema.get("$schema"),
            Some(&json!("https://json-schema.org/draft/2020-12/schema"))
        );
        assert_eq!(schema.get("required"), Some(&json!(["title"])));
    }

    #[test]
    fn an_input_maps_to_the_form_s_values() {
        let mut exposure = Exposure::none();
        let values = Map::from_iter([("heading".to_owned(), json!("Hello"))]);
        assert!(exposure.form_values(values.clone()).is_none());
        assert!(exposure.input_schema().is_none());
        exposure.input = Some(InputMapping::of::<Note, NewNote>());
        assert_eq!(
            exposure.input_schema().unwrap().get("required"),
            Some(&json!(["heading"]))
        );
        assert_eq!(
            exposure.form_values(values).unwrap().unwrap(),
            Map::from_iter([("title".to_owned(), json!("Hello"))])
        );
        assert!(exposure.form_values(Map::new()).unwrap().is_err());
    }

    #[derive(Serialize, Deserialize)]
    struct Schedule {
        publish_on: Option<String>,
    }

    impl Input for Schedule {}

    #[derive(Serialize, Deserialize)]
    struct ScheduleForAgents {
        day: String,
    }

    impl Input for ScheduleForAgents {
        fn json_schema() -> schemars::Schema {
            schemars::json_schema!({ "type": "object", "properties": { "day": { "format": "date" } } })
        }
    }

    impl From<ScheduleForAgents> for Schedule {
        fn from(agent: ScheduleForAgents) -> Self {
            Self {
                publish_on: Some(format!("{}T09:00:00Z", agent.day)),
            }
        }
    }

    #[test]
    fn an_action_s_tool_takes_its_own_input_and_gives_the_modal_s() {
        let input = ActionInput::of::<Schedule, ScheduleForAgents>();

        let values = Map::from_iter([("day".to_owned(), json!("2027-01-05"))]);
        assert_eq!(
            input.decode(values).unwrap(),
            Map::from_iter([("publish_on".to_owned(), json!("2027-01-05T09:00:00Z"))])
        );
        assert_eq!(input.schema()["properties"]["day"]["format"], "date");
        assert!(
            input
                .decode(Map::from_iter([("publish_on".to_owned(), json!(1))]))
                .is_err()
        );
    }
}
