// A tool call of the assistant's run: the panel's tools through the toolbox, as the user, and the assistant's own. A
// write never runs on the model's word: the toolbox checks it and gives a proposal, which the run freezes and the user
// answers. What the model reads is the tool's JSON alone; what the user reads is a line in the panel's words.

use std::future::Future;
use std::pin::Pin;

use serde_json::{Map, Value, json};

use super::provider::{ToolCall, ToolDefinition, ToolResult};
use super::steps::Frozen;
use crate::ai::tools::{Answer, Approval, Proposal, Refusal, Reply, Tool, ToolError, Toolbox};
use crate::ai::{Grant, Scope};
use crate::events::{AuthorizationDenied, Origin, dispatch_security};
use crate::macro_support::pinned;
use crate::panel::AnyPanel;
use laravel::time::ToSpan;

use crate::PanelUser;
use crate::resource::TableQuery;
use crate::schema::{
    self, EditSuggestions, ProposalRecord, SharedContext, SharedContextLabel, SharedForm, ToolOutput, ToolSummary,
};
use crate::table::{level_param, sort_param};

/// The assistant's own tool that reads what the user's message shares.
pub(crate) const SHARED_CONTEXT: &str = "get-shared-context";
/// The assistant's own tool that suggests values for the form that the user's message shares.
pub(crate) const SUGGEST_EDITS: &str = "suggest-edits";
/// How long a proposal waits for the user.
pub(crate) const PROPOSAL_LIFETIME_MINUTES: i64 = 60;
/// The records that a shared selection of keys reads at most.
const SHARED_KEYS: usize = 20;
/// The characters of arguments that aren't an object that the model reads again.
const SENT_ARGUMENTS: usize = 1_000;

/// The tools of one user's run.
pub(crate) struct Calls<'a, U> {
    pub(crate) panel: &'a AnyPanel<U>,
    pub(crate) user: &'a U,
    pub(crate) grant: &'a Grant,
    pub(crate) actions: &'a [&'static str],
    pub(crate) shared: &'a [SharedContext],
    /// Where the conversation's calls answer, under which a screen's page and its parts' data do.
    pub(crate) calls_url: Option<String>,
}

/// What a call did.
pub(crate) enum Called {
    /// It ran: what the model reads, and what the user reads.
    Ran { result: ToolResult, output: ToolOutput },
    /// It failed or was refused, with the words that the user reads.
    Failed { result: ToolResult, error: String },
    /// It waits for the user.
    Proposed { frozen: Frozen, proposal: schema::Proposal },
}

/// The run's answer to the toolbox's question: whether the user approved the write. Every write of the
/// assistant asks.
pub(crate) struct Answered(pub(crate) bool);

impl Approval for Answered {
    fn is_given(&self) -> Pin<Box<dyn Future<Output = Result<bool, Refusal>> + Send + '_>> {
        let given = self.0;
        Box::pin(async move { Ok(given) })
    }

    fn asks_every_write(&self) -> bool {
        true
    }

    fn offers_undo(&self) -> bool {
        true
    }
}

