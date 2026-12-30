package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"io/fs"
	"maps"
	"net/http"
	"strings"

	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/httpapi"
	"halogenhq.dev/halogen/schema"
)

const bearerScheme = "accessToken"

// The document is the same for every request and user, so the panel builds it once.
func (p *panel) apiDocument(r *web.Request) *web.Response {
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		return methodNotAllowed("GET, HEAD")
	}
	document, err := p.openAPI(r)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(document)
}

func (p *panel) openAPI(ctx context.Context) (jsontext.Value, error) {
	p.ai.document.once.Do(func() {
		var document map[string]any
		if document, p.ai.document.err = p.apiDescription(ctx); p.ai.document.err == nil {
			p.ai.document.json, p.ai.document.err = json.Marshal(document)
		}
	})

	return p.ai.document.json, p.ai.document.err
}

// OpenAPIDocument returns the OpenAPI 3.1 document of the panel's HTTP API, as GET {panel}/api/openapi.json answers
// it, and false for a panel without an API, for halogen:openapi. The application has registered the panel.
func (p *panel) OpenAPIDocument(ctx context.Context) (jsontext.Value, bool, error) {
	if p.ai.api == nil {
		return nil, false, nil
	}
	document, err := p.openAPI(ctx)

	return document, true, err
}

// apiDescription describes what the panel opens to the API, for every user: what a user may do of it is narrower.
func (p *panel) apiDescription(ctx context.Context) (map[string]any, error) {
	schemas, err := contractComponents()
	if err != nil {
		return nil, err
	}
	components := map[string]any{
		"securitySchemes": map[string]any{bearerScheme: map[string]any{
			"type":        "http",
			"scheme":      "bearer",
			"description": "A personal access token of one of the panel's users, whose scopes narrow what the user may do.",
		}},
		"schemas": schemas,
		"responses": map[string]any{"Problem": map[string]any{
			"description": "The request failed, as RFC 9457's problem details say.",
			"content":     map[string]any{httpapi.ContentType: map[string]any{"schema": componentRef("Problem")}},
		}},
	}
	paths := map[string]map[string]any{}
	tags := []any{}
	hasActions := false
	for _, resource := range p.apiResources() {
		exposure := resource.resolved.exposures[bind.InterfaceAPI]
		hasActions = hasActions || exposure.HasActions()
		slug := resource.labels.Slug
		base := "/" + slug
		if parent := resource.parent(); parent != nil {
			base = "/" + parent.labels.Slug + "/{parent_key}/" + slug
		}
		tag := map[string]any{"name": slug}
		if exposure.Description != "" {
			tag["description"] = exposure.Description
		}
		tags = append(tags, tag)
		described := describedResource{slug: slug, nested: resource.parent() != nil, versioned: !resource.withoutVersionCheck}
		described.row, described.record = resource.recordComponents(exposure, schemas)
		described.gated = p.needsSubscription(resource)
		if parent := resource.parent(); parent != nil {
			described.gated = described.gated || p.needsSubscription(parent)
		}
		described.add(p, resource, exposure, base, paths)
	}
	if api := p.ai.api; api != nil {
		if api.Search {
			pathItem(paths, "/search")["get"] = searchOperation()
		}
		for _, action := range api.Actions {
			run, open := p.panelRun(action.Name)
			pathItem(paths, "/actions/"+action.Name)["post"] = gatedWhen(open && run.needsSubscription(), panelActionOperation(action.Name))
		}
	}
	if hasActions {
		pathItem(paths, "/runs/{id}")["get"] = runOperation()
	}

	return map[string]any{
		"openapi":    "3.1.0",
		"info":       map[string]any{"title": p.brandName + " API", "version": halogenVersion()},
		"servers":    []any{p.apiServer(ctx)},
		"paths":      paths,
		"components": components,
		"security":   []any{map[string]any{bearerScheme: []string{}}},
		"tags":       tags,
	}, nil
}

