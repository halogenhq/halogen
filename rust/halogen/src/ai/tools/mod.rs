// The panel's tools for AI, each a door into the panel's own reads, writes and actions for one user, whoever calls it. A
// closed resource and a record outside the user's scope are "not found" alike, so that neither is revealed.

mod create;
mod delete;
mod describe;
mod get;
mod links;
mod list;
mod relationships;
mod run_action;
mod search;
mod update;

use std::any::TypeId;
use std::pin::Pin;
use std::sync::{Arc, LazyLock};

use laravel::queue::BatchId;
use laravel::validation::InvalidInput;
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use super::{Decision, Grant, Operation, ResourceScope, Scope, can, reads};
use crate::activity_log::timeline::Narrowing;
use crate::events::{AiToolCalled, AiToolOutcome, FieldChange, Origin, dispatch_security};
use crate::macro_support::pinned;
use crate::panel::AnyPanel;
use crate::records::{Interface, ResourceError, StaleRecord, UserRecords, WrittenRecord};
use crate::schema::{ActivityChange, ProposalInput, ProposalRecord};
use crate::tenancy::{Identified, TenantOwnership};
use crate::{PanelUser, Resource};

/// A tool that the panel gives AI, by its wire name: an MCP client calls it on the panel's server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Tool {
    /// `describe-resources`: the resources that the client reaches, and each one's fields, filters,
    /// sorts, search, writes and actions, with their JSON Schemas.
    DescribeResources,
    /// `list-records`: a page of a resource's records, searched, filtered and sorted as its list is.
    ListRecords,
    /// `get-record`: one record as its View page shows it, with its version token.
    GetRecord,
    /// `search-records`: the panel's global search across the resources.
    SearchRecords,
    /// `create-record`: a record, created through the resource's own create.
    CreateRecord,
    /// `update-record`: some fields of a record, saved through the resource's own update.
    UpdateRecord,
    /// `delete-record`: a record, deleted as the panel's delete action does, once the user confirms.
    DeleteRecord,
    /// `run-action`: an action on a record, on a selection of records, on a resource or on the panel,
    /// run as the panel runs it, once the user confirms one that can't be undone.
    RunAction,
}

impl Tool {
    /// Every tool, in the order that the server lists them.
    pub const ALL: [Self; 8] = [
        Self::DescribeResources,
        Self::ListRecords,
        Self::GetRecord,
        Self::SearchRecords,
        Self::CreateRecord,
        Self::UpdateRecord,
        Self::DeleteRecord,
        Self::RunAction,
    ];

    /// The tool's wire name, such as `list-records`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::DescribeResources => "describe-resources",
            Self::ListRecords => "list-records",
            Self::GetRecord => "get-record",
            Self::SearchRecords => "search-records",
            Self::CreateRecord => "create-record",
            Self::UpdateRecord => "update-record",
            Self::DeleteRecord => "delete-record",
            Self::RunAction => "run-action",
        }
    }

    /// The tool whose wire name is `name`.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tool| tool.name() == name)
    }

    pub(crate) const fn operation(self) -> Option<Operation<'static>> {
        Some(match self {
            Self::DescribeResources => Operation::Describe,
            Self::ListRecords => Operation::List,
            Self::GetRecord => Operation::Read,
            Self::SearchRecords => Operation::Search,
            Self::CreateRecord => Operation::Create,
            Self::UpdateRecord => Operation::Update,
            Self::DeleteRecord => Operation::Delete,
            Self::RunAction => return None,
        })
    }

    pub(crate) const fn writes(self) -> bool {
        matches!(
            self,
            Self::CreateRecord | Self::UpdateRecord | Self::DeleteRecord | Self::RunAction
        )
    }

    // As every panel has it, before a resource or a credential narrows it.
    fn declared(self) -> Definition {
        let (title, description, (input, output)) = match self {
            Self::DescribeResources => (
                "Describe resources",
                "Describes the resources that you may reach, or the one you name: its fields, its list's tabs, \
                 lenses, filters, sorts and groups, what a create and an update take, its actions and relationships, \
                 and the tools that apply to it, with JSON Schemas. Call it before you filter or sort a list, write \
                 a record or run an action.",
                schemas::<describe::Arguments, describe::Output>(),
            ),
            Self::ListRecords => (
                "List records",
                "Lists a page of a resource's records, as its list in the admin panel does, each with its key, \
                 title, `url` and attributes. To count the records that match, ask for one with `per_page` 1 and \
                 read `count`. A long text comes cut, with its length.",
                schemas::<list::Arguments, list::Output>(),
            ),
            Self::GetRecord => (
                "Get a record",
                "Reads one record as its View page shows it, with its `url`, its `version`, which a write sends \
                 back, and its related records. A long text comes cut, with its length: name the attribute in \
                 `field` to read it whole.",
                schemas::<get::Arguments, get::Output>(),
            ),
            Self::SearchRecords => (
                "Search records",
                "Searches every resource that you may search for records by their words, and gives the resource, \
                 key, title and `url` of each.",
                schemas::<search::Arguments, search::Output>(),
            ),
            Self::CreateRecord => (
                "Create a record",
                "Creates a record from `values`, as the resource's `create` schema describes them. An invalid value \
                 is refused with its field's error, and nothing is written.",
                schemas::<create::Arguments, Saved>(),
            ),
            Self::UpdateRecord => (
                "Update a record",
                "Saves the fields in `values` of a record, as the resource's `update` schema describes them, and \
                 leaves its others as they are. When someone saved the record since `version`, nothing is written, \
                 and the error holds its current values and version. An invalid value is refused with its field's \
                 error.",
                schemas::<update::Arguments, Saved>(),
            ),
            Self::DeleteRecord => (
                "Delete a record",
                "Deletes a record, once the user confirms it.",
                schemas::<delete::Arguments, delete::Output>(),
            ),
            Self::RunAction => (
                "Run an action",
                "Runs an action of a resource: one on a record takes its key in `keys`, a bulk action takes `keys` \
                 or a `selection`, and one of the resource as a whole takes neither. Without `resource`, it runs one \
                 of the admin panel's own `panelActions`. With `relationship` and `record`, it links the related \
                 records in `keys` to the record or unlinks them. An action that requires versions takes `version`, \
                 or `versions` by key for a bulk action. The user confirms an unlink and what can't be undone first. \
                 The answer gives the outcome on each record.",
                schemas::<run_action::Arguments, run_action::Output<'static>>(),
            ),
        };
        Definition {
            tool: self,
            title,
            description,
            input,
            output,
            is_destructive: self == Self::DeleteRecord,
            // The same versioned update twice writes nothing the second time.
            is_idempotent: matches!(self, Self::UpdateRecord | Self::DeleteRecord),
        }
    }

    // With the slugs of the resources that it applies to.
    pub(crate) fn definition(self, slugs: &[&str], is_destructive: bool) -> Definition {
        static DECLARED: LazyLock<Vec<Definition>> =
            LazyLock::new(|| Tool::ALL.into_iter().map(Tool::declared).collect());
        let mut definition = DECLARED
            .iter()
            .find(|declared| declared.tool == self)
            .expect("each tool is declared")
            .clone();
        if self != Self::SearchRecords {
            definition.input["properties"]["resource"]["enum"] = json!(slugs);
        }
        definition.is_destructive |= self == Self::RunAction && is_destructive;
        definition
    }
}

