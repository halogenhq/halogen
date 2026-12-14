//! The OpenAPI 3.1 document of the panel's API, `GET {panel}/api/openapi.json`, which
//! `halogen:openapi` writes to a file: the operations that each resource's `ApiAccess` opens, their
//! parameters, the JSON Schemas 2020-12 of what they take and answer from the same builders that the
//! MCP server describes them with, the problem details of their errors, and the bearer credential.
//!
//! aide's model holds a schema as schemars gives it, boolean schemas and every keyword included,
//! which OpenAPI 3.1's Schema Object, a superset of JSON Schema 2020-12, takes as it is.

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
use crate::form::{FieldAccess, Operation as Write, fields_json_schema};
use crate::http::PanelUser;
use crate::panel::AnyPanel;
use crate::resource::{Exposure, Resource};
use crate::{Panel, PanelId};

/// The name of the bearer credential's security scheme.
const BEARER: &str = "accessToken";

/// The document of `panel`'s API, as JSON, which `GET {panel}/api/openapi.json` answers. The panel
/// builds it once, on the first request.
///
/// # Errors
///
/// Fails when the document can't be built (see [`document`]).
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

/// The OpenAPI 3.1 document of what `panel`'s API serves.
///
/// # Errors
///
/// Fails when two host types of the panel's resources, their representations and inputs, define one
/// schema name differently.
pub(crate) fn document<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<OpenApi> {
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
        let record = record_schema(slug, access, &mut components)?;
        let input = access
            .input_schema()
            .map(|schema| hoisted(slug, schema, &mut components))
            .transpose()?;
        let described = Described {
            slug,
            base: &base,
            record: &record,
            input: input.as_ref(),
            is_nested: resource.identity().parent_model().is_some(),
        };
        described.add(&**resource, access, &mut paths);
    }
    if let Some(api) = &panel.ai.api {
        if api.has_search {
            insert(&mut paths, "/search".to_owned(), |item| item.get = Some(search()));
        }
        for &name in &api.actions {
            insert(&mut paths, format!("/actions/{name}"), |item| {
                item.post = Some(panel_action(name));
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

/// Whether `resource` is the first registration of its type, which the API serves, as the global
/// search does: a resource registered again with a configuration answers under its own slug.
pub(crate) fn is_first<U>(panel: &AnyPanel<U>, resource: &dyn Resource<U>) -> bool {
    panel
        .resource_slugs
        .values()
        .any(|slug| slug == resource.identity().slug())
}

/// The server of the API: the panel's URL, or with tenants, the tenant's with the variable `tenant`.
fn server<U: PanelUser>(panel: &AnyPanel<U>) -> Server {
    let tenancy = &panel.tenancy;
    if !tenancy.is_enabled() {
        return Server {
            url: panel.root_url("/api"),
            ..Default::default()
        };
    }
    let url = match tenancy.domain.as_deref() {
        Some(domain) => {
            let app = laravel::config().app.url.clone();
            let scheme = app.split_once("://").map_or("https", |(scheme, _)| scheme).to_owned();
            format!("{scheme}://{domain}{}/api", panel.path.trim_end_matches('/'))
        }
        None => {
            let prefix = tenancy
                .route_prefix
                .as_deref()
                .map(|prefix| format!("/{prefix}"))
                .unwrap_or_default();
            panel.root_url(&format!("{prefix}/{{tenant}}/api"))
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

/// What the operations of one resource describe of it.
struct Described<'a> {
    slug: &'a str,
    base: &'a str,
    record: &'a Schema,
    /// The input that the resource's writes take in place of the form's, if any.
    input: Option<&'a Schema>,
    is_nested: bool,
}

impl Described<'_> {
    /// Adds the operations that `access` opens on `resource` to `paths`.
    fn add<U>(&self, resource: &dyn Resource<U>, access: &Exposure, paths: &mut Paths) {
        let base = self.base;
        let record = format!("{base}/{{key}}");
        if access.reads {
            insert(paths, base.to_owned(), |item| item.get = Some(self.list()));
            insert(paths, record.clone(), |item| item.get = Some(self.read()));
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
            insert(paths, base.to_owned(), |item| item.post = Some(self.create(body)));
        }
        if access.updates {
            // An update saves the fields that it sends alone, so none is required.
            let mut body = input(Write::Edit);
            body.remove("required");
            insert(paths, record.clone(), |item| item.patch = Some(self.update(body)));
        }
        if access.deletes {
            insert(paths, record.clone(), |item| item.delete = Some(self.delete()));
        }
        for &name in access.actions().iter().chain(access.bulk_actions()) {
            let is_bulk = access.bulk_actions().contains(&name);
            insert(paths, format!("{base}/actions/{name}"), |item| {
                item.post = Some(self.action(name, is_bulk));
            });
        }
        for &relation in access.relation_managers() {
            insert(paths, format!("{record}/relationships/{relation}"), |item| {
                item.post = Some(self.relationship(relation, "attach"));
                item.delete = Some(self.relationship(relation, "detach"));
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
            ("read", "One of the list's tabs, by name.", json!({ "type": "string" })),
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
            "type": "object",
            "description": "The framework's paginator, with the records in `data`, the page's groups when it is \
                            grouped, and the summaries when it asks for them.",
            "properties": {
                "data": { "type": "array", "items": self.record.as_value() },
                "groups": { "type": "array", "items": reference("RecordGroup").to_value() },
                "summaries": reference("TableSummaries").to_value(),
            },
            "required": ["data"],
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
        operation.parameters.push(header_parameter(
            "If-None-Match",
            "The `ETag` of the version that the client holds, which answers `304` when it is still the record's.",
        ));
        operation.responses = Some(responses(
            [
                (200, json_response("The record.", self.record.clone().to_value(), true)),
                (
                    304,
                    plain_response("The record hasn't changed since the version that `If-None-Match` names."),
                ),
            ],
            &[401, 403, 404, 429],
        ));
        operation
    }

    fn create(&self, body: Schema) -> Operation {
        let mut operation = self.operation("create", format!("Create one of the {}", self.slug));
        operation.request_body = Some(request_body(body.to_value()));
        operation.responses = Some(responses(
            [(
                201,
                json_response("The record, created.", self.record.clone().to_value(), true),
            )],
            &[401, 403, 404, 422, 429],
        ));
        operation
    }

    fn update(&self, body: Schema) -> Operation {
        let mut operation = self.operation("update", format!("Update one of the {}", self.slug));
        operation.parameters.push(path_parameter("key", "The record's key."));
        operation.parameters.push(if_match());
        operation.request_body = Some(request_body(body.to_value()));
        operation.responses = Some(responses(
            [
                (
                    200,
                    json_response("The record, updated.", self.record.clone().to_value(), true),
                ),
                (
                    204,
                    plain_response("The record is updated, and out of what the user may read."),
                ),
            ],
            &[401, 403, 404, 412, 422, 428, 429],
        ));
        operation
    }

    fn delete(&self) -> Operation {
        let mut operation = self.operation("delete", format!("Delete one of the {}", self.slug));
        operation.parameters.push(path_parameter("key", "The record's key."));
        operation.parameters.push(if_match());
        operation.responses = Some(responses(
            [(204, plain_response("The record is deleted."))],
            &[401, 403, 404, 412, 428, 429],
        ));
        operation
    }

    fn action(&self, name: &str, is_bulk: bool) -> Operation {
        let mut operation = self.operation(&format!("actions.{name}"), format!("Run `{name}`"));
        let selection = match is_bulk {
            true => json!({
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
                            "read": { "type": "string", "description": "One of the list's tabs, by name." },
                            "except": { "type": "array", "items": { "type": "string" } },
                        },
                        "required": ["all"],
                        "additionalProperties": false,
                    },
                ],
            }),
            false => json!({
                "description": "The record to run on, or none for an action of the resource as a whole.",
                "type": "object",
                "properties": { "keys": { "type": "array", "items": { "type": "string" }, "maxItems": 1 } },
                "additionalProperties": false,
            }),
        };
        operation.request_body = Some(request_body(json!({
            "type": "object",
            "properties": {
                "selection": selection,
                "input": { "type": "object", "description": "The action's input, as its modal takes it." },
            },
            "additionalProperties": false,
        })));
        let mut parameters = vec![header_parameter(
            "If-Match",
            "For an action that requires the records' versions, the `ETag` of each selected record: without it the \
             run is a `428`, and an action of one record with an older one a `412` that carries the record as it is \
             now.",
        )];
        operation.parameters.append(&mut parameters);
        operation.responses = Some(responses(
            [
                (
                    200,
                    json_response("The outcome of each record, and the action's data.", outcomes(), false),
                ),
                (202, accepted()),
            ],
            &[401, 403, 404, 406, 412, 422, 423, 428, 429],
        ));
        operation
    }

    fn relationship(&self, relation: &str, verb: &str) -> Operation {
        let mut operation = self.operation(
            &format!("relationships.{relation}.{verb}"),
            format!("{} records of `{relation}`", capitalized(verb)),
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
                [(200, json_response("The outcome of each record.", outcomes(), false))],
                &[401, 403, 404, 422, 429],
            ),
        });
        operation
    }
}

/// The answer of an action's run: what it did with each selected record, and the action's data.
fn outcomes() -> Value {
    json!({
        "type": "object",
        "properties": {
            "records": { "type": "array", "items": reference("RecordOutcome").to_value() },
            "data": { "description": "The action's data, or `null` without any." },
        },
        "required": ["records", "data"],
    })
}

/// The schema of the records of the resource `slug`: the representation that its `ApiAccess`
/// answers with, or the projection's open object.
fn record_schema(slug: &str, access: &Exposure, components: &mut Components) -> laravel::Result<Schema> {
    match access.representation_schema() {
        Some(schema) => hoisted(slug, schema, components),
        None => Ok(reference("Record")),
    }
}

/// `schema`, a host type's root schema of the resource `slug`, as the document holds it: its
/// definitions joined to the document's schemas, and its references pointed there.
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

/// Points `schema`'s references to its definitions, which joined the document's components, there.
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

/// The contract's problem details, the open object of a record, a list's groups and summaries, and
/// an action's outcome on a record, as the document's schemas.
fn contract_schemas() -> Vec<(String, Schema)> {
    let errors: Value = serde_json::from_str(halogen_schema::contract::file("errors.schema.json")).unwrap_or_default();
    let records: Value =
        serde_json::from_str(halogen_schema::contract::file("records.schema.json")).unwrap_or_default();
    let flash: Value = serde_json::from_str(halogen_schema::contract::file("flash.schema.json")).unwrap_or_default();
    [
        ("Problem", &errors["$defs"]["Problem"]),
        ("ProblemError", &errors["$defs"]["ProblemError"]),
        ("Record", &records["$defs"]["ResourceRecord"]),
        ("RecordGroup", &records["$defs"]["RecordGroup"]),
        ("TableSummaries", &records["$defs"]["TableSummaries"]),
        ("ColumnSummaries", &records["$defs"]["ColumnSummaries"]),
        ("RecordOutcome", &flash["$defs"]["RecordOutcome"]),
        ("Outcome", &flash["$defs"]["Outcome"]),
    ]
    .into_iter()
    .filter_map(|(name, definition)| {
        let mut schema = Schema::try_from(definition.clone()).ok()?;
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

/// The global search's operation.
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
                    json!({ "type": "array", "items": { "type": "object" } }),
                    false,
                ),
            )],
            &[401, 429],
        )),
        ..Default::default()
    }
}