func halogenVersion() string {
	for _, module := range builtModules() {
		if module.Path == "halogenhq.dev/halogen" && module.Version != "" {
			return strings.TrimPrefix(module.Version, "v")
		}
	}

	return "0.0.0"
}

// A panel with tenants serves the API under each tenant, which the server's variable names.
func (p *panel) apiServer(ctx context.Context) map[string]any {
	root := strings.TrimSuffix(urls.To(ctx, "/"), "/")
	if p.tenancy == nil {
		return map[string]any{"url": root + p.basePath() + apiPath}
	}
	url := root + p.basePath()
	if prefix := p.tenantOptions.prefix; prefix != "" {
		url += "/" + prefix
	}
	url += "/{tenant}" + apiPath
	if domain := p.tenantOptions.domain; domain != "" {
		scheme, _, _ := strings.Cut(root, "://")
		url = scheme + "://" + domain + p.basePath() + apiPath
	}

	return map[string]any{
		"url": url,
		"variables": map[string]any{"tenant": map[string]any{
			"default":     "",
			"description": "The tenant's segment, as its URLs in the panel have it.",
		}},
	}
}

// recordComponents are the schemas of a list's row and of a record that a read or a write answers: the
// representation's, or else the attributes that the list and the View page show, as the components posts.row and
// posts.record.
func (r *resource) recordComponents(exposure bind.Exposure, schemas map[string]any) (row, record map[string]any) {
	if exposure.Representation != nil {
		represented := typeSchema(exposure.Representation)
		return represented, represented
	}
	name := strings.ReplaceAll(r.labels.Slug, "/", ".")
	schemas[name+".row"], schemas[name+".record"] = r.describedRecords(exposure)

	return componentRef(name + ".row"), componentRef(name + ".record")
}

type describedResource struct {
	slug        string
	row, record map[string]any
	nested      bool
	// Whether an answer carries the record's ETag, which a write sends back.
	versioned bool
	// gated is whether the resource, or its parent, needs the tenant's subscription.
	gated bool
}

// gatedWhen adds the 402 that a tenant without a subscription gets from operation.
func gatedWhen(gated bool, operation map[string]any) map[string]any {
	if gated {
		maps.Copy(operation["responses"].(map[string]any), responses(nil, http.StatusPaymentRequired))
	}

	return operation
}

func (d describedResource) add(p *panel, resource *resource, exposure bind.Exposure, base string, paths map[string]map[string]any) {
	record := base + "/{key}"
	if exposure.Reads {
		pathItem(paths, base)["get"] = gatedWhen(d.gated, d.list())
		pathItem(paths, record)["get"] = gatedWhen(d.gated, d.read())
	}
	input := func(operation schema.Operation) map[string]any {
		if exposure.InputType != nil {
			return typeSchema(exposure.InputType)
		}
		write, _ := resource.writesOf(bind.Access{}, exposure, operation)
		return write.document()
	}
	if exposure.Creates {
		pathItem(paths, base)["post"] = gatedWhen(d.gated, d.create(input(schema.OperationCreate)))
	}
	if exposure.Updates {
		// An update saves the form's fields that it sends alone, so none is required. An input of its own is
		// decoded whole.
		body := input(schema.OperationEdit)
		if exposure.InputType == nil {
			delete(body, "required")
		}
		pathItem(paths, record)["patch"] = gatedWhen(d.gated, d.update(body))
	}
	if exposure.Deletes {
		pathItem(paths, record)["delete"] = gatedWhen(d.gated, d.delete())
	}
	for _, action := range exposure.Actions {
		pathItem(paths, base+"/actions/"+action.Name)["post"] = gatedWhen(d.gated, d.action(action.Name, false))
	}
	for _, action := range exposure.BulkActions {
		pathItem(paths, base+"/actions/"+action.Name)["post"] = gatedWhen(d.gated, d.action(action.Name, true))
	}
	if places := resource.filePlaces(); len(places) > 0 {
		pathItem(paths, record+"/"+apiFiles+"/{file}")["get"] = gatedWhen(d.gated, d.file(places))
	}
	for _, relation := range exposure.RelationManagers {
		item := pathItem(paths, record+"/relationships/"+relation)
		related := p.relatedBy(resource, relation)
		gated := d.gated || related != nil && p.needsSubscription(related)
		item["post"], item["delete"] = gatedWhen(gated, d.relationship(relation, "attach")), gatedWhen(gated, d.relationship(relation, "detach"))
	}
}