/// A tool as a model reads it: its texts, the JSON Schemas of what it takes and answers, and hints of
/// what a call may do, by which nobody is authorized.
#[derive(Debug, Clone)]
pub(crate) struct Definition {
    pub(crate) tool: Tool,
    pub(crate) title: &'static str,
    pub(crate) description: &'static str,
    pub(crate) input: Map<String, Value>,
    pub(crate) output: Map<String, Value>,
    pub(crate) is_destructive: bool,
    pub(crate) is_idempotent: bool,
}

// The same output schema covers successful calls and structured tool errors.
fn schemas<A: JsonSchema, O: JsonSchema>() -> (Map<String, Value>, Map<String, Value>) {
    let draft = SchemaSettings::draft2020_12;
    (schema::<A>(draft()), schema::<Payload<O>>(draft().for_serialize()))
}

fn schema<T: JsonSchema>(settings: SchemaSettings) -> Map<String, Value> {
    let mut schema = settings.into_generator().into_root_schema_for::<T>();
    let mut schema = std::mem::take(schema.ensure_object());
    // The type's name and doc, which tell a model nothing.
    schema.remove("title");
    schema.remove("description");
    schema
}

/// The panel's tools for one user, within a grant.
pub(crate) struct Toolbox<'a, U> {
    pub(crate) panel: &'a AnyPanel<U>,
    pub(crate) user: &'a U,
    pub(crate) grant: &'a Grant,
    /// The wire names of the actions of the panel and of its pages that the caller opens.
    pub(crate) actions: &'a [&'static str],
}

/// The user's yes to a call. A tool asks for it past the resource's gates, so that a call that they
/// refuse doesn't use it up.
pub(crate) trait Approval: Send + Sync {
    fn is_given(&self) -> Pin<Box<dyn Future<Output = Result<bool, Refusal>> + Send + '_>>;

    // Whether every write waits for the user, as the assistant's do, where an MCP client asks before what can't be
    // undone alone.
    fn asks_every_write(&self) -> bool {
        false
    }

    // Whether the caller shows the user an action's toast, with its Undo, as the assistant's step does.
    fn offers_undo(&self) -> bool {
        false
    }
}

/// What a tool gives its caller.
pub(crate) enum Reply {
    Answer(Answer),
    /// A run that goes on in the queue, with the answer for a caller that can't follow it.
    Queued {
        batch: BatchId,
        label: String,
        answer: Answer,
    },
    /// A call that waits for the user's yes. It is checked, and nothing ran.
    Proposal(Proposal),
    /// An action's run, with the toast that offers its Undo, for a caller that [offers
    /// one](Approval::offers_undo).
    Ran {
        answer: Answer,
        toast: crate::schema::Notification,
        /// Which of the toast's actions undoes the run.
        undo: Option<crate::schema::ToolUndo>,
    },
}

impl From<Answer> for Reply {
    fn from(answer: Answer) -> Self {
        Self::Answer(answer)
    }
}

/// What the user is asked to approve, with the panel's own modal for it when the action has one.
pub(crate) struct Proposal {
    pub(crate) message: String,
    pub(crate) deep_link: Option<String>,
    /// What the call writes, which the assistant's card shows and its approval runs again.
    pub(crate) writes: Writes,
}

/// What a proposal writes, in the panel's words: the label of what it does, the records, and the fields
/// that a save changes, as the user may see them.
#[derive(Debug, Default)]
pub(crate) struct Writes {
    pub(crate) label: String,
    /// What it writes in one line: the label with the one record by its title, or with how many records.
    pub(crate) summary: String,
    /// The route keys of the records, which an approval runs on in place of a selection.
    pub(crate) keys: Vec<String>,
    /// Up to [`PROPOSED_RECORDS`] of them, by title, with the page that the user may open.
    pub(crate) records: Vec<ProposalRecord>,
    pub(crate) changes: Vec<ActivityChange>,
    pub(crate) is_destructive: bool,
    /// Whether what it writes can be put back, by its step's Undo or from the trash. None for a create and a save.
    pub(crate) is_undoable: Option<bool>,
    /// The record's version as the proposal found it, at which an approval writes it alone.
    pub(crate) version: Option<Value>,
    /// The values that an action runs with, under its modal's fields.
    pub(crate) input: Vec<ProposalInput>,
}