/// The operation of a page's action `name`.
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
                json_response(
                    "The action's data.",
                    json!({ "type": "object", "properties": { "data": true }, "required": ["data"] }),
                    false,
                ),
            )],
            &[401, 403, 404, 406, 422, 429],
        )),
        ..Default::default()
    }
}

/// The operation that reads a queued run.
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
                    json!({
                        "type": "object",
                        "properties": {
                            "id": { "type": "string" },
                            "action": { "type": "string" },
                            "status": { "enum": ["queued", "finished", "cancelled"] },
                            "progress": { "type": "integer", "minimum": 0, "maximum": 100 },
                            "records": { "type": "array", "items": reference("RecordOutcome").to_value() },
                        },
                        "required": ["id", "action", "status", "progress"],
                    }),
                    false,
                ),
            )],
            &[401, 404, 405, 429],
        )),
        ..Default::default()
    }
}

/// Adds to the path item at `path`, which it creates when it has none.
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

/// The `If-Match` of a write that requires the record's version.
fn if_match() -> ReferenceOr<Parameter> {
    header_parameter(
        "If-Match",
        "The `ETag` of the version that the client read: without it the write is a `428`, and with an older one \
         a `412` that carries the record as it is now.",
    )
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

/// The `202` of a queued run, which leads to the run's status.
fn accepted() -> Answer {
    let mut response = json_response(
        "The run is queued: its status is at `Location`, which `run` repeats.",
        json!({
            "type": "object",
            "properties": { "run": { "type": "string", "format": "uri" } },
            "required": ["run"],
        }),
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

/// The responses of an operation: its own, then the problem of each status in `problems`.
fn responses<const N: usize>(own: [(u16, Answer); N], problems: &[u16]) -> Responses {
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

fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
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