impl<U: PanelUser> Calls<'_, U> {
    pub(crate) fn every_scope() -> Grant {
        Grant::new([Scope::Read, Scope::Write, Scope::Delete, Scope::Actions])
    }

    fn toolbox(&self) -> Toolbox<'_, U> {
        Toolbox {
            panel: self.panel,
            user: self.user,
            grant: self.grant,
            actions: self.actions,
        }
    }

    /// The tools that the user reaches, in a fixed order, so that a provider's prompt cache holds them.
    pub(crate) async fn definitions(&self) -> laravel::Result<Vec<ToolDefinition>> {
        let mut definitions: Vec<ToolDefinition> = self
            .toolbox()
            .definitions()
            .await?
            .into_iter()
            .map(|definition| ToolDefinition::Function {
                name: definition.tool.name().to_owned(),
                description: definition.description.to_owned(),
                parameters: Value::Object(definition.input),
            })
            .collect();
        let (name, description, parameters) = crate::screens::show::definition();
        definitions.push(ToolDefinition::Function {
            name: name.to_owned(),
            description: description.to_owned(),
            parameters,
        });
        if !self.shared.is_empty() {
            definitions.push(ToolDefinition::Function {
                name: SHARED_CONTEXT.to_owned(),
                description: "Reads what the user shared with their message, as they may see it: a record, a list as \
                              they filtered it, the records they selected, or the form they are editing with its \
                              unsaved values. Call it before you answer about what they shared."
                    .to_owned(),
                parameters: json!({ "type": "object", "properties": {}, "additionalProperties": false }),
            });
        }
        if self.form().is_some() {
            definitions.push(ToolDefinition::Function {
                name: SUGGEST_EDITS.to_owned(),
                description: "Suggests values for fields of the form that the user shared, which they accept into the \
                              form or dismiss: nothing is saved until they save the form. Name each field once, by \
                              its name, or an item's field by its path, such as `chapters.2.title`. Each value is \
                              checked as the form's input."
                    .to_owned(),
                parameters: json!({
                    "type": "object",
                    "properties": {
                        "suggestions": {
                            "type": "array",
                            "minItems": 1,
                            "items": {
                                "type": "object",
                                "properties": { "field": { "type": "string" }, "value": {} },
                                "required": ["field", "value"],
                                "additionalProperties": false,
                            },
                        },
                    },
                    "required": ["suggestions"],
                    "additionalProperties": false,
                }),
            });
        }
        Ok(definitions)
    }

    /// The resources that the user reaches, one line each, for the instructions.
    pub(crate) async fn index(&self) -> laravel::Result<String> {
        let index = self.toolbox().index().await?;
        Ok(index
            .into_iter()
            .map(|(slug, label, description)| match description {
                Some(description) => format!("- `{slug}`: {label}. {description}"),
                None => format!("- `{slug}`: {label}"),
            })
            .collect::<Vec<_>>()
            .join("\n"))
    }

    /// What a call does, in the user's words.
    pub(crate) fn title(&self, call: &ToolCall) -> Option<String> {
        let arguments = call.arguments.as_object()?;
        let resource = || {
            let slug = arguments.get("resource").and_then(Value::as_str)?;
            self.resource_label(slug)
        };
        let key = match call.name.as_str() {
            SHARED_CONTEXT => return Some(self.panel.trans("assistant.calls.get_shared_context", &[])),
            SUGGEST_EDITS => return Some(self.panel.trans("assistant.calls.suggest_edits", &[])),
            crate::screens::show::NAME => return Some(self.panel.trans("assistant.calls.show_screen", &[])),
            name => Tool::named(name)?,
        };
        Some(match key {
            Tool::DescribeResources => self.panel.trans("assistant.calls.describe_resources", &[]),
            Tool::SearchRecords => {
                let query = arguments.get("query").and_then(Value::as_str).unwrap_or_default();
                self.panel.trans("assistant.calls.search_records", &[("query", &query)])
            }
            Tool::RunAction => {
                let action = self.action_label(arguments);
                self.panel.trans("assistant.calls.run_action", &[("action", &action)])
            }
            tool => {
                let label = resource()?;
                let key = match tool {
                    Tool::ListRecords => "assistant.calls.list_records",
                    Tool::GetRecord => "assistant.calls.get_record",
                    Tool::CreateRecord => "assistant.calls.create_record",
                    Tool::UpdateRecord => "assistant.calls.update_record",
                    _ => "assistant.calls.delete_record",
                };
                self.panel.trans(key, &[("resource", &label)])
            }
        })
    }

    /// Makes `call`. A write runs only when `given`, as an approved proposal; otherwise it is checked and
    /// proposed.
    pub(crate) async fn call(&self, call: &ToolCall, given: bool) -> Called {
        let Some(arguments) = call.arguments.as_object().cloned() else {
            // What the model sent goes back to it alone, since the step keeps `{}` in the call's place.
            let sent = match &call.arguments {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            };
            let error = ToolError::new("invalid", "The arguments must be a JSON object.").with(
                "arguments",
                json!(sent.chars().take(SENT_ARGUMENTS).collect::<String>()),
            );
            return self.refused(call, error);
        };
        if call.name == SHARED_CONTEXT && !self.shared.is_empty() {
            let value = self.shared_context().await;
            return self.ran(
                call,
                value,
                self.panel.trans("assistant.did.shared", &[]),
                Vec::new(),
                None,
            );
        }
        if call.name == SUGGEST_EDITS
            && let Some(form) = self.form()
        {
            return match self.suggest(form, arguments).await {
                Ok(suggestions) => {
                    let value = serde_json::to_value(&suggestions).unwrap_or_default();
                    Called::Ran {
                        result: self.result(call, value.to_string(), false),
                        output: ToolOutput::Suggestions(suggestions),
                    }
                }
                Err(refusal) => self.refusal(call, refusal),
            };
        }
        if let (crate::screens::show::NAME, Some(calls)) = (call.name.as_str(), &self.calls_url) {
            let url = format!("{calls}/{}/screen", crate::resource::key_segment(&call.id));
            return match crate::screens::show::call(&self.toolbox(), arguments, &url).await {
                Ok((value, screen)) => Called::Ran {
                    result: ToolResult {
                        id: call.id.clone(),
                        name: call.name.clone(),
                        output: value.to_string(),
                        failed: false,
                        denied: false,
                    },
                    output: ToolOutput::Screen(screen),
                },
                Err(refusal) => self.refusal(call, refusal),
            };
        }
        let Some(tool) = Tool::named(&call.name) else {
            return self.refused(
                call,
                ToolError::new("not_found", format!("No tool `{}` is open to you.", call.name)),
            );
        };
        let answered = Answered(given);
        let toolbox = self.toolbox();
        match pinned(|| toolbox.call(tool, arguments.clone(), &answered)).await {
            Ok(Reply::Answer(answer) | Reply::Queued { answer, .. }) => {
                let records = self.records(&answer).await;
                let summary = self.summary(tool, &arguments, &answer, records.len());
                self.ran(call, answer.value, summary, records, None)
            }
            Ok(Reply::Ran { answer, toast }) => {
                let records = self.records(&answer).await;
                let summary = self.summary(tool, &arguments, &answer, records.len());
                self.ran(call, answer.value, summary, records, Some(toast))
            }
            Ok(Reply::Proposal(proposal)) => self.proposed(call, tool, arguments, proposal),
            Err(refusal) => self.refusal(call, refusal),
        }
    }

    // The form that the message shares, whose fields `suggest-edits` fills.
    fn form(&self) -> Option<&SharedForm> {
        self.shared.iter().find_map(|shared| match shared {
            SharedContext::Form(form) => Some(form),
            _ => None,
        })
    }

    async fn suggest(&self, form: &SharedForm, arguments: Map<String, Value>) -> Result<EditSuggestions, Refusal> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Suggested {
            suggestions: Vec<Suggestion>,
        }
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Suggestion {
            field: String,
            value: Value,
        }
        let Suggested { suggestions } = serde_json::from_value(Value::Object(arguments))
            .map_err(|error| ToolError::new("invalid", format!("failed to deserialize parameters: {error}")))?;
        let mut fields: Vec<&str> = suggestions.iter().map(|suggestion| suggestion.field.as_str()).collect();
        fields.sort_unstable();
        if fields.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(ToolError::new("invalid", "Suggest each field once.").into());
        }
        let suggested = suggestions
            .into_iter()
            .map(|suggestion| (suggestion.field, suggestion.value))
            .collect();
        self.toolbox().suggest(form, suggested).await
    }

    fn result(&self, call: &ToolCall, output: String, failed: bool) -> ToolResult {
        ToolResult {
            id: call.id.clone(),
            name: call.name.clone(),
            output,
            failed,
            denied: false,
        }
    }

    fn ran(
        &self,
        call: &ToolCall,
        value: Value,
        summary: String,
        records: Vec<ProposalRecord>,
        toast: Option<schema::Notification>,
    ) -> Called {
        Called::Ran {
            result: self.result(call, value.to_string(), false),
            output: ToolOutput::Summary(ToolSummary {
                summary,
                notification: toast.map(Box::new),
                records,
            }),
        }
    }

    fn refusal(&self, call: &ToolCall, refusal: Refusal) -> Called {
        let error = match refusal {
            Refusal::Tool(error) => error,
            Refusal::StepUp(scope) => {
                ToolError::new("forbidden", format!("The user may not do this: it takes `{scope}`."))
            }
            Refusal::Internal(error) => {
                laravel::report(error);
                ToolError::new(
                    "failed",
                    "The call failed on the server. Tell the user, and don't retry it.",
                )
            }
        };
        self.refused(call, error)
    }

    fn refused(&self, call: &ToolCall, error: ToolError) -> Called {
        let shown = error.message.clone();
        Called::Failed {
            result: ToolResult {
                id: call.id.clone(),
                name: call.name.clone(),
                output: error.into_value().to_string(),
                failed: true,
                denied: false,
            },
            error: shown,
        }
    }

    fn proposed(&self, call: &ToolCall, tool: Tool, mut arguments: Map<String, Value>, proposal: Proposal) -> Called {
        let writes = proposal.writes;
        // An approval runs on the records that the card names: those that the selection matched now, or those of the
        // keys that the action takes now, and on a record at the version that the card found.
        if tool == Tool::RunAction {
            freeze_targets(&mut arguments, &writes.keys);
        }
        if let Some(version) = &writes.version {
            arguments.insert("version".to_owned(), version.clone());
        }
        let now = laravel::now();
        let expires_at = now
            .checked_add(PROPOSAL_LIFETIME_MINUTES.minutes())
            .unwrap_or(now)
            .timestamp()
            .to_string();
        let count = (writes.keys.len() > writes.records.len()).then_some(writes.keys.len() as u64);
        Called::Proposed {
            frozen: Frozen {
                id: laravel::str::ulid().to_string(),
                tool_call_id: call.id.clone(),
                tool: call.name.clone(),
                arguments,
                expires_at: expires_at.clone(),
                approved: None,
            },
            proposal: schema::Proposal {
                label: writes.label,
                summary: writes.summary,
                records: writes.records,
                expires_at,
                changes: writes.changes,
                count,
                destructive: writes.is_destructive,
                input: writes.input,
                undoable: writes.is_undoable,
            },
        }
    }

    // The records that an answer names, up to ten, with the page of each that the user may open.
    async fn records(&self, answer: &Answer) -> Vec<ProposalRecord> {
        let value = &answer.value;
        let resource = value.get("resource").and_then(Value::as_str);
        let named: Vec<(Option<&str>, &Value)> = match (value.get("records"), value.get("results")) {
            (Some(Value::Array(records)), _) => records.iter().map(|record| (resource, record)).collect(),
            (_, Some(Value::Array(results))) => results
                .iter()
                .map(|hit| (hit.get("resource").and_then(Value::as_str), hit))
                .collect(),
            _ => match value.get("outcomes") {
                Some(Value::Array(outcomes)) => outcomes.iter().map(|outcome| (resource, outcome)).collect(),
                _ if value.get("key").is_some() => vec![(resource, value)],
                _ => Vec::new(),
            },
        };
        let mut records = Vec::new();
        for (resource, record) in named.into_iter().take(crate::ai::tools::PROPOSED_RECORDS) {
            let Some(key) = record.get("key").map(key_text) else {
                continue;
            };
            let title = record
                .get("title")
                .and_then(Value::as_str)
                .map_or_else(|| key.clone(), str::to_owned);
            let url = match resource {
                Some(slug) => self.toolbox().record_link(slug, &key).await.unwrap_or_else(|error| {
                    laravel::report(error);
                    None
                }),
                None => None,
            };
            records.push(ProposalRecord {
                title,
                url,
                ..ProposalRecord::default()
            });
        }
        records
    }

    // A line on what a call read or did.
    fn summary(&self, tool: Tool, arguments: &Map<String, Value>, answer: &Answer, records: usize) -> String {
        let value = &answer.value;
        let label = || {
            arguments
                .get("resource")
                .and_then(Value::as_str)
                .and_then(|slug| self.resource_label(slug))
                .unwrap_or_default()
        };
        let title = || {
            value
                .get("title")
                .and_then(Value::as_str)
                .map_or_else(|| value.get("key").map(key_text).unwrap_or_default(), str::to_owned)
        };
        let panel = self.panel;
        match tool {
            Tool::DescribeResources => panel.trans("assistant.did.described", &[]),
            Tool::ListRecords => {
                let count = value.get("records").and_then(Value::as_array).map_or(records, Vec::len);
                let label = match (count, arguments.get("resource").and_then(Value::as_str)) {
                    (1, Some(slug)) => self.model_label(slug),
                    _ => label(),
                };
                crate::i18n::replace(&panel.trans_choice("assistant.did.listed", count), &[("label", &label)])
            }
            Tool::SearchRecords => {
                let query = arguments.get("query").and_then(Value::as_str).unwrap_or_default();
                let count = value.get("results").and_then(Value::as_array).map_or(0, Vec::len);
                crate::i18n::replace(&panel.trans_choice("assistant.did.found", count), &[("query", &query)])
            }
            Tool::GetRecord => panel.trans("assistant.did.got", &[("title", &title())]),
            Tool::CreateRecord => panel.trans("assistant.did.created", &[("title", &title())]),
            Tool::UpdateRecord => panel.trans("assistant.did.updated", &[("title", &title())]),
            Tool::DeleteRecord => panel.trans("assistant.did.deleted", &[("title", &title())]),
            Tool::RunAction => {
                let action = self.action_label(arguments);
                if value.get("queued").is_some() {
                    panel.trans("assistant.did.queued", &[("action", &action)])
                } else {
                    panel.trans("assistant.did.ran", &[("action", &action)])
                }
            }
        }
    }

    /// How the conversation names what a message shares.
    pub(crate) async fn label(&self, shared: &SharedContext) -> laravel::Result<SharedContextLabel> {
        let plural = |slug: &str| self.resource_label(slug).unwrap_or_else(|| slug.to_owned());
        Ok(match shared {
            SharedContext::Record(record) => {
                let (label, url) = self
                    .toolbox()
                    .record_named(&record.resource, &key_text(&record.key))
                    .await?;
                SharedContextLabel { label, url }
            }
            SharedContext::List(list) => SharedContextLabel {
                label: plural(&list.resource),
                url: Some(
                    self.panel
                        .link(&format!("/{}?{}", list.resource, list.query.trim_start_matches('?'))),
                ),
            },
            SharedContext::Selection(selection) => {
                let label = match &selection.selection {
                    schema::props::BulkSelection::Keys { keys, .. } => {
                        format!("{} · {}", plural(&selection.resource), keys.len())
                    }
                    schema::props::BulkSelection::All { .. } => plural(&selection.resource),
                };
                SharedContextLabel { label, url: None }
            }
            SharedContext::Form(form) => match &form.key {
                Some(key) => {
                    let (label, url) = self.toolbox().record_named(&form.resource, &key_text(key)).await?;
                    SharedContextLabel { label, url }
                }
                None => SharedContextLabel {
                    label: self.panel.trans(
                        "assistant.shared.new",
                        &[("resource", &self.model_label(&form.resource))],
                    ),
                    url: None,
                },
            },
            SharedContext::Screen(screen) => SharedContextLabel {
                label: self.panel.trans("assistant.shared.screen", &[]),
                url: Some(self.panel.link(&format!("/screens/{}", screen.id))),
            },
        })
    }

    fn model_label(&self, slug: &str) -> String {
        self.panel
            .resources
            .iter()
            .find(|resource| resource.identity().slug() == slug)
            .map_or_else(|| slug.to_owned(), |resource| resource.identity().model_label())
    }

    fn action_label(&self, arguments: &Map<String, Value>) -> String {
        let action = arguments.get("action").and_then(Value::as_str).unwrap_or_default();
        arguments
            .get("resource")
            .and_then(Value::as_str)
            .and_then(|slug| self.toolbox().action_label(slug, action))
            .unwrap_or_else(|| action.to_owned())
    }

    fn resource_label(&self, slug: &str) -> Option<String> {
        self.panel
            .resources
            .iter()
            .find(|resource| resource.identity().slug() == slug)
            .map(|resource| resource.identity().plural_model_label())
    }

    // What the message shares, each read again as the user through the panel's tools.
    async fn shared_context(&self) -> Value {
        let mut read = Vec::new();
        for shared in self.shared {
            let answer = match shared {
                SharedContext::Record(record) => {
                    let mut arguments = Map::new();
                    arguments.insert("resource".to_owned(), json!(record.resource));
                    arguments.insert("key".to_owned(), record.key.clone());
                    if let Some(parent) = &record.parent {
                        arguments.insert("parent".to_owned(), parent.clone());
                    }
                    self.read(Tool::GetRecord, arguments).await
                }
                SharedContext::List(list) => {
                    let arguments = list_arguments(&list.resource, list.parent.as_ref(), &list.query);
                    self.read(Tool::ListRecords, arguments).await
                }
                SharedContext::Selection(selection) => match &selection.selection {
                    schema::props::BulkSelection::Keys { keys, .. } => {
                        let mut records = Vec::new();
                        for key in keys.iter().take(SHARED_KEYS) {
                            let mut arguments = Map::new();
                            arguments.insert("resource".to_owned(), json!(selection.resource));
                            arguments.insert("key".to_owned(), json!(key));
                            if let Some(parent) = &selection.parent {
                                arguments.insert("parent".to_owned(), parent.clone());
                            }
                            records.push(self.read(Tool::GetRecord, arguments).await);
                        }
                        json!({ "records": records, "count": keys.len() })
                    }
                    schema::props::BulkSelection::All { .. } => {
                        let query = selection.query.as_deref().unwrap_or_default();
                        let arguments = list_arguments(&selection.resource, selection.parent.as_ref(), query);
                        self.read(Tool::ListRecords, arguments).await
                    }
                },
                SharedContext::Form(form) => match self.toolbox().shared_form(form).await {
                    Ok(values) => values,
                    Err(Refusal::Tool(error)) => {
                        if error.code == "forbidden" {
                            denied(self.panel, self.user).await;
                        }
                        error.into_value()
                    }
                    Err(Refusal::StepUp(_)) => ToolError::new("forbidden", "The user may not read this.").into_value(),
                    Err(Refusal::Internal(error)) => {
                        laravel::report(error);
                        ToolError::new("failed", "The form couldn't be read.").into_value()
                    }
                },
                SharedContext::Screen(_) => {
                    ToolError::new("unsupported", "A shared screen can't be read in this conversation.").into_value()
                }
            };
            read.push(json!({ "shared": identity(shared), "read": answer }));
        }
        json!({ "shared": read })
    }

    // A read for the shared context: its answer, or its error, as the model reads either. A policy's refusal is logged as
    // a call's is, since the read succeeds whole.
    async fn read(&self, tool: Tool, arguments: Map<String, Value>) -> Value {
        let answered = Answered(false);
        let toolbox = self.toolbox();
        match pinned(|| toolbox.call(tool, arguments, &answered)).await {
            Ok(Reply::Answer(answer) | Reply::Queued { answer, .. } | Reply::Ran { answer, .. }) => answer.value,
            Ok(Reply::Proposal(_)) => ToolError::new("unsupported", "Nothing to read.").into_value(),
            Err(Refusal::Tool(error)) => {
                if error.code == "forbidden" {
                    denied(self.panel, self.user).await;
                }
                error.into_value()
            }
            Err(Refusal::StepUp(_)) => ToolError::new("forbidden", "The user may not read this.").into_value(),
            Err(Refusal::Internal(error)) => {
                laravel::report(error);
                ToolError::new("failed", "The record couldn't be read.").into_value()
            }
        }
    }
}