impl Writes {
    // A secret field shows the value that the call writes, which the model wrote, and keeps the one before hidden.
    pub(crate) fn revealing(mut self, values: &Map<String, Value>) -> Self {
        for change in self.changes.iter_mut().filter(|change| change.masked) {
            change.old = Value::Null;
            change.new = values.get(&change.field).cloned().unwrap_or(Value::Null);
        }
        self
    }

    // An approval runs on the records that the question names: those that the selection matched then, or those of the
    // keys that the action took then, and on a record at the version that the question found.
    pub(crate) fn freeze(&self, tool: Tool, arguments: &mut Map<String, Value>) {
        if tool == Tool::RunAction {
            freeze_targets(arguments, &self.keys);
        }
        if let Some(version) = &self.version {
            arguments.insert("version".to_owned(), version.clone());
        }
    }

    // What the form takes beside the record's fields, which its hooks act on and no change shows.
    pub(crate) fn with_extra_inputs(mut self, inputs: Vec<ProposalInput>) -> Self {
        self.input.extend(inputs);
        self
    }
}

// The records of a frozen run, which the question names. A bulk run stays one when a single record is left, which a record
// action of the same name would take instead, and a relationship's action takes its related records as keys alone.
pub(crate) fn freeze_targets(arguments: &mut Map<String, Value>, keys: &[String]) {
    // A null argument is one that the call leaves out.
    arguments.retain(|_, value| !value.is_null());
    if arguments.contains_key("relationship") {
        if arguments.contains_key("keys") {
            arguments.insert("keys".to_owned(), json!(keys));
        }
        return;
    }
    let selected = arguments.remove("selection").is_some();
    let sent = arguments.remove("keys").map(|sent| sent.as_array().map_or(0, Vec::len));
    match (selected, sent) {
        (true, _) | (false, Some(2..)) => {
            arguments.insert("selection".to_owned(), json!({ "keys": keys }));
        }
        (false, Some(_)) => {
            arguments.insert("keys".to_owned(), json!(keys));
        }
        (false, None) => {}
    }
}

/// The records that a proposal names.
pub(crate) const PROPOSED_RECORDS: usize = 10;

