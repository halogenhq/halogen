use aide::openapi::{
    Components, Header, HeaderStyle, Info, MediaType, OpenApi, Operation, Parameter, ParameterData,
    ParameterSchemaOrContent, PathItem, Paths, QueryStyle, ReferenceOr, RequestBody, Response as Answer, Responses,
    SchemaObject, SecurityRequirement, SecurityScheme, Server, ServerVariable, StatusCode, Tag,
};
use laravel::http::header;
use laravel::prelude::*;
use schemars::Schema;
use schemars::transform::{RecursiveTransform, Transform};
use serde_json::{Value, json};

use super::problem::CONTENT_TYPE as PROBLEM;
use super::routes::FILES;
use crate::form::{FieldAccess, Operation as Write, fields_json_schema};
use crate::panel::AnyPanel;
use crate::records::{DescribedRecords, file_places};
use crate::resource::{Exposure, Resource};
use crate::{Panel, PanelId, PanelUser};

const CREATED: &str = "The record, created. A credential or a user who may not read it gets no body and no `ETag`.";

const BEARER: &str = "accessToken";

pub(crate) async fn show<U: PanelUser, I: PanelId>(panel: Inject<Panel<U, I>>) -> laravel::Result<Response> {
    let json = match panel.ai.openapi.get() {
        Some(json) => json.clone(),
        None => {
            let json = serde_json::to_string(&document(&panel)?)?;
            panel.ai.openapi.get_or_init(|| json).clone()
        }
    };
    Ok(([(header::CONTENT_TYPE, "application/json")], json).into_response())
}

/// The API's document, in English whatever the reader's locale, as it answers every client.
pub(crate) fn document<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<OpenApi> {
    crate::i18n::in_locale(crate::i18n::FALLBACK, || describe(panel))
}

fn describe<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<OpenApi> {
    let mut components = Components::default();
    components.security_schemes.insert(
        BEARER.to_owned(),
        ReferenceOr::Item(SecurityScheme::Http {
            scheme: "bearer".to_owned(),
            bearer_format: None,
            description: Some(
                "A personal access token of one of the panel's users, whose scopes narrow what the user may do."
                    .to_owned(),
            ),
            extensions: Default::default(),
        }),
    );
    for (name, schema) in contract_schemas() {
        components.schemas.insert(name, object(schema));
    }
    components.responses.insert(
        "Problem".to_owned(),
        ReferenceOr::Item(Answer {
            description: "The request failed, as RFC 9457's problem details say.".to_owned(),
            content: [(PROBLEM.to_owned(), media(reference("Problem")))]
                .into_iter()
                .collect(),
            ..Default::default()
        }),
    );
    let mut paths = Paths::default();
    let mut tags = Vec::new();
    let mut has_actions = false;
    for resource in panel.resources.iter().filter(|resource| is_first(panel, &***resource)) {
        let access = resource.schema().api_access();
        if !access.is_open() {
            continue;
        }
        has_actions |= access.has_actions();
        let slug = resource.identity().slug();
        let base = match resource.identity().parent_model() {
            Some(_) => match panel.parent_of(&**resource) {
                Some(parent) => format!("/{}/{{parent_key}}/{slug}", parent.identity().slug()),
                None => continue,
            },
            None => format!("/{slug}"),
        };
        tags.push(Tag {
            name: slug.to_owned(),
            description: access.description().map(str::to_owned),
            ..Default::default()
        });
        let (row, record) = record_schemas(&**resource, access, &mut components)?;
        let input = access
            .input_schema()
            .map(|schema| hoisted(slug, schema, &mut components))
            .transpose()?;
        let described = Described {
            slug,
            base: &base,
            row: &row,
            record: &record,
            input: input.as_ref(),
            is_nested: resource.identity().parent_model().is_some(),
            is_versioned: resource.schema().has_version_check(),
        };
        described.add(panel, &**resource, access, &mut paths);
    }
    if let Some(api) = &panel.ai.api {
        if api.has_search {
            insert(&mut paths, "/search".to_owned(), |item| item.get = Some(search()));
        }
        for &name in &api.actions {
            let is_gated = panel.open_action(name).is_some_and(|action| panel.gates(&action));
            insert(&mut paths, format!("/actions/{name}"), |item| {
                item.post = Some(gated(panel_action(name), is_gated));
            });
        }
    }
    if has_actions {
        insert(&mut paths, "/runs/{id}".to_owned(), |item| item.get = Some(run()));
    }
    Ok(OpenApi {
        info: Info {
            title: format!("{} API", panel.brand()),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            ..Default::default()
        },
        servers: vec![server(panel)],
        paths: Some(paths),
        components: Some(components),
        security: vec![
            [(BEARER.to_owned(), Vec::new())]
                .into_iter()
                .collect::<SecurityRequirement>(),
        ],
        tags,
        ..Default::default()
    })
}