/// Logs a policy's refusal of a call of the run that goes on, as the panel's pages log one: `AuthorizationDenied`, with
/// the assistant's origin, which names its conversation.
pub(crate) async fn denied<U: PanelUser>(panel: &AnyPanel<U>, user: &U) {
    let origin = Origin::current();
    let Origin::Assistant { conversation } = &origin else {
        return;
    };
    let path = format!(
        "{}/assistant/conversations/{conversation}",
        panel.base_path().trim_end_matches('/')
    );
    dispatch_security(AuthorizationDenied {
        panel: panel.path.to_string(),
        actor: serde_json::to_value(user.auth_id()).unwrap_or_default(),
        origin,
        method: "POST".to_owned(),
        path,
    })
    .await;
}

// What names a shared reference, which the answer repeats beside what reading it gave: a list's table as its read took
// it, and no form's values, since only the read gives what the user may read of them.
fn identity(shared: &SharedContext) -> Value {
    let mut named = Map::new();
    let mut name = |key: &str, value: Option<Value>| {
        if let Some(value) = value.filter(|value| !value.is_null()) {
            named.insert(key.to_owned(), value);
        }
    };
    match shared {
        SharedContext::Record(record) => {
            name("type", Some(json!("record")));
            name("resource", Some(json!(record.resource)));
            name("key", Some(record.key.clone()));
            name("parent", record.parent.clone());
        }
        SharedContext::List(list) => {
            name("type", Some(json!("list")));
            name("resource", Some(json!(list.resource)));
            name("parent", list.parent.clone());
            for (key, value) in table_state(&list.query) {
                name(&key, Some(value));
            }
        }
        SharedContext::Selection(selection) => {
            name("type", Some(json!("selection")));
            name("resource", Some(json!(selection.resource)));
            name("parent", selection.parent.clone());
            match &selection.selection {
                schema::props::BulkSelection::Keys { keys, .. } => name("keys", Some(json!(keys))),
                schema::props::BulkSelection::All { except, .. } => {
                    name("all", Some(json!(true)));
                    name("except", except.as_ref().map(|except| json!(except)));
                    for (key, value) in table_state(selection.query.as_deref().unwrap_or_default()) {
                        name(&key, Some(value));
                    }
                }
            }
        }
        SharedContext::Form(form) => {
            name("type", Some(json!("form")));
            name("resource", Some(json!(form.resource)));
            name("key", form.key.clone());
            name("parent", form.parent.clone());
        }
        SharedContext::Screen(screen) => {
            name("type", Some(json!("screen")));
            name("id", Some(json!(screen.id)));
        }
    }
    Value::Object(named)
}