func (d describedResource) operation(id, summary string) map[string]any {
	parameters := []any{}
	if d.nested {
		parameters = append(parameters, pathParameter("parent_key", "The key of the parent record."))
	}

	return map[string]any{
		"tags":        []string{d.slug},
		"summary":     summary,
		"operationId": strings.ReplaceAll(d.slug, "/", ".") + "." + id,
		"parameters":  parameters,
	}
}

func (d describedResource) withParameters(operation map[string]any, parameters ...any) map[string]any {
	operation["parameters"] = append(operation["parameters"].([]any), parameters...)

	return operation
}

func (d describedResource) list() map[string]any {
	operation := d.operation("list", "List the "+d.slug)
	for _, parameter := range []struct {
		name, description string
		schema            map[string]any
	}{
		{"search", "The search across the table's searchable columns.", map[string]any{"type": "string"}},
		{"sort", "Comma-separated columns, at most five, each prefixed with `-` when descending.", map[string]any{"type": "string"}},
		{"page", "The page.", map[string]any{"type": "integer", "minimum": 1}},
		{"cursor", "The cursor of a cursor paginator's page.", map[string]any{"type": "string"}},
		{"per_page", "The page's size.", map[string]any{"type": "integer", "minimum": 1}},
		{"group", "One of the list's groups, prefixed with `-` for the groups from the highest value down.", map[string]any{"type": "string"}},
		{"summaries", "`true` for the summaries of the columns that the list sums up.", map[string]any{"type": "boolean"}},
		{"tab", "One of the list's tabs, by name.", map[string]any{"type": "string"}},
		{"lens", "One of the resource's lenses, by name, in place of a tab.", map[string]any{"type": "string"}},
		{"locale", "The content locale that translatable columns show, as in `vi`.", map[string]any{"type": "string"}},
	} {
		d.withParameters(operation, queryParameter(parameter.name, parameter.description, parameter.schema, "form"))
	}
	d.withParameters(operation, queryParameter("filter", "Each filter's value by its name, as `filter[status]=published`.", map[string]any{"type": "object"}, "deepObject"))
	page := map[string]any{"allOf": []any{
		componentRef("RecordPage"),
		map[string]any{"properties": map[string]any{"data": map[string]any{"items": d.row}}},
	}}
	operation["responses"] = responses(map[int]any{200: jsonResponse("The page of records.", page, false)}, 401, 403, 404, 422, 429)

	return operation
}

const (
	ifMatchWrite = "The `ETag` of the version that the client read: without it the write is a `428`, and with an older one a `412` that carries the record as it is now."
	ifMatchRun   = "For an action that requires the records' versions, the `ETag` of each selected record: without it the run is a `428`, and an action of one record with an older one a `412` that carries the record as it is now."
)

// overVersion gives operation the If-Match that description describes, and returns the statuses that refuse it, with
// those of a version that is missing or old. A resource without its version check asks for neither.
func (d describedResource) overVersion(operation map[string]any, description string, statuses ...int) []int {
	if !d.versioned {
		return statuses
	}
	d.withParameters(operation, headerParameter("If-Match", description))

	return append(statuses, 412, 428)
}

func (d describedResource) read() map[string]any {
	operation := d.withParameters(d.operation("read", "Read one of the "+d.slug), pathParameter("key", "The record's key."))
	answers := map[int]any{200: jsonResponse("The record.", d.record, d.versioned)}
	if d.versioned {
		d.withParameters(operation, headerParameter("If-None-Match", "The `ETag` of the version that the client holds, which answers `304` when it is still the record's."))
		answers[304] = plainResponse("The record hasn't changed since the version that `If-None-Match` names.")
	}
	operation["responses"] = responses(answers, 401, 403, 404, 429)

	return operation
}