// The API serves a type's first registration alone, as the global search does.
pub(crate) fn is_first<U>(panel: &AnyPanel<U>, resource: &dyn Resource<U>) -> bool {
    panel
        .resource_slugs
        .values()
        .any(|slug| slug == resource.identity().slug())
}

fn server<U: PanelUser>(panel: &AnyPanel<U>) -> Server {
    // One document answers every host, so its URLs are the application's own and not the request's.
    let app = laravel::config().app.url.trim_end_matches('/').to_owned();
    let scheme = app.split_once("://").map_or("https", |(scheme, _)| scheme);
    let path = panel.path.trim_end_matches('/');
    let root = match panel.domain.as_deref() {
        Some(domain) => format!("{scheme}://{domain}{path}"),
        None => format!("{app}{path}"),
    };
    let tenancy = &panel.tenancy;
    if !tenancy.is_enabled() {
        return Server {
            url: format!("{root}/api"),
            ..Default::default()
        };
    }
    let url = match tenancy.domain.as_deref() {
        Some(domain) => format!("{scheme}://{domain}{path}/api"),
        None => {
            let prefix = tenancy
                .route_prefix
                .as_deref()
                .map(|prefix| format!("/{prefix}"))
                .unwrap_or_default();
            format!("{root}{prefix}/{{tenant}}/api")
        }
    };
    Server {
        url,
        variables: [(
            "tenant".to_owned(),
            ServerVariable {
                default: String::new(),
                description: Some("The tenant's segment, as its URLs in the panel have it.".to_owned()),
                ..Default::default()
            },
        )]
        .into_iter()
        .collect(),
        ..Default::default()
    }
}

const IF_MATCH_WRITE: &str = "The `ETag` of the version that the client read: without it the write is a `428`, and with \
                              an older one a `412` that carries the record as it is now.";
const IF_MATCH_RUN: &str = "For an action that requires the records' versions, the `ETag` of each selected record: \
                            without it the run is a `428`, and an action of one record with an older one a `412` that \
                            carries the record as it is now.";

struct Described<'a> {
    slug: &'a str,
    base: &'a str,
    row: &'a Schema,
    record: &'a Schema,
    input: Option<&'a Schema>,
    is_nested: bool,
    // Whether an answer carries the record's `ETag`, which a write sends back.
    is_versioned: bool,
}