impl<U: PanelUser> Toolbox<'_, U> {
    pub(crate) async fn call(
        &self,
        tool: Tool,
        arguments: Map<String, Value>,
        approval: &dyn Approval,
    ) -> Result<Reply, Refusal> {
        let slug = arguments.get("resource").and_then(Value::as_str).map(str::to_owned);
        let reply = match (self.answer(tool, arguments, approval).await, &slug) {
            (Err(Refusal::Tool(error)), Some(slug)) => pinned(|| self.advised(tool, slug, error))
                .await
                .and_then(|error| Err(error.into())),
            (reply, _) => reply,
        };
        let (outcome, records) = match &reply {
            Ok(Reply::Answer(answer) | Reply::Queued { answer, .. } | Reply::Ran { answer, .. }) => {
                (AiToolOutcome::Answered, records_in(&answer.value))
            }
            Ok(Reply::Proposal(proposal)) => (AiToolOutcome::Proposed, proposal.writes.keys.len() as u64),
            Err(refusal) => (refusal.outcome(), 0),
        };
        pinned(|| self.tell(tool.name(), slug.as_deref(), outcome, records)).await;
        reply
    }

    /// Tells the application's listeners of a call, and never what it sent or read.
    pub(crate) async fn tell(&self, tool: &str, resource: Option<&str>, outcome: AiToolOutcome, records: u64) {
        let registered = |slug: &&str| self.panel.resources().any(|resource| resource.slug() == *slug);
        dispatch_security(AiToolCalled {
            panel: self.panel.path.to_string(),
            actor: serde_json::to_value(self.user.auth_id()).unwrap_or(Value::Null),
            origin: Origin::current(),
            tenant: Identified::current().map(|tenant| tenant.key),
            tool: tool.to_owned(),
            resource: resource.filter(registered).map(str::to_owned),
            records,
            outcome,
        })
        .await;
    }

    // `error` with what the model corrects the call by, from the tools that the caller is offered alone.
    async fn advised(&self, tool: Tool, slug: &str, error: ToolError) -> Result<ToolError, Refusal> {
        if !matches!(error.code, "not_found" | "invalid") {
            return Ok(error);
        }
        let offered = self.offered().await?;
        let takes = |tool: Tool| {
            offered
                .iter()
                .any(|(offered, slugs)| *offered == tool && slugs.contains(&slug))
        };
        if error.code == "not_found" && !takes(tool) {
            let open = offered
                .iter()
                .find(|(offered, slugs)| *offered == tool && !slugs.is_empty());
            return Ok(match open {
                Some((_, slugs)) => error.saying(&format!(" {} takes `{}`.", tool.name(), slugs.join("`, `"))),
                None => error,
            });
        }
        if error.code == "not_found" && error.message == NO_RECORD {
            let mut finds = Vec::new();
            if takes(Tool::SearchRecords) {
                finds.push("search-records finds a record by its words".to_owned());
            }
            if takes(Tool::ListRecords) {
                finds.push(format!("list-records lists those of `{slug}`"));
            }
            return Ok(if finds.is_empty() {
                error
            } else {
                error.saying(&format!(" {}.", finds.join(", and ")))
            });
        }
        let names_value = error
            .details
            .get("fields")
            .and_then(Value::as_object)
            .is_some_and(|fields| fields.keys().any(|name| !matches!(name.as_str(), "cursor" | "version")));
        Ok(if names_value && takes(Tool::DescribeResources) {
            error.saying(&format!(" describe-resources says what `{slug}` takes."))
        } else {
            error
        })
    }

    async fn answer(
        &self,
        tool: Tool,
        arguments: Map<String, Value>,
        approval: &dyn Approval,
    ) -> Result<Reply, Refusal> {
        // Each tool's future is on the heap, since an unoptimized build keeps room in this poll for every one, and an
        // assistant's run polls it deep in its own.
        Ok(match tool {
            Tool::DescribeResources => {
                let arguments = read(arguments)?;
                pinned(|| describe::call(self, arguments)).await?.into()
            }
            Tool::ListRecords => {
                let arguments = read(arguments)?;
                pinned(|| list::call(self, arguments)).await?.into()
            }
            Tool::GetRecord => {
                let arguments = read(arguments)?;
                pinned(|| get::call(self, arguments)).await?.into()
            }
            Tool::SearchRecords => {
                let arguments = read(arguments)?;
                pinned(|| search::call(self, arguments)).await?.into()
            }
            Tool::CreateRecord => {
                let arguments = read(arguments)?;
                pinned(|| create::call(self, arguments, approval)).await?
            }
            Tool::UpdateRecord => {
                let arguments = read(arguments)?;
                pinned(|| update::call(self, arguments, approval)).await?
            }
            Tool::DeleteRecord => {
                let arguments = read(arguments)?;
                pinned(|| delete::call(self, arguments, approval)).await?
            }
            Tool::RunAction => {
                let arguments = read(arguments)?;
                pinned(|| run_action::call(self, arguments, approval)).await?
            }
        })
    }

    /// The tools that the user reaches, each with the resources that it applies to.
    pub(crate) async fn definitions(&self) -> laravel::Result<Vec<Definition>> {
        let mut is_destructive = false;
        for resource in self.reachable() {
            let actions = run_action::reached(self, resource).await?;
            is_destructive |= actions.iter().any(|action| action.needs_confirmation());
            let relations = relationships::reached(self, resource).await?;
            is_destructive |= relations
                .iter()
                .any(|(_, actions)| actions.iter().any(|action| relationships::unlinks(action)));
        }
        let panel_actions = run_action::panel_actions(self).await?;
        is_destructive |= panel_actions.iter().any(|action| action.needs_confirmation());
        Ok(self
            .offered()
            .await?
            .into_iter()
            .filter(|(tool, slugs)| !slugs.is_empty() || (*tool == Tool::RunAction && !panel_actions.is_empty()))
            .map(|(tool, slugs)| tool.definition(&slugs, is_destructive))
            .collect())
    }

    // Each tool with the slugs of the resources that it applies to.
    async fn offered(&self) -> laravel::Result<Vec<(Tool, Vec<&str>)>> {
        let mut offered: Vec<(Tool, Vec<&str>)> = Tool::ALL.into_iter().map(|tool| (tool, Vec::new())).collect();
        for resource in self.reachable() {
            for (tool, slugs) in &mut offered {
                if self.applies(*tool, resource).await? {
                    slugs.push(resource.identity().slug());
                }
            }
        }
        Ok(offered)
    }

    async fn applies(&self, tool: Tool, resource: &dyn Resource<U>) -> laravel::Result<bool> {
        if tool == Tool::SearchRecords && resource.global_search().is_none() {
            return Ok(false);
        }
        Ok(match tool.operation() {
            Some(operation) => self.can(resource, operation).await?.is_allowed(),
            None => {
                !run_action::reached(self, resource).await?.is_empty()
                    || !relationships::reached(self, resource).await?.is_empty()
            }
        })
    }

    fn reachable(&self) -> impl Iterator<Item = &dyn Resource<U>> {
        self.registered().map(|resource| &**resource)
    }

    // Outside a tenant of a panel with tenants, a resource whose records belong to tenants is left out, since its
    // scope reaches none of them there.
    fn registered(&self) -> impl Iterator<Item = &Arc<dyn Resource<U>>> {
        let is_outside_tenants = self.panel.has_tenancy() && Identified::current().is_none();
        self.panel
            .resources
            .iter()
            .filter(move |resource| !(is_outside_tenants && belongs_to_tenants(&***resource)))
    }

    async fn can(&self, resource: &dyn Resource<U>, operation: Operation<'_>) -> laravel::Result<Decision> {
        let exposure = Interface::Ai.exposure(resource);
        can(self.panel, self.user, self.grant, resource, exposure, operation, None).await
    }

    fn reads(&self, resource: &dyn Resource<U>) -> bool {
        reads(self.grant, resource.identity().slug(), Interface::Ai.exposure(resource))
    }

    // What a question to the user names the records of `keys` by: their titles, or the keys where the client that gets
    // the question reads no record of `resource`.
    async fn named(&self, resource: &dyn Resource<U>, keys: &[String], limit: usize) -> Result<Vec<String>, Refusal> {
        if self.reads(resource) {
            return Ok(self.records(resource).titles(keys, limit).await?);
        }
        Ok(keys.iter().take(limit).cloned().collect())
    }

    // A nested resource without a parent is refused, never read as every parent's.
    async fn resource(
        &self,
        slug: &str,
        parent: Option<Key>,
        operation: Operation<'_>,
    ) -> Result<Arc<dyn Resource<U>>, Refusal> {
        let registered = self
            .registered()
            .find(|resource| resource.identity().slug() == slug)
            .ok_or_else(|| unknown_resource(slug))?;
        crate::resource::bind_registration(&**registered);
        if !Interface::Ai.exposure(&**registered).allows(&operation) {
            return Err(unknown_resource(slug));
        }
        let resource = match (self.panel.parent_of(&**registered), parent) {
            (None, None) => Arc::clone(registered),
            (None, Some(_)) => {
                return Err(ToolError::new(
                    "invalid",
                    format!("`{slug}` isn't nested under another resource's records: send no `parent`."),
                )
                .into());
            }
            (Some(owner), None) => {
                return Err(ToolError::new(
                    "invalid",
                    format!(
                        "`{slug}` holds the records of one `{}` record at a time: name its key in `parent`.",
                        owner.identity().slug()
                    ),
                )
                .into());
            }
            (Some(owner), Some(key)) => {
                let key = key.into_text();
                let record = owner
                    .authorization()
                    .owner(self.user, crate::ResourcePage::View(&key))
                    .await?;
                self.panel.nest(&**owner, &key, registered, record)?
            }
        };
        allowed(self.can(&*resource, operation).await?, slug)?;
        Ok(resource)
    }

    // The resource `slug`, of the records of the parent record `parent` for a nested one, past the gates that a tool's
    // `operation` on it passes.
    pub(crate) async fn reached(
        &self,
        slug: &str,
        parent: Option<String>,
        operation: Operation<'_>,
    ) -> Result<Arc<dyn Resource<U>>, Refusal> {
        self.resource(slug, parent.map(Key::Text), operation).await
    }

    pub(crate) fn records<'r>(&'r self, resource: &'r dyn Resource<U>) -> UserRecords<'r, U> {
        UserRecords::through(self.panel, self.user, resource, Interface::Ai)
    }

    /// The resources that the user reaches, by slug, with their plural label and what their `fn ai()`
    /// says of them.
    pub(crate) async fn index(&self) -> laravel::Result<Vec<(String, String, Option<String>)>> {
        let mut index = Vec::new();
        for resource in self.reachable() {
            if self.can(resource, Operation::Describe).await?.is_allowed() {
                let identity = resource.identity();
                let description = Interface::Ai.exposure(resource).description().map(str::to_owned);
                index.push((identity.slug().to_owned(), identity.plural_model_label(), description));
            }
        }
        Ok(index)
    }

    /// Checks values that the assistant suggests for `form`, the form that the user shared, as the form's
    /// own input: nothing is saved.
    /// The values of a form that the user shared that the model may read: those of the fields that the
    /// form's write takes from the user through AI, but secrets.
    pub(crate) async fn shared_form(&self, form: &crate::schema::SharedForm) -> Result<Value, Refusal> {
        let (key, resource) = self.form_resource(form).await?;
        let values = self
            .records(&*resource)
            .shared_values(key.as_deref(), form.values.clone())
            .await?;
        Ok(json!({ "values": values }))
    }

    pub(crate) async fn suggest(
        &self,
        form: &crate::schema::SharedForm,
        suggested: Vec<(String, Value)>,
    ) -> Result<crate::schema::EditSuggestions, Refusal> {
        let (key, resource) = self.form_resource(form).await?;
        Ok(self
            .records(&*resource)
            .check_suggestions(key.as_deref(), form.values.clone(), suggested)
            .await?)
    }

    // The key of a shared form's record, and its resource as the form's write reaches it.
    async fn form_resource(
        &self,
        form: &crate::schema::SharedForm,
    ) -> Result<(Option<String>, Arc<dyn Resource<U>>), Refusal> {
        let key = form.key.as_ref().map(key_text);
        let parent = form
            .parent
            .clone()
            .map(serde_json::from_value::<Key>)
            .transpose()
            .map_err(|_| ToolError::new("invalid", "The shared form's parent isn't a record key."))?;
        let operation = match key {
            Some(_) => Operation::Update,
            None => Operation::Create,
        };
        let resource = self.resource(&form.resource, parent, operation).await?;
        Ok((key, resource))
    }

    /// The title of the record `key` of the resource `slug`, with its page that the user may open.
    pub(crate) async fn record_named(&self, slug: &str, key: &str) -> laravel::Result<(String, Option<String>)> {
        let Some(resource) = self.reachable().find(|resource| resource.identity().slug() == slug) else {
            return Ok((key.to_owned(), None));
        };
        let title = self
            .records(resource)
            .titles(&[key.to_owned()], 1)
            .await?
            .pop()
            .unwrap_or_else(|| key.to_owned());
        let page = self.pages(resource, &[key.to_owned()]).await?.pop().flatten();
        Ok((title, page))
    }

    /// The label of the action `name` of the resource `slug`, as its list shows it.
    pub(crate) fn action_label(&self, slug: &str, name: &str) -> Option<String> {
        let resource = self.reachable().find(|resource| resource.identity().slug() == slug)?;
        let schema = resource.schema().declared();
        [
            &schema.table.record_actions,
            &schema.table.toolbar_actions,
            &schema.table.header_actions,
        ]
        .into_iter()
        .flatten()
        .flat_map(crate::schema::ActionItem::actions)
        .find(|action| action.name == name)
        .map(|action| match crate::action::builtin_label_key(name, &action.label) {
            Some(key) => self.panel.trans(key, &[]),
            None => action.label.clone(),
        })
    }

    /// The page of the record `key` of `resource`, where the user may open one.
    pub(crate) async fn page(&self, resource: &dyn Resource<U>, key: &str) -> laravel::Result<Option<String>> {
        Ok(self.pages(resource, &[key.to_owned()]).await?.pop().flatten())
    }

    pub(crate) fn shows_pages(&self) -> bool {
        links::shows_pages(self.panel)
    }

    /// The slugs of the resources whose records the caller lists or reads.
    pub(crate) async fn readable(&self) -> laravel::Result<Vec<&str>> {
        let mut slugs = Vec::new();
        for resource in self.reachable() {
            if self.can(resource, Operation::List).await?.is_allowed()
                || self.can(resource, Operation::Read).await?.is_allowed()
            {
                slugs.push(resource.identity().slug());
            }
        }
        Ok(slugs)
    }

    /// The form's fields that choose records which the caller doesn't read, or whose resource keeps something of them
    /// from it: a card would show the records' titles. A polymorphic choice is among them.
    pub(crate) async fn closed_choices(&self, resource: &dyn Resource<U>) -> laravel::Result<Vec<&'static str>> {
        let mut closed = Vec::new();
        for field in resource.schema().form_fields() {
            let is_open = match (field.morph(), field.relationship()) {
                (Some(_), _) => false,
                (None, None) => true,
                (None, Some(options)) => match options.model() {
                    Some(model) => self.names(model.into()).await?,
                    None => false,
                },
            };
            if !is_open {
                closed.push(field.name());
            }
        }
        Ok(closed)
    }

    async fn names(&self, model: TypeId) -> laravel::Result<bool> {
        let Some(related) = self.reachable().find(|resource| resource.identity().model() == model) else {
            return Ok(false);
        };
        let records = self.records(related);
        Ok(records.is_whole() && !records.is_represented() && self.can(related, Operation::Read).await?.is_allowed())
    }

    /// The page of each record of `resource` whose route key is in `keys`, where the user may open one.
    async fn pages(&self, resource: &dyn Resource<U>, keys: &[String]) -> laravel::Result<Vec<Option<String>>> {
        if keys.is_empty() || !links::shows_pages(self.panel) {
            return Ok(vec![None; keys.len()]);
        }
        resource.reads().page_links(self.user, keys).await
    }

    // What a write answers of the record that it saved.
    async fn saved(
        &self,
        resource: &dyn Resource<U>,
        slug: String,
        about: String,
        written: WrittenRecord,
    ) -> Result<Answer, Refusal> {
        let WrittenRecord { key, title } = written;
        let url = self.pages(resource, std::slice::from_ref(&key)).await?.pop().flatten();
        let version = self.records(resource).version(&key).await?;
        Ok(Answer {
            about,
            value: payload(Saved {
                resource: slug,
                title: title.filter(|_| self.reads(resource)),
                key,
                url,
                saved: true,
                version,
            }),
        })
    }

    // What a proposal over `keys` of `resource` writes, with the fields of a save as the user sees them.
    async fn writes(
        &self,
        resource: &dyn Resource<U>,
        label: String,
        keys: Vec<String>,
        changes: &[FieldChange],
    ) -> laravel::Result<Writes> {
        let named = &keys[..keys.len().min(PROPOSED_RECORDS)];
        let described = self.records(resource).described_titles(named).await?;
        let links = self.pages(resource, named).await?;
        let records = described
            .into_iter()
            .zip(links)
            .map(|(record, url)| ProposalRecord {
                title: record.title,
                url,
                description: record.description,
            })
            .collect::<Vec<_>>();
        let summary = self.summary(
            &label,
            keys.len(),
            &records,
            &resource.identity().plural_model_label(),
            "",
        );
        let changes = if changes.is_empty() {
            Vec::new()
        } else {
            Narrowing::of(self.panel, resource, self.user)
                .await?
                .named_changes(self.panel, self.user, changes)
                .await?
        };
        Ok(Writes {
            label,
            summary,
            keys,
            records,
            changes,
            is_destructive: false,
            is_undoable: None,
            version: None,
            input: Vec::new(),
        })
    }

    // One line of what a proposal writes. `place` says whose relation the records are linked to or unlinked from.
    fn summary(&self, label: &str, count: usize, records: &[ProposalRecord], plural: &str, place: &str) -> String {
        match (count, records.first()) {
            (1, Some(record)) => self.panel.trans(
                "assistant.proposal.summary.record",
                &[("action", &label), ("record", &format!("“{}”{place}", record.title))],
            ),
            (0 | 1, _) => label.to_owned(),
            (count, _) => crate::i18n::replace(
                &self.panel.trans_choice("assistant.proposal.summary.records", count),
                &[("action", &label), ("label", &format!("{plural}{place}"))],
            ),
        }
    }

    // Whether the user may take the records of `keys` out of the trash that a delete of `resource` puts them in.
    async fn restores(&self, resource: &dyn Resource<U>, keys: &[String]) -> laravel::Result<bool> {
        match resource.writes() {
            Some(writes) if writes.has_soft_deletes() => writes.may_restore(self.user, keys).await,
            _ => Ok(false),
        }
    }

    fn has_every_action(&self) -> bool {
        let every = ResourceScope::every(Scope::Actions);
        self.grant.scopes().any(|scope| *scope == every)
    }
}