func (d describedResource) file(places []string) map[string]any {
	description := "The field that holds the file: `" + strings.Join(places, "`, `") + "`. A position from 0 follows a field that lists its files, as in `{field}.0`, and stands in place of `*`."
	operation := d.withParameters(d.operation(apiFiles+".read", "Download a file of one of the "+d.slug), pathParameter("key", "The record's key."), pathParameter("file", description))
	answer := plainResponse("The file's bytes, in the type that its disk gives it.")
	answer["content"] = map[string]any{"*/*": map[string]any{}}
	operation["responses"] = responses(map[int]any{200: answer}, 401, 403, 404, 429)

	return operation
}

func (d describedResource) create(body map[string]any) map[string]any {
	operation := d.operation("create", "Create one of the "+d.slug)
	operation["requestBody"] = requestBody(body)
	operation["responses"] = responses(map[int]any{201: jsonResponse("The record, created. A credential or a user who may not read it gets no body and no `ETag`.", d.record, d.versioned)}, 401, 403, 404, 409, 422, 429)

	return operation
}

func (d describedResource) update(body map[string]any) map[string]any {
	operation := d.withParameters(d.operation("update", "Update one of the "+d.slug), pathParameter("key", "The record's key."))
	refusals := d.overVersion(operation, ifMatchWrite, 401, 403, 404, 409, 422, 429)
	operation["requestBody"] = requestBody(body)
	operation["responses"] = responses(map[int]any{
		200: jsonResponse("The record, updated.", d.record, d.versioned),
		204: plainResponse("The record is updated, and out of what the user or the credential may read."),
	}, refusals...)

	return operation
}

func (d describedResource) delete() map[string]any {
	operation := d.withParameters(d.operation("delete", "Delete one of the "+d.slug), pathParameter("key", "The record's key."))
	refusals := d.overVersion(operation, ifMatchWrite, 401, 403, 404, 409, 429)
	operation["responses"] = responses(map[int]any{204: plainResponse("The record is deleted.")}, refusals...)

	return operation
}

func (d describedResource) action(name string, bulk bool) map[string]any {
	keys := map[string]any{"type": "array", "items": map[string]any{"type": "string"}}
	selection := map[string]any{
		"description": "The record to run on, or none for an action of the resource as a whole.",
		"type":        "object",
		"properties": map[string]any{
			"keys": map[string]any{"type": "array", "items": map[string]any{"type": "string"}, "maxItems": 1},
		},
		"additionalProperties": false,
	}
	if bulk {
		selection = map[string]any{
			"description": "The records to run on: their keys, or all those that the filters and the search find but the excepted keys.",
			"oneOf": []any{
				map[string]any{
					"type":                 "object",
					"properties":           map[string]any{"keys": keys},
					"required":             []string{"keys"},
					"additionalProperties": false,
				},
				map[string]any{
					"type": "object",
					"properties": map[string]any{
						"all":     map[string]any{"const": true},
						"filters": map[string]any{"type": "object"},
						"search":  map[string]any{"type": "string"},
						"tab":     map[string]any{"type": "string", "description": "One of the list's tabs, by name."},
						"lens":    map[string]any{"type": "string", "description": "One of the resource's lenses, by name, in place of a tab."},
						"except":  keys,
					},
					"required":             []string{"all"},
					"additionalProperties": false,
				},
			},
		}
	}
	operation := d.operation("actions."+name, "Run `"+name+"`")
	refusals := d.overVersion(operation, ifMatchRun, 401, 403, 404, 406, 409, 422, 423, 429)
	body := map[string]any{
		"type": "object",
		"properties": map[string]any{
			"selection": selection,
			"input":     map[string]any{"type": "object", "description": "The action's input, as its modal takes it."},
		},
		"additionalProperties": false,
	}
	if bulk {
		body["required"] = []string{"selection"}
	}
	operation["requestBody"] = requestBody(body)
	operation["responses"] = responses(map[int]any{
		200: jsonResponse("The outcome of each record, and the action's data.", componentRef("ActionRunResult"), false),
		202: acceptedResponse(),
	}, refusals...)

	return operation
}