impl Described<'_> {
    fn add<U: PanelUser>(&self, panel: &AnyPanel<U>, resource: &dyn Resource<U>, access: &Exposure, paths: &mut Paths) {
        let base = self.base;
        let record = format!("{base}/{{key}}");
        let mut reached = vec![resource];
        reached.extend(panel.parent_of(resource).map(|parent| &**parent));
        let is_gated = panel.needs_subscription(&reached);
        if access.reads {
            insert(paths, base.to_owned(), |item| {
                item.get = Some(gated(self.list(), is_gated))
            });
            insert(paths, record.clone(), |item| {
                item.get = Some(gated(self.read(), is_gated))
            });
        }
        // A field that the API keeps out is no input of its writes either.
        let fields = || {
            resource
                .schema()
                .form_fields()
                .into_iter()
                .filter(|field| !access.excluded_fields().contains(&field.name()))
        };
        let every = FieldAccess::default();
        let input = |operation| match self.input {
            Some(schema) => schema.clone(),
            None => fields_json_schema(fields(), operation, &every, true),
        };
        if access.creates {
            let body = input(Write::Create);
            insert(paths, base.to_owned(), |item| {
                item.post = Some(gated(self.create(body), is_gated))
            });
        }
        if access.updates {
            // An update saves the form's fields that it sends alone, so none is required. An input of its own is
            // decoded whole.
            let mut body = input(Write::Edit);
            if self.input.is_none() {
                body.remove("required");
            }
            insert(paths, record.clone(), |item| {
                item.patch = Some(gated(self.update(body), is_gated))
            });
        }
        if access.deletes {
            insert(paths, record.clone(), |item| {
                item.delete = Some(gated(self.delete(), is_gated))
            });
        }
        for &name in access.actions().iter().chain(access.bulk_actions()) {
            let is_bulk = access.bulk_actions().contains(&name);
            insert(paths, format!("{base}/actions/{name}"), |item| {
                item.post = Some(gated(self.action(name, is_bulk), is_gated));
            });
        }
        let files = file_places(resource, access);
        if !files.is_empty() {
            insert(paths, format!("{record}/{FILES}/{{file}}"), |item| {
                item.get = Some(gated(self.file(&files), is_gated));
            });
        }
        for &relation in access.relation_managers() {
            let related = panel.related_by(resource, relation);
            let is_gated = is_gated || related.is_some_and(|related| panel.needs_subscription(&[&**related]));
            insert(paths, format!("{record}/relationships/{relation}"), |item| {
                item.post = Some(gated(self.relationship(relation, "attach"), is_gated));
                item.delete = Some(gated(self.relationship(relation, "detach"), is_gated));
            });
        }
    }

    fn operation(&self, id: &str, summary: String) -> Operation {
        let mut parameters = Vec::new();
        if self.is_nested {
            parameters.push(path_parameter("parent_key", "The key of the parent record."));
        }
        Operation {
            tags: vec![self.slug.to_owned()],
            summary: Some(summary),
            operation_id: Some(format!("{}.{id}", self.slug.replace('/', "."))),
            parameters,
            ..Default::default()
        }
    }

    // Gives `operation` the `If-Match` that `description` describes, and answers the statuses that refuse it, with those
    // of a version that is missing or old. A resource without its version check asks for neither.
    fn over_version(&self, operation: &mut Operation, description: &str, statuses: &[u16]) -> Vec<u16> {
        let mut statuses = statuses.to_vec();
        if self.is_versioned {
            operation.parameters.push(header_parameter("If-Match", description));
            statuses.extend([412, 428]);
            statuses.sort_unstable();
        }
        statuses
    }

    fn list(&self) -> Operation {
        let mut operation = self.operation("list", format!("List the {}", self.slug));
        for (name, description, schema) in [
            (
                "search",
                "The search across the table's searchable columns.",
                json!({ "type": "string" }),
            ),
            (
                "sort",
                "Comma-separated columns, at most five, each prefixed with `-` when descending.",
                json!({ "type": "string" }),
            ),
            ("page", "The page.", json!({ "type": "integer", "minimum": 1 })),
            (
                "cursor",
                "The cursor of a cursor paginator's page.",
                json!({ "type": "string" }),
            ),
            (
                "per_page",
                "The page's size.",
                json!({ "type": "integer", "minimum": 1 }),
            ),
            (
                "group",
                "One of the list's groups, prefixed with `-` for the groups from the highest value down.",
                json!({ "type": "string" }),
            ),
            (
                "summaries",
                "`true` for the summaries of the columns that the list sums up.",
                json!({ "type": "boolean" }),
            ),
            ("tab", "One of the list's tabs, by name.", json!({ "type": "string" })),
            (
                "lens",
                "One of the resource's lenses, by name, in place of a tab.",
                json!({ "type": "string" }),
            ),
            (
                "locale",
                "The content locale that translatable columns show, as in `vi`.",
                json!({ "type": "string" }),
            ),
        ] {
            operation
                .parameters
                .push(query_parameter(name, description, schema, QueryStyle::Form));
        }
        operation.parameters.push(query_parameter(
            "filter",
            "Each filter's value by its name, as `filter[status]=published`.",
            json!({ "type": "object" }),
            QueryStyle::DeepObject,
        ));
        let page = json!({
            "allOf": [
                reference("RecordPage").to_value(),
                { "properties": { "data": { "items": self.row.as_value() } } },
            ],
        });
        operation.responses = Some(responses(
            [(200, json_response("The page of records.", page, false))],
            &[401, 403, 404, 422, 429],
        ));
        operation
    }

    fn read(&self) -> Operation {
        let mut operation = self.operation("read", format!("Read one of the {}", self.slug));
        operation.parameters.push(path_parameter("key", "The record's key."));
        let mut answers = vec![(
            200,
            json_response("The record.", self.record.clone().to_value(), self.is_versioned),
        )];
        if self.is_versioned {
            operation.parameters.push(header_parameter(
                "If-None-Match",
                "The `ETag` of the version that the client holds, which answers `304` when it is still the record's.",
            ));
            answers.push((
                304,
                plain_response("The record hasn't changed since the version that `If-None-Match` names."),
            ));
        }
        operation.responses = Some(responses(answers, &[401, 403, 404, 429]));
        operation
    }

    fn file(&self, places: &[String]) -> Operation {
        let mut operation = self.operation(
            &format!("{FILES}.read"),
            format!("Download a file of one of the {}", self.slug),
        );
        let places: Vec<String> = places.iter().map(|place| format!("`{place}`")).collect();
        let description = format!(
            "The field that holds the file: {}. A position from 0 follows a field that lists its files, as in \
             `{{field}}.0`, and stands in place of `*`.",
            places.join(", ")
        );
        operation.parameters.push(path_parameter("key", "The record's key."));
        operation.parameters.push(path_parameter("file", &description));
        let mut answer = plain_response("The file's bytes, in the type that its disk gives it.");
        answer.content.insert("*/*".to_owned(), MediaType::default());
        operation.responses = Some(responses([(200, answer)], &[401, 403, 404, 429]));
        operation
    }

    fn create(&self, body: Schema) -> Operation {
        let mut operation = self.operation("create", format!("Create one of the {}", self.slug));
        operation.request_body = Some(request_body(body.to_value()));
        operation.responses = Some(responses(
            [(
                201,
                json_response(CREATED, self.record.clone().to_value(), self.is_versioned),
            )],
            &[401, 403, 404, 409, 422, 429],
        ));
        operation
    }

    fn update(&self, body: Schema) -> Operation {
        let mut operation = self.operation("update", format!("Update one of the {}", self.slug));
        operation.parameters.push(path_parameter("key", "The record's key."));
        let refusals = self.over_version(&mut operation, IF_MATCH_WRITE, &[401, 403, 404, 409, 422, 429]);
        operation.request_body = Some(request_body(body.to_value()));
        operation.responses = Some(responses(
            [
                (
                    200,
                    json_response(
                        "The record, updated.",
                        self.record.clone().to_value(),
                        self.is_versioned,
                    ),
                ),
                (
                    204,
                    plain_response("The record is updated, and out of what the user or the credential may read."),
                ),
            ],
            &refusals,
        ));
        operation
    }

    fn delete(&self) -> Operation {
        let mut operation = self.operation("delete", format!("Delete one of the {}", self.slug));
        operation.parameters.push(path_parameter("key", "The record's key."));
        let refusals = self.over_version(&mut operation, IF_MATCH_WRITE, &[401, 403, 404, 409, 429]);
        operation.responses = Some(responses([(204, plain_response("The record is deleted."))], &refusals));
        operation
    }

    fn action(&self, name: &str, is_bulk: bool) -> Operation {
        let mut operation = self.operation(&format!("actions.{name}"), format!("Run `{name}`"));
        let selection = if is_bulk {
            json!({
                "description": "The records to run on: their keys, or all those that the filters and the search \
                                find but the excepted keys.",
                "oneOf": [
                    {
                        "type": "object",
                        "properties": { "keys": { "type": "array", "items": { "type": "string" } } },
                        "required": ["keys"],
                        "additionalProperties": false,
                    },
                    {
                        "type": "object",
                        "properties": {
                            "all": { "const": true },
                            "filters": { "type": "object" },
                            "search": { "type": "string" },
                            "tab": { "type": "string", "description": "One of the list's tabs, by name." },
                            "lens": {
                                "type": "string",
                                "description": "One of the resource's lenses, by name, in place of a tab.",
                            },
                            "except": { "type": "array", "items": { "type": "string" } },
                        },
                        "required": ["all"],
                        "additionalProperties": false,
                    },
                ],
            })
        } else {
            json!({
                "description": "The record to run on, or none for an action of the resource as a whole.",
                "type": "object",
                "properties": { "keys": { "type": "array", "items": { "type": "string" }, "maxItems": 1 } },
                "additionalProperties": false,
            })
        };
        let mut body = json!({
            "type": "object",
            "properties": {
                "selection": selection,
                "input": { "type": "object", "description": "The action's input, as its modal takes it." },
            },
            "additionalProperties": false,
        });
        if is_bulk {
            body["required"] = json!(["selection"]);
        }
        operation.request_body = Some(request_body(body));
        let refusals = self.over_version(&mut operation, IF_MATCH_RUN, &[401, 403, 404, 406, 409, 422, 423, 429]);
        operation.responses = Some(responses(
            [
                (
                    200,
                    json_response(
                        "The outcome of each record, and the action's data.",
                        reference("ActionRunResult").to_value(),
                        false,
                    ),
                ),
                (202, accepted()),
            ],
            &refusals,
        ));
        operation
    }

    fn relationship(&self, relation: &str, verb: &str) -> Operation {
        let mut operation = self.operation(
            &format!("relationships.{relation}.{verb}"),
            format!("{} records of `{relation}`", verb.upper_first()),
        );
        operation.parameters.push(path_parameter("key", "The record's key."));
        operation.request_body = Some(request_body(match verb {
            "attach" => json!({
                "type": "object",
                "properties": {
                    "keys": { "type": "array", "items": { "type": "string" }, "minItems": 1 },
                    "input": { "type": "object", "description": "The join row's input, as the attach form takes it." },
                },
                "required": ["keys"],
                "additionalProperties": false,
            }),
            _ => json!({
                "type": "object",
                "properties": { "keys": { "type": "array", "items": { "type": "string" }, "minItems": 1 } },
                "required": ["keys"],
                "additionalProperties": false,
            }),
        }));
        operation.responses = Some(match verb {
            "attach" => responses(
                [(204, plain_response("The records are linked as asked."))],
                &[401, 403, 404, 422, 429],
            ),
            _ => responses(
                [(
                    200,
                    json_response(
                        "The outcome of each record.",
                        reference("ActionRunResult").to_value(),
                        false,
                    ),
                )],
                &[401, 403, 404, 422, 429],
            ),
        });
        operation
    }
}