// A key in JSON as its route key.
fn key_text(key: &Value) -> String {
    match key {
        Value::String(key) => key.clone(),
        key => key.to_string(),
    }
}

fn read<A: DeserializeOwned>(arguments: Map<String, Value>) -> Result<A, Refusal> {
    serde_json::from_value(Value::Object(arguments))
        .map_err(|error| ToolError::new("invalid", format!("failed to deserialize parameters: {error}")).into())
}

fn belongs_to_tenants<U>(resource: &dyn Resource<U>) -> bool {
    resource.tenancy().is_some_and(|tenancy| {
        matches!(
            tenancy.tenant_ownership(),
            TenantOwnership::Owned { .. } | TenantOwnership::Store
        )
    })
}

// A closed resource is "not found", as one that doesn't exist.
fn allowed(decision: Decision, slug: &str) -> Result<(), Refusal> {
    match decision {
        Decision::Allowed => Ok(()),
        Decision::Closed => Err(unknown_resource(slug)),
        Decision::InsufficientScope(scope) => Err(Refusal::StepUp(scope)),
        Decision::Unsubscribed(message) => Err(laravel::abort_with(402, message).into()),
        Decision::Denied(access) => Err(access.authorize().err().map_or_else(
            || Refusal::Internal(laravel::Error::msg("a denial allowed the call")),
            Refusal::from,
        )),
    }
}