// What a list's address says of its table, as `list-records` takes it: never the whole address, which may carry what
// isn't the table's, such as a link's token.
fn table_state(query: &str) -> Map<String, Value> {
    let mut state = list_arguments("", None, query);
    state.remove("resource");
    state
}

// The arguments of `list-records` that read a list as its query string shows it.
fn list_arguments(resource: &str, parent: Option<&Value>, query: &str) -> Map<String, Value> {
    let query = TableQuery::parse(query.trim_start_matches('?'));
    let mut arguments = Map::new();
    arguments.insert("resource".to_owned(), json!(resource));
    if let Some(parent) = parent {
        arguments.insert("parent".to_owned(), parent.clone());
    }
    if let Some(tab) = query.tab {
        arguments.insert("read".to_owned(), json!(tab));
    }
    if let Some(search) = query.search {
        arguments.insert("search".to_owned(), json!(search));
    }
    if !query.filters.is_empty() {
        arguments.insert("filters".to_owned(), json!(query.filters));
    }
    if !query.sort.is_empty() {
        arguments.insert("sort".to_owned(), json!(sort_param(&query.sort)));
    }
    if let Some(group) = &query.group {
        arguments.insert("group".to_owned(), json!(level_param(group)));
    }
    arguments
}

fn key_text(key: &Value) -> String {
    match key {
        Value::String(key) => key.clone(),
        key => key.to_string(),
    }
}