// The schemas of a list's row and of a record that a read or a write answers: the representation's, or else the
// attributes that the list and the View page show, as the components `posts.row` and `posts.record`.
fn record_schemas<U>(
    resource: &dyn Resource<U>,
    access: &Exposure,
    components: &mut Components,
) -> laravel::Result<(Schema, Schema)> {
    let slug = resource.identity().slug();
    if let Some(schema) = access.representation_schema() {
        let record = hoisted(slug, schema, components)?;
        return Ok((record.clone(), record));
    }
    let described = DescribedRecords::of(resource, access);
    let mut component = |kind: &str, schema: Schema| {
        let name = format!("{}.{kind}", slug.replace('/', "."));
        components.schemas.insert(name.clone(), object(schema));
        reference(&name)
    };
    Ok((component("row", described.row), component("record", described.record)))
}

fn hoisted(slug: &str, mut schema: Schema, components: &mut Components) -> laravel::Result<Schema> {
    if let Some(root) = schema.as_object_mut() {
        root.remove("$schema");
        if let Some(Value::Object(definitions)) = root.remove("$defs") {
            for (name, definition) in definitions {
                let mut definition = Schema::try_from(definition)?;
                to_components(&mut definition);
                let definition = object(definition);
                match components.schemas.get(&name) {
                    Some(other) if *other != definition => {
                        return Err(laravel::Error::msg(format!(
                            "the API's types of `{slug}` define the schema `{name}` otherwise than another type \
                             does: give the types distinct names"
                        )));
                    }
                    _ => {
                        components.schemas.insert(name, definition);
                    }
                }
            }
        }
    }
    to_components(&mut schema);
    Ok(schema)
}