func (d describedResource) relationship(relation, verb string) map[string]any {
	operation := d.withParameters(d.operation("relationships."+relation+"."+verb, fmt.Sprintf("%s records of `%s`", str.UpperFirst(verb), relation)),
		pathParameter("key", "The record's key."))
	keys := map[string]any{"type": "array", "items": map[string]any{"type": "string"}, "minItems": 1}
	if verb == "attach" {
		operation["requestBody"] = requestBody(map[string]any{
			"type": "object",
			"properties": map[string]any{
				"keys":  keys,
				"input": map[string]any{"type": "object", "description": "The join row's input, as the attach form takes it."},
			},
			"required":             []string{"keys"},
			"additionalProperties": false,
		})
		operation["responses"] = responses(map[int]any{204: plainResponse("The records are linked as asked.")}, 401, 403, 404, 422, 429)
		return operation
	}
	operation["requestBody"] = requestBody(map[string]any{
		"type":                 "object",
		"properties":           map[string]any{"keys": keys},
		"required":             []string{"keys"},
		"additionalProperties": false,
	})
	operation["responses"] = responses(map[int]any{200: jsonResponse("The outcome of each record.", componentRef("ActionRunResult"), false)}, 401, 403, 404, 422, 429)

	return operation
}

func searchOperation() map[string]any {
	return map[string]any{
		"tags":        []string{"search"},
		"summary":     "Search the records",
		"operationId": "search",
		"parameters":  []any{queryParameter("search", "What to search for, cut to 1,000 characters.", map[string]any{"type": "string"}, "form")},
		"responses": responses(map[int]any{200: jsonResponse("The results by resource, as the panel's global search groups them.",
			map[string]any{"type": "array", "items": componentRef("GlobalSearchResultGroup")}, false)}, 401, 429),
	}
}

func panelActionOperation(name string) map[string]any {
	return map[string]any{
		"tags":        []string{"actions"},
		"summary":     "Run `" + name + "`",
		"operationId": "actions." + name,
		"requestBody": requestBody(map[string]any{
			"type":                 "object",
			"properties":           map[string]any{"input": map[string]any{"type": "object", "description": "The action's input, as its modal takes it."}},
			"additionalProperties": false,
		}),
		"responses": responses(map[int]any{200: jsonResponse("The action's data.", componentRef("PanelActionResult"), false)},
			401, 403, 404, 406, 422, 423, 429),
	}
}

func runOperation() map[string]any {
	return map[string]any{
		"tags":        []string{"runs"},
		"summary":     "Read a queued run",
		"operationId": "runs.read",
		"parameters":  []any{pathParameter("id", "The run's ID, from the `Location` of its `202`.")},
		"responses": responses(map[int]any{200: jsonResponse("The run's status and, once it ended, its outcome on each record.",
			componentRef("RunStatus"), false)}, 401, 404, 405, 429),
	}
}

func pathItem(paths map[string]map[string]any, path string) map[string]any {
	if paths[path] == nil {
		paths[path] = map[string]any{}
	}

	return paths[path]
}

func componentRef(name string) map[string]any {
	return map[string]any{"$ref": "#/components/schemas/" + name}
}

func parameterOf(in, name, description string, schema map[string]any, required bool) map[string]any {
	return map[string]any{"in": in, "name": name, "description": description, "required": required, "schema": schema}
}

func pathParameter(name, description string) map[string]any {
	return parameterOf("path", name, description, map[string]any{"type": "string"}, true)
}