#[derive(Serialize, JsonSchema)]
struct Saved {
    resource: String,
    key: String,
    title: Option<String>,
    url: Option<String>,
    saved: bool,
    version: Option<Value>,
}

#[derive(Serialize, JsonSchema)]
#[serde(untagged)]
#[schemars(extend("type" = "object"))]
enum Payload<T> {
    Success(T),
    Error(ToolError),
}

fn payload<T: Serialize>(value: T) -> Value {
    json!(Payload::Success(value))
}

/// What a tool did or read, as data.
#[derive(Debug)]
pub(crate) struct Answer {
    pub(crate) about: String,
    pub(crate) value: Value,
}

/// How many records an answer holds: those that it lists, or the one that it is of.
pub(crate) fn records_in(answer: &Value) -> u64 {
    if let Some(parts) = answer.get("parts").and_then(Value::as_array) {
        return parts.iter().map(records_in).sum();
    }
    ["records", "results", "outcomes"]
        .into_iter()
        .find_map(|list| match answer.get(list)? {
            Value::Array(records) => Some(records.len() as u64),
            // A queued run answers how many it goes over.
            count => count.as_u64(),
        })
        .unwrap_or_else(|| u64::from(answer.get("key").is_some() || answer.get("record").is_some()))
}

// What every record outside the user's reach answers.
const NO_RECORD: &str = "No such record, or none that you may read.";