fn to_components(schema: &mut Schema) {
    RecursiveTransform(|schema: &mut Schema| {
        if let Some(Value::String(reference)) = schema.get_mut("$ref")
            && let Some(name) = reference.strip_prefix("#/$defs/")
        {
            *reference = format!("#/components/schemas/{name}");
        }
    })
    .transform(schema);
}

// The contract's definitions that the document refers to, with those that they name.
const CONTRACT: [(&str, &[&str]); 6] = [
    (
        "api.schema.json",
        &[
            "AcceptedRun",
            "ActionRunResult",
            "PanelActionResult",
            "RecordPage",
            "RunState",
            "RunStatus",
        ],
    ),
    ("errors.schema.json", &["Problem", "ProblemError"]),
    (
        "pages.schema.json",
        &[
            "GlobalSearchResult",
            "GlobalSearchResultAction",
            "GlobalSearchResultDetail",
            "GlobalSearchResultGroup",
        ],
    ),
    ("paginator.schema.json", &["PaginatorLink"]),
    (
        "records.schema.json",
        &[
            "ColumnSummaries",
            "Outcome",
            "RecordGroup",
            "RecordOutcome",
            "TableSummaries",
        ],
    ),
    ("schema.schema.json", &["Color"]),
];

fn contract_schemas() -> Vec<(String, Schema)> {
    let definitions = CONTRACT.iter().flat_map(|(file, names)| {
        let contract: Value = serde_json::from_str(halogen_schema::contract::file(file)).unwrap_or_default();
        names.iter().map(move |&name| (name, contract["$defs"][name].clone()))
    });
    let own = [
        // The API takes out what a page's record carries under keys that start with `$`.
        (
            "Record",
            json!({ "description": "A record's attributes, by name.", "type": "object" }),
        ),
        // The contract lists every icon, which a client that draws none has no use for.
        ("Icon", json!({ "description": "An icon's name.", "type": "string" })),
    ];
    definitions
        .chain(own)
        .filter_map(|(name, definition)| {
            let mut schema = Schema::try_from(definition).ok()?;
            RecursiveTransform(|schema: &mut Schema| {
                if let Some(Value::String(reference)) = schema.get_mut("$ref") {
                    let name = match reference.rsplit_once("/$defs/") {
                        Some((_, "ResourceRecord")) => "Record",
                        Some((_, name)) => name,
                        None => return,
                    };
                    *reference = format!("#/components/schemas/{name}");
                }
            })
            .transform(&mut schema);
            Some((name.to_owned(), schema))
        })
        .collect()
}