// The records of a frozen run, which the card names. A bulk run stays one when a single record is left, which a record
// action of the same name would take instead, and a relationship's action takes its related records as keys alone.
fn freeze_targets(arguments: &mut Map<String, Value>, keys: &[String]) {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn frozen(sent: Value, keys: &[&str]) -> Value {
        let mut arguments = sent.as_object().cloned().unwrap_or_default();
        let keys: Vec<String> = keys.iter().map(|key| (*key).to_owned()).collect();
        freeze_targets(&mut arguments, &keys);
        Value::Object(arguments)
    }

    #[test]
    fn a_bulk_run_that_the_card_narrows_to_one_record_stays_a_bulk_run() {
        let sent = json!({ "resource": "comments", "action": "approve", "keys": [1, 2] });
        assert_eq!(
            frozen(sent, &["1"]),
            json!({ "resource": "comments", "action": "approve", "selection": { "keys": ["1"] } })
        );
        let sent = json!({ "resource": "comments", "action": "approve", "selection": { "all": true } });
        assert_eq!(
            frozen(sent, &["7"]),
            json!({ "resource": "comments", "action": "approve", "selection": { "keys": ["7"] } })
        );
    }

    #[test]
    fn a_run_on_one_key_and_a_relationship_s_keep_their_keys() {
        let sent = json!({ "resource": "posts", "action": "publish", "keys": [3] });
        assert_eq!(
            frozen(sent, &["3"]),
            json!({ "resource": "posts", "action": "publish", "keys": ["3"] })
        );
        let sent =
            json!({ "resource": "posts", "action": "attach", "relationship": "tags", "record": 3, "keys": [4, 5] });
        assert_eq!(
            frozen(sent, &["4"]),
            json!({ "resource": "posts", "action": "attach", "relationship": "tags", "record": 3, "keys": ["4"] })
        );
    }
}