/// Why a tool didn't run.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// What the model can correct, or tell the user.
    Tool(ToolError),
    /// The scope that the grant lacks.
    StepUp(ResourceScope),
    /// The application's own failure.
    Internal(laravel::Error),
}

impl Refusal {
    pub(crate) fn outcome(&self) -> AiToolOutcome {
        match self {
            Self::Tool(_) | Self::StepUp(_) => AiToolOutcome::Refused,
            Self::Internal(_) => AiToolOutcome::Failed,
        }
    }
}

impl From<laravel::Error> for Refusal {
    /// A failure of the panel's own paths as the tool error it answers: the field errors of invalid
    /// input, a `404` as "not found", a `402` as a tenant that hasn't subscribed, a `403` with the
    /// policy's message, a `406` as what only the panel's pages run, a `409` as a stale version or as
    /// a refusal with its reason, a `410` as an expired cursor, a `423` as the user's password that
    /// only the panel takes, and a `429` as the limit it ran into. Any other is the server's own
    /// failure.
    fn from(error: laravel::Error) -> Self {
        if let Some(invalid) = error.downcast_ref::<InvalidInput>() {
            return Self::Tool(ToolError::invalid(invalid));
        }
        let code = match error.status().as_u16() {
            402 => "subscription_required",
            404 => {
                return Self::Tool(ToolError::new("not_found", NO_RECORD));
            }
            403 => "forbidden",
            406 => "unsupported",
            409 if error.downcast_ref::<StaleRecord>().is_some() => "stale",
            409 => "refused",
            410 => "expired_cursor",
            423 => "password_confirmation_required",
            422 => "invalid",
            429 => "rate_limited",
            _ => return Self::Internal(error),
        };
        Self::Tool(ToolError::new(code, laravel::errors::public_message(&error)))
    }
}

impl From<ResourceError> for Refusal {
    fn from(error: ResourceError) -> Self {
        Self::from(laravel::Error::from(error))
    }
}

impl From<ToolError> for Refusal {
    fn from(error: ToolError) -> Self {
        Self::Tool(error)
    }
}

/// A tool execution error: its code, its message, and what else the model needs to correct itself.
#[derive(Debug, Serialize, JsonSchema)]
pub(crate) struct ToolError {
    #[serde(rename = "error")]
    pub(crate) code: &'static str,
    pub(crate) message: String,
    #[serde(flatten)]
    pub(crate) details: Map<String, Value>,
}

impl ToolError {
    pub(crate) fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            details: Map::new(),
        }
    }

    fn invalid(invalid: &InvalidInput) -> Self {
        let fields: Map<String, Value> = invalid
            .errors()
            .iter()
            .map(|(field, messages)| (field.clone(), json!(messages)))
            .collect();
        let names: Vec<&str> = invalid.errors().keys().map(String::as_str).collect();
        Self::new("invalid", format!("The input isn't valid: {}.", names.join(", ")))
            .with("fields", Value::Object(fields))
    }

    pub(crate) fn with(mut self, name: &str, value: Value) -> Self {
        self.details.insert(name.to_owned(), value);
        self
    }

    fn saying(mut self, more: &str) -> Self {
        self.message.push_str(more);
        self
    }

    pub(crate) fn into_value(self) -> Value {
        json!(Payload::<()>::Error(self))
    }
}

const MAX_TEXT_LENGTH: usize = 2_000;

fn truncated(value: Value) -> Value {
    match value {
        Value::String(text) => {
            let length = text.chars().count();
            if length <= MAX_TEXT_LENGTH {
                return Value::String(text);
            }
            let start: String = text.chars().take(MAX_TEXT_LENGTH).collect();
            json!({ "text": start, "truncated": true, "length": length })
        }
        Value::Array(items) => Value::Array(items.into_iter().map(truncated).collect()),
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .map(|(name, value)| (name, truncated(value)))
                .collect(),
        ),
        value => value,
    }
}