fn search() -> Operation {
    Operation {
        tags: vec!["search".to_owned()],
        summary: Some("Search the records".to_owned()),
        operation_id: Some("search".to_owned()),
        parameters: vec![query_parameter(
            "search",
            "What to search for, cut to 1,000 characters.",
            json!({ "type": "string" }),
            QueryStyle::Form,
        )],
        responses: Some(responses(
            [(
                200,
                json_response(
                    "The results by resource, as the panel's global search groups them.",
                    json!({ "type": "array", "items": reference("GlobalSearchResultGroup").to_value() }),
                    false,
                ),
            )],
            &[401, 429],
        )),
        ..Default::default()
    }
}

fn panel_action(name: &str) -> Operation {
    Operation {
        tags: vec!["actions".to_owned()],
        summary: Some(format!("Run `{name}`")),
        operation_id: Some(format!("actions.{name}")),
        request_body: Some(request_body(json!({
            "type": "object",
            "properties": { "input": { "type": "object", "description": "The action's input, as its modal takes it." } },
            "additionalProperties": false,
        }))),
        responses: Some(responses(
            [(
                200,
                json_response("The action's data.", reference("PanelActionResult").to_value(), false),
            )],
            &[401, 403, 404, 406, 422, 429],
        )),
        ..Default::default()
    }
}