func queryParameter(name, description string, schema map[string]any, style string) map[string]any {
	parameter := parameterOf("query", name, description, schema, false)
	parameter["style"] = style

	return parameter
}

func headerParameter(name, description string) map[string]any {
	return parameterOf("header", name, description, map[string]any{"type": "string"}, false)
}

func requestBody(schema map[string]any) map[string]any {
	return map[string]any{"required": true, "content": map[string]any{"application/json": map[string]any{"schema": schema}}}
}

func jsonResponse(description string, schema map[string]any, etag bool) map[string]any {
	response := map[string]any{
		"description": description,
		"content":     map[string]any{"application/json": map[string]any{"schema": schema}},
	}
	if etag {
		response["headers"] = map[string]any{"ETag": headerOf("The record's version, which `If-Match` sends back.")}
	}

	return response
}

func plainResponse(description string) map[string]any {
	return map[string]any{"description": description}
}

func acceptedResponse() map[string]any {
	response := jsonResponse("The run is queued: its status is at `Location`, which `run` repeats.", componentRef("AcceptedRun"), false)
	response["headers"] = map[string]any{"Location": headerOf("The URL of the run, `{api}/runs/{id}`.")}

	return response
}

func headerOf(description string) map[string]any {
	return map[string]any{"description": description, "required": true, "style": "simple", "schema": map[string]any{"type": "string"}}
}

func responses(own map[int]any, problems ...int) map[string]any {
	answers := map[string]any{}
	for status, response := range own {
		answers[fmt.Sprint(status)] = response
	}
	for _, status := range problems {
		answers[fmt.Sprint(status)] = map[string]any{"$ref": "#/components/responses/Problem"}
	}

	return answers
}

// The contract's definitions that the document refers to, with those that they name.
var contractDefinitions = map[string][]string{
	"api.schema.json":       {"AcceptedRun", "ActionRunResult", "PanelActionResult", "RecordPage", "RunState", "RunStatus"},
	"errors.schema.json":    {"Problem", "ProblemError"},
	"pages.schema.json":     {"GlobalSearchResult", "GlobalSearchResultAction", "GlobalSearchResultDetail", "GlobalSearchResultGroup"},
	"paginator.schema.json": {"PaginatorLink"},
	"records.schema.json":   {"ColumnSummaries", "Outcome", "RecordGroup", "RecordOutcome", "TableSummaries"},
	"schema.schema.json":    {"Color"},
}

func contractComponents() (map[string]any, error) {
	schemas := map[string]any{
		// The API takes out what a page's record carries under keys that start with $.
		"Record": map[string]any{"description": "A record's attributes, by name.", "type": "object"},
		// The contract lists every icon, which a client that draws none has no use for.
		"Icon": map[string]any{"description": "An icon's name.", "type": "string"},
	}
	for file, names := range contractDefinitions {
		content, err := fs.ReadFile(schema.Contract(), file)
		if err != nil {
			return nil, err
		}
		var document struct {
			Defs map[string]jsontext.Value `json:"$defs"`
		}
		if err := json.Unmarshal(content, &document); err != nil {
			return nil, fmt.Errorf("the contract's %s: %w", file, err)
		}
		for _, name := range names {
			var decoded any
			if err := json.Unmarshal(document.Defs[name], &decoded); err != nil {
				return nil, fmt.Errorf("the contract's %s: %w", name, err)
			}
			schemas[name] = toComponents(decoded)
		}
	}

	return schemas, nil
}

func toComponents(value any) any {
	switch value := value.(type) {
	case map[string]any:
		for key, member := range value {
			reference, ok := member.(string)
			if key != "$ref" || !ok {
				value[key] = toComponents(member)
				continue
			}
			if _, name, found := strings.Cut(reference, "$defs/"); found {
				if name == "ResourceRecord" {
					name = "Record"
				}
				value[key] = "#/components/schemas/" + name
			}
		}
	case []any:
		for i, item := range value {
			value[i] = toComponents(item)
		}
	}

	return value
}