// One answer for a resource that doesn't exist and one closed to AI clients.
fn unknown_resource(slug: &str) -> Refusal {
    Refusal::Tool(ToolError::new(
        "not_found",
        format!("No resource `{slug}` is open to you: describe-resources lists those that are."),
    ))
}

/// A record's key as a client may send it, text or a number, as text.
#[derive(Debug, Clone, serde::Deserialize, JsonSchema)]
#[serde(untagged)]
enum Key {
    Text(String),
    Number(#[schemars(with = "i64")] serde_json::Number),
}

impl Key {
    fn into_text(self) -> String {
        match self {
            Self::Text(text) => text,
            Self::Number(number) => number.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_counts_its_records_by_what_it_lists() {
        for (answer, count) in [
            (json!({ "resource": "posts", "records": [{}, {}], "count": 40 }), 2),
            (json!({ "results": [{}, {}, {}] }), 3),
            (
                json!({ "resource": "posts", "outcomes": [{ "key": "1" }], "data": null }),
                1,
            ),
            (json!({ "resource": "posts", "queued": true, "records": 250 }), 250),
            (
                json!({ "resource": "posts", "key": "1", "field": "body", "value": [1, 2] }),
                1,
            ),
            (
                json!({ "parts": [{ "figures": [{}] }, { "records": [{}, {}] }, { "record": {} }] }),
                3,
            ),
            (json!({ "resources": [{}], "panelActions": [] }), 0),
        ] {
            assert_eq!(records_in(&answer), count, "{answer}");
        }
    }

    #[test]
    fn list_records_says_how_to_count_without_reading_every_record() {
        let list = Tool::ListRecords.definition(&[], false);
        assert!(
            list.description
                .contains("ask for one with `per_page` 1 and read `count`"),
            "{}",
            list.description
        );
    }

    #[test]
    fn each_tool_has_a_wire_name_that_mcp_allows() {
        for tool in Tool::ALL {
            let name = tool.name();
            assert!(
                (1..=128).contains(&name.len())
                    && name
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || b"_.-".contains(&byte)),
                "{name}"
            );
            assert_eq!(Tool::named(name), Some(tool));
        }
        assert_eq!(Tool::named("drop-database"), None);
    }

    #[test]
    fn each_tool_describes_its_arguments_and_results() {
        for tool in Tool::ALL {
            let listed = tool.definition(&["posts"], false);
            assert_eq!(listed.tool, tool);
            assert_eq!(listed.input["additionalProperties"], false);
            assert_eq!(listed.output["type"], "object");
            if tool == Tool::SearchRecords {
                assert_eq!(listed.input["properties"]["query"]["minLength"], 1);
            } else {
                assert_eq!(listed.input["properties"]["resource"]["enum"], json!(["posts"]));
                assert!(tool.declared().input["properties"]["resource"].get("enum").is_none());
            }
        }
        let list = Tool::ListRecords.declared();
        assert_eq!(list.input["properties"]["per_page"]["maximum"], 50);
        let update = Tool::UpdateRecord.declared();
        assert!(update.input["required"].as_array().unwrap().contains(&json!("version")));
    }

    #[test]
    fn a_run_is_destructive_when_an_action_that_it_reaches_is() {
        assert!(Tool::RunAction.definition(&["comments"], true).is_destructive);
        assert!(!Tool::RunAction.definition(&["posts"], false).is_destructive);
        assert!(!Tool::UpdateRecord.definition(&["posts"], true).is_destructive);
        assert!(Tool::DeleteRecord.definition(&["comments"], false).is_destructive);
    }

    #[test]
    fn a_long_text_is_cut_at_two_thousand_characters() {
        let long = "é".repeat(MAX_TEXT_LENGTH + 5);
        let cut = truncated(json!({ "body": long, "title": "Short", "stage": { "value": "draft", "label": "Draft" } }));
        assert_eq!(cut["title"], "Short");
        assert_eq!(cut["stage"]["label"], "Draft");
        assert_eq!(cut["body"]["truncated"], true);
        assert_eq!(cut["body"]["length"], MAX_TEXT_LENGTH + 5);
        assert_eq!(cut["body"]["text"].as_str().unwrap().chars().count(), MAX_TEXT_LENGTH);
    }

    #[laravel::test(app = in_production)]
    async fn a_failure_of_the_panel_s_paths_is_the_tool_error_it_answers(_app: laravel::Application) {
        let invalid: laravel::Error = InvalidInput::new().with("title", "The title is required.").into();
        let Refusal::Tool(error) = Refusal::from(invalid) else {
            panic!("invalid input is a tool error");
        };
        assert_eq!(error.code, "invalid");
        assert_eq!(error.details["fields"], json!({ "title": ["The title is required."] }));
        let Refusal::Tool(error) = Refusal::from(laravel::abort(404)) else {
            panic!("a 404 is a tool error");
        };
        assert_eq!(error.code, "not_found");
        let Refusal::Tool(error) = Refusal::from(laravel::abort(423)) else {
            panic!("a 423 is a tool error");
        };
        assert_eq!(error.code, "password_confirmation_required");
        assert!(matches!(Refusal::from(laravel::abort(500)), Refusal::Internal(_)));
    }

    fn in_production() -> laravel::Application {
        laravel::Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("APP_DEBUG", "false")
            .create()
    }

    #[laravel::test(app = in_production)]
    async fn a_tool_error_tells_what_the_errors_author_wrote_for_the_client(_app: laravel::Application) {
        for status in [403, 406, 409, 410, 422, 423, 429] {
            let error = laravel::abort_with(status, "Sold out").context("reserving stock for order 42");
            let Refusal::Tool(error) = Refusal::from(error) else {
                panic!("a {status} is a tool error");
            };
            assert_eq!(error.message, "Sold out", "a {status}");
        }
    }
}