fn run() -> Operation {
    Operation {
        tags: vec!["runs".to_owned()],
        summary: Some("Read a queued run".to_owned()),
        operation_id: Some("runs.read".to_owned()),
        parameters: vec![path_parameter("id", "The run's ID, from the `Location` of its `202`.")],
        responses: Some(responses(
            [(
                200,
                json_response(
                    "The run's status and, once it ended, its outcome on each record.",
                    reference("RunStatus").to_value(),
                    false,
                ),
            )],
            &[401, 404, 405, 429],
        )),
        ..Default::default()
    }
}

fn insert(paths: &mut Paths, path: String, add: impl FnOnce(&mut PathItem)) {
    let item = paths
        .paths
        .entry(path)
        .or_insert_with(|| ReferenceOr::Item(PathItem::default()));
    if let ReferenceOr::Item(item) = item {
        add(item);
    }
}

fn object(schema: Schema) -> SchemaObject {
    SchemaObject {
        json_schema: schema,
        external_docs: None,
        example: None,
    }
}

fn reference(name: &str) -> Schema {
    Schema::new_ref(format!("#/components/schemas/{name}"))
}

fn media(schema: Schema) -> MediaType {
    MediaType {
        schema: Some(object(schema)),
        ..Default::default()
    }
}

fn parameter(name: &str, description: &str, schema: Value, required: bool) -> ParameterData {
    ParameterData {
        name: name.to_owned(),
        description: Some(description.to_owned()),
        required,
        deprecated: None,
        format: ParameterSchemaOrContent::Schema(object(Schema::try_from(schema).unwrap_or_default())),
        example: None,
        examples: Default::default(),
        explode: None,
        extensions: Default::default(),
    }
}

fn path_parameter(name: &str, description: &str) -> ReferenceOr<Parameter> {
    ReferenceOr::Item(Parameter::Path {
        parameter_data: parameter(name, description, json!({ "type": "string" }), true),
        style: Default::default(),
    })
}

fn query_parameter(name: &str, description: &str, schema: Value, style: QueryStyle) -> ReferenceOr<Parameter> {
    ReferenceOr::Item(Parameter::Query {
        parameter_data: parameter(name, description, schema, false),
        allow_reserved: false,
        style,
        allow_empty_value: None,
    })
}

fn header_parameter(name: &str, description: &str) -> ReferenceOr<Parameter> {
    ReferenceOr::Item(Parameter::Header {
        parameter_data: parameter(name, description, json!({ "type": "string" }), false),
        style: Default::default(),
    })
}

fn request_body(schema: Value) -> ReferenceOr<RequestBody> {
    ReferenceOr::Item(RequestBody {
        content: [(
            "application/json".to_owned(),
            media(Schema::try_from(schema).unwrap_or_default()),
        )]
        .into_iter()
        .collect(),
        required: true,
        ..Default::default()
    })
}

fn json_response(description: &str, schema: Value, has_etag: bool) -> Answer {
    let mut response = Answer {
        description: description.to_owned(),
        content: [(
            "application/json".to_owned(),
            media(Schema::try_from(schema).unwrap_or_default()),
        )]
        .into_iter()
        .collect(),
        ..Default::default()
    };
    if has_etag {
        response.headers.insert(
            "ETag".to_owned(),
            ReferenceOr::Item(header_of("The record's version, which `If-Match` sends back.")),
        );
    }
    response
}

fn plain_response(description: &str) -> Answer {
    Answer {
        description: description.to_owned(),
        ..Default::default()
    }
}

fn accepted() -> Answer {
    let mut response = json_response(
        "The run is queued: its status is at `Location`, which `run` repeats.",
        reference("AcceptedRun").to_value(),
        false,
    );
    response.headers.insert(
        "Location".to_owned(),
        ReferenceOr::Item(header_of("The URL of the run, `{api}/runs/{id}`.")),
    );
    response
}

fn header_of(description: &str) -> Header {
    Header {
        description: Some(description.to_owned()),
        style: HeaderStyle::Simple,
        required: true,
        deprecated: None,
        format: ParameterSchemaOrContent::Schema(object(
            Schema::try_from(json!({ "type": "string" })).unwrap_or_default(),
        )),
        example: None,
        examples: Default::default(),
        extensions: Default::default(),
    }
}

fn responses(own: impl IntoIterator<Item = (u16, Answer)>, problems: &[u16]) -> Responses {
    let mut responses = Responses::default();
    for (status, response) in own {
        responses
            .responses
            .insert(StatusCode::Code(status), ReferenceOr::Item(response));
    }
    for &status in problems {
        responses.responses.insert(
            StatusCode::Code(status),
            ReferenceOr::ref_("#/components/responses/Problem"),
        );
    }
    responses
}

// An operation that a tenant without a subscription gets a `402` from.
fn gated(mut operation: Operation, is_gated: bool) -> Operation {
    if let (true, Some(responses)) = (is_gated, &mut operation.responses) {
        let problem = ReferenceOr::ref_("#/components/responses/Problem");
        responses.responses.insert(StatusCode::Code(402), problem);
    }
    operation
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_contract_s_problem_is_one_of_the_document_s_schemas() {
        let schemas: serde_json::Map<String, Value> = contract_schemas()
            .into_iter()
            .map(|(name, schema)| (name, schema.to_value()))
            .collect();
        assert_eq!(
            schemas["Problem"]["properties"]["errors"]["items"],
            json!({ "$ref": "#/components/schemas/ProblemError" })
        );
        assert_eq!(
            schemas["Problem"]["properties"]["record"],
            json!({ "$ref": "#/components/schemas/Record" })
        );
        assert_eq!(schemas["Record"]["type"], "object");
        let written = serde_json::to_string(&schemas).unwrap();
        for reference in written
            .split("\"$ref\":\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
        {
            let name = reference
                .strip_prefix("#/components/schemas/")
                .expect("a component's reference");
            assert!(schemas.contains_key(name), "the document has no `{name}`");
        }
    }

    #[test]
    fn a_representation_s_definitions_join_the_document_s_schemas() {
        let mut schema = Schema::try_from(json!({
            "type": "object",
            "properties": { "author": { "$ref": "#/$defs/Author" } },
        }))
        .unwrap();
        to_components(&mut schema);
        assert_eq!(
            schema.as_value()["properties"]["author"],
            json!({ "$ref": "#/components/schemas/Author" })
        );
    }
}
