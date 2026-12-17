package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"net/url"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/rate"
	"go.laravel.com/str"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/httpapi"
	"halogenhq.dev/halogen/schema"
)

// A program's search counts against a budget of its own, by its user, beside the API's.
var apiSearchLimit = rate.PerMinute(60)

func invalidAt(field, message string) error {
	var invalid validation.Errors
	invalid.Add(field, message)

	return &web.InputError{Fields: invalid}
}

// under moves the fields of an invalid input under member, as a program's body nests them.
func under(member string, err error) error {
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok {
		return err
	}
	moved := make(validation.Errors, 0, len(invalid.Fields))
	for _, field := range invalid.Fields {
		switch {
		case field.Field == "" || field.Field == member:
		case member == "selection" && field.Field == "selection":
		default:
			field.Field = member + "." + field.Field
		}
		moved = append(moved, field)
	}

	return &web.InputError{Fields: moved}
}

// requestObject reads a program's body as a JSON object, and an empty body as an empty one.
func requestObject(r *web.Request) (map[string]jsontext.Value, error) {
	body, err := requestJSON(r)
	if err != nil {
		return nil, err
	}
	var object map[string]jsontext.Value
	if json.Unmarshal(body, &object) != nil || object == nil {
		return nil, invalidAt("", "The body must be a JSON object.")
	}

	return object, nil
}

// An action's input is an object, which a body may leave out.
func inputOf(body map[string]jsontext.Value) (jsontext.Value, error) {
	input := body["input"]
	switch {
	case len(input) == 0 || input.Kind() == 'n':
		return jsontext.Value("{}"), nil
	case input.Kind() != '{':
		return nil, invalidAt("input", "The input must be an object.")
	}

	return input, nil
}

// keysIn reads a list of keys, each a string or a number.
func keysIn(value jsontext.Value) ([]string, bool) {
	var items []jsontext.Value
	if json.Unmarshal(value, &items) != nil {
		return nil, false
	}
	keys := []string{}
	for _, item := range items {
		switch item.Kind() {
		case '"':
			var key string
			if json.Unmarshal(item, &key) == nil {
				keys = append(keys, key)
			}
		case '0':
			keys = append(keys, string(item))
		}
	}

	return keys, true
}

// apiSelection is the records that a run's body selects.
type apiSelection struct {
	keys, except []string
	all          bool
	filters      map[string]jsontext.Value
	search, read *string
}

func selectionOf(value jsontext.Value) (apiSelection, error) {
	var selected apiSelection
	if len(value) == 0 || value.Kind() == 'n' {
		return selected, nil
	}
	var members map[string]jsontext.Value
	if value.Kind() != '{' || json.Unmarshal(value, &members) != nil {
		return selected, invalidAt("selection", "The selection must be an object.")
	}
	var invalid validation.Errors
	for _, name := range slices.Sorted(maps.Keys(members)) {
		value, at := members[name], "selection."+name
		wrongType := false
		switch name {
		case "keys", "except":
			keys, ok := keysIn(value)
			if !ok {
				invalid.Add(at, "It must be a list of keys.")
			} else if name == "keys" {
				selected.keys = keys
			} else {
				selected.except = keys
			}
		case "all":
			wrongType = json.Unmarshal(value, &selected.all) != nil
		case "filters":
			wrongType = value.Kind() != '{' || json.Unmarshal(value, &selected.filters) != nil
		case "search", "read":
			var text string
			wrongType = value.Kind() != '"' || json.Unmarshal(value, &text) != nil
			if name == "search" {
				selected.search = &text
			} else {
				selected.read = &text
			}
		default:
			invalid.Add(at, fmt.Sprintf("`%s` isn't part of a selection.", name))
		}
		if wrongType {
			invalid.Add(at, "It isn't of the type that it takes.")
		}
	}
	if len(invalid) > 0 {
		return selected, &web.InputError{Fields: invalid}
	}

	return selected, nil
}

type runTarget int

const (
	runsOnResource runTarget = iota
	runsOnRecord
	runsOnRecords
)

// apiRunOn is what a run runs on: the resource, one record, or a selection of records.
type apiRunOn struct {
	target    runTarget
	key       string
	selection apiSelection
}

func runOn(bulk bool, selected apiSelection) (apiRunOn, error) {
	if bulk {
		narrows := selected.read != nil || selected.search != nil || len(selected.filters) > 0 || len(selected.except) > 0
		if selected.all && len(selected.keys) == 0 || !selected.all && !narrows {
			return apiRunOn{target: runsOnRecords, selection: selected}, nil
		}
		return apiRunOn{}, invalidAt("selection", "A selection is `keys`, or `all` with an optional `read`, `search`, `filters` and `except`.")
	}
	if selected.all || len(selected.keys) > 1 {
		return apiRunOn{}, invalidAt("selection.keys", "This action runs on one record: name its key alone.")
	}
	if len(selected.keys) == 1 {
		return apiRunOn{target: runsOnRecord, key: selected.keys[0]}, nil
	}

	return apiRunOn{target: runsOnResource}, nil
}

// apiActions runs an action of the resource that its access opens, as the resource's pages run it.
func (p *panel) apiActions(r *web.Request, place apiPlace, name string) *web.Response {
	if r.Method != http.MethodPost {
		return methodNotAllowed("POST")
	}
	kind := bind.OperationAction
	bulk := slices.ContainsFunc(place.resource.exposures[bind.InterfaceAPI].BulkActions, func(ref bind.ActionRef) bool { return ref.Name == name })
	if bulk {
		kind = bind.OperationBulkAction
	}
	call, refused := p.apiCallOf(r, place, kind, name)
	if refused != nil {
		return refused
	}
	answer, err := call.runAction(r, name, bulk)
	if err != nil {
		return web.Fail(err)
	}

	return answer
}

func (c *apiCall) runAction(r *web.Request, name string, bulk bool) (*web.Response, error) {
	r = c.within(r)
	body, err := requestObject(r)
	if err != nil {
		return nil, err
	}
	input, err := inputOf(body)
	if err != nil {
		return nil, err
	}
	selected, err := selectionOf(body["selection"])
	if err != nil {
		return nil, err
	}
	run, err := runOn(bulk, selected)
	if err != nil {
		return nil, err
	}
	pg := c.pages()
	action, err := c.action(pg, name, run)
	if err != nil {
		return nil, err
	}
	if err := refuseProgramRun(action); err != nil {
		return nil, err
	}
	switch run.target {
	case runsOnRecord:
		if err := pg.refuseReadOnly(r, action.Schema.Name, runRecord); err != nil {
			return nil, err
		}
		return c.runOnRecord(r, pg, action, run.key, input)
	case runsOnResource:
		if err := pg.refuseReadOnly(r, action.Schema.Name, runNoRecord); err != nil {
			return nil, err
		}
		return c.runOnResource(r, pg, action, input)
	}
	if err := pg.refuseReadOnly(r, action.Schema.Name, runSelection); err != nil {
		return nil, err
	}

	return c.runOnRecords(r, pg, action, run.selection, input)
}

// The action that the run names where it runs: a record's, the resource's, or the toolbar's. A program runs neither a
// link nor an action that opens a page, and deletes through the record's DELETE.
func (c *apiCall) action(pg *resourcePages, name string, run apiRunOn) (*bind.Action, error) {
	ran := func(action *bind.Action) bool {
		switch action.Builtin {
		case bind.BuiltinNone, bind.BuiltinRestore, bind.BuiltinForceDelete:
			return true
		}
		return false
	}
	switch run.target {
	case runsOnRecords:
		if action, ok := findAction(pg.placed(placeToolbar), name); ok && action.Kind == bind.ActionBulk && (ran(action) || action.Builtin == bind.BuiltinDelete) {
			return action, nil
		}
	case runsOnRecord:
		if action, ok := pg.recordAction(name); ok && action.Kind == bind.ActionRecord && ran(action) {
			return action, nil
		}
	case runsOnResource:
		if action, ok := pg.recordLessAction(name); ok && action.Builtin == bind.BuiltinNone {
			return action, nil
		}
		if action, ok := pg.recordAction(name); ok && action.Kind == bind.ActionRecord {
			return nil, invalidAt("selection.keys", "This action runs on a record: name its key.")
		}
	}

	return nil, web.Errorf(http.StatusNotFound, "Not Found")
}

// A program can't give the password that an action asks for, nor download the file that one answers with.
func refuseProgramRun(action *bind.Action) error {
	if confirms := action.Schema.RequiresPasswordConfirmation; confirms != nil && *confirms {
		return web.Errorf(http.StatusLocked, "%s", "This action asks for the user's password, which only the panel's pages take: run it there.")
	}
	if action.Downloads {
		return web.Errorf(http.StatusNotAcceptable, "%s", "This action answers with a file, which only the panel's pages download: run it there.")
	}

	return nil
}

// A record's run compares If-Match with the version that a read gives, then hands the run the record's own version,
// which it compares again on the record that it locks.
func (c *apiCall) runOnRecord(r *web.Request, pg *resourcePages, action *bind.Action, key string, input jsontext.Value) (*web.Response, error) {
	record, err := c.resource.find(r, key)
	if err != nil {
		return nil, err
	}
	if err := pg.offers(r, action, record); err != nil {
		return nil, err
	}
	query := url.Values{}
	if requiresVersion(action) {
		version, stale, err := c.precondition(r, record)
		if err != nil {
			return nil, err
		}
		if stale {
			return c.stale(r, key), nil
		}
		if version != "" {
			own, err := c.resource.recordVersion(r, record)
			if err != nil {
				return nil, err
			}
			query.Set("version", own.String())
		}
	}
	run, err := programRequest(r.Context(), r, http.MethodPost, input, query)
	if err != nil {
		return nil, err
	}
	prepared, err := pg.prepare(run, action)
	if err != nil {
		return nil, under("input", err)
	}
	slug := c.resource.Labels().Slug
	if isQueued(action) {
		if err := pg.throttle(run, action.RateLimit, slug+"|"+action.Schema.Name+"|"+key); err != nil {
			return nil, err
		}
		_, batch, err := pg.enqueue(run, action, queuedRecord, []string{key}, nil)
		if err != nil {
			return nil, err
		}
		return c.queued(r, batch), nil
	}
	var result *bind.Result
	if action.Builtin == bind.BuiltinNone {
		result, err = pg.runAction(run, action, key, record, prepared)
	} else {
		err = db.Transaction(run, func(ctx context.Context) error {
			current, err := c.resource.lockRecord(ctx, record)
			if err != nil {
				return err
			}
			return pg.runRecovery(ctx, action, current, "")
		})
	}
	if web.StatusOf(err) == http.StatusConflict && query.Has("version") {
		return c.stale(r, key), nil
	}
	if err != nil {
		return nil, under("input", err)
	}

	return ranAnswer([]schema.RecordOutcome{{Key: key, Outcome: schema.OutcomeSucceeded}}, result)
}

func (c *apiCall) runOnResource(r *web.Request, pg *resourcePages, action *bind.Action, input jsontext.Value) (*web.Response, error) {
	if err := pg.offers(r, action, nil); err != nil {
		return nil, err
	}
	if err := pg.throttle(r, action.RateLimit, c.resource.Labels().Slug+"|"+action.Schema.Name); err != nil {
		return nil, err
	}
	run, err := programRequest(r.Context(), r, http.MethodPost, input, nil)
	if err != nil {
		return nil, err
	}
	prepared, err := pg.prepare(run, action)
	if err != nil {
		return nil, under("input", err)
	}
	prepared, stored, err := pg.storeModalFiles(run, action, prepared)
	if err != nil {
		return nil, under("input", err)
	}
	// The action may write the stored files before it fails.
	stored.Hold(run)
	result, err := action.Handle(run, nil, prepared)
	stored.Settle(run, err)
	if err != nil {
		return nil, under("input", err)
	}

	return ranAnswer([]schema.RecordOutcome{}, result)
}

// A bulk run checks every version that If-Match names before any record runs, where the panel's skips each record that
// changed. One that changes between the check and its lock is still skipped.
func (c *apiCall) runOnRecords(r *web.Request, pg *resourcePages, action *bind.Action, selected apiSelection, input jsontext.Value) (*web.Response, error) {
	if err := pg.panel.accounts.CheckAction(r, action.Schema, nil, false); err != nil {
		return nil, err
	}
	keys, err := c.selectedKeys(r, action, selected)
	if err != nil {
		return nil, err
	}
	var versions map[string]any
	if requiresVersion(action) {
		if versions, err = c.versions(r, keys); err != nil {
			return nil, err
		}
	}
	run, err := programRequest(r.Context(), r, http.MethodPost, map[string]jsontext.Value{"input": input}, nil)
	if err != nil {
		return nil, err
	}
	prepared, err := pg.prepare(run, action)
	if err != nil {
		return nil, under("input", err)
	}
	if err := pg.throttle(run, action.RateLimit, c.resource.Labels().Slug+"|"+action.Schema.Name); err != nil {
		return nil, err
	}
	if isQueued(action) {
		_, batch, err := pg.enqueue(run, action, queuedBulk, keys, versions)
		if err != nil {
			return nil, err
		}
		return c.queued(r, batch), nil
	}
	ctx, tell := gather(context.WithValue(run.Context(), batchKey{}, str.ULID()))
	defer tell()
	run = run.WithContext(ctx)
	trace := newTrace(pg.resource, action.Schema.Name)
	var outcomes []schema.RecordOutcome
	var result *bind.Result
	switch {
	case action.HandleCollection != nil:
		if outcomes, result, err = pg.collect(run, trace, action, keys, versions, prepared); err != nil {
			return nil, under("input", err)
		}
	case action.Atomic:
		outcomes = pg.runAtomic(run, trace, action, keys, versions, prepared)
	default:
		outcomes = pg.runEach(run, trace, action, keys, versions, prepared)
	}
	if c.exposure().KeptOut != nil {
		untitle(outcomes)
	}

	return ranAnswer(outcomes, result)
}

// untitle takes the records' titles out of outcomes, which a title's function may compute from a field that the program
// doesn't read.
func untitle(outcomes []schema.RecordOutcome) {
	for i := range outcomes {
		outcomes[i].Title = nil
	}
}

// selectedKeys resolves a selection to its records' keys, up to the most that a run takes.
func (c *apiCall) selectedKeys(r *web.Request, action *bind.Action, selected apiSelection) ([]string, error) {
	asked := url.Values{}
	if selected.read != nil {
		asked.Set("read", *selected.read)
	}
	list, asked := c.listFor(asked)
	most := int(list.resource.declaration().schema.Table.MaxSelectableRecords)
	if isQueued(action) {
		most = maxQueuedRecords
	}
	tooMany := invalidAt("selection", fmt.Sprintf("The selection holds more than %d records.", most))
	if !selected.all {
		keys := []string{}
		for _, key := range selected.keys {
			if !slices.Contains(keys, key) {
				keys = append(keys, key)
			}
		}
		if len(keys) > most {
			return nil, tooMany
		}
		return keys, nil
	}
	if requiresVersion(action) {
		return nil, invalidAt("selection", "This action runs on the records whose versions it sends: select them by their keys.")
	}
	// A store's records are selected one at a time, never by a query.
	if c.resource.isStored() {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if selected.search != nil {
		asked.Set("search", *selected.search)
	}
	for name, value := range selected.filters {
		filterParams(asked, "filter["+name+"]", value)
	}
	seen, err := list.resource.tableFor(r)
	if err != nil {
		return nil, err
	}
	query, _, err := list.clientQuery(seen.list, asked)
	if err != nil {
		return nil, under("selection", err)
	}
	keys, fits, err := list.resource.matchingKeys(r, query, selected.except, most)
	if err != nil {
		return nil, err
	}
	if !fits {
		return nil, tooMany
	}

	return keys, nil
}

// A filter's JSON is its query string's: a list as key[], and an object as key[field].
func filterParams(values url.Values, key string, value jsontext.Value) {
	switch value.Kind() {
	case '"':
		var text string
		if json.Unmarshal(value, &text) == nil {
			values.Add(key, text)
		}
	case '0', 't', 'f':
		values.Add(key, string(value))
	case '[':
		var items []jsontext.Value
		if json.Unmarshal(value, &items) == nil {
			for _, item := range items {
				filterParams(values, key+"[]", item)
			}
		}
	case '{':
		var fields map[string]jsontext.Value
		if json.Unmarshal(value, &fields) == nil {
			for name, field := range fields {
				filterParams(values, key+"["+name+"]", field)
			}
		}
	}
}

// versions are the record's own versions of the keys whose If-Match versions are still those that a read gives, which
// the run compares again on each record that it locks. If-Match: * runs whatever their versions.
func (c *apiCall) versions(r *web.Request, keys []string) (map[string]any, error) {
	header := r.Header.Get("If-Match")
	if header == "" {
		return nil, httpapi.PreconditionRequired()
	}
	asked := httpapi.ParseIfMatch(header)
	if asked.Any {
		return nil, nil
	}
	versions := map[string]any{}
	for _, key := range keys {
		sent, ok := asked.VersionOf(key, schema.RecordVersion{})
		if !ok {
			return nil, httpapi.PreconditionRequired()
		}
		record, err := c.resource.find(r, key)
		if web.StatusOf(err) == http.StatusNotFound {
			continue
		}
		if err != nil {
			return nil, err
		}
		current, err := c.resource.formVersion(r, record)
		if err != nil {
			return nil, err
		}
		if current.String() != sent.String() {
			return nil, web.Errorf(http.StatusPreconditionFailed, "The record `%s` changed since its version was read.", key)
		}
		own, err := c.resource.recordVersion(r, record)
		if err != nil {
			return nil, err
		}
		versions[key] = own.String()
	}

	return versions, nil
}

// The 202 of a run that the queue runs, whose state is at its Location.
func (c *apiCall) queued(r *web.Request, batch string) *web.Response {
	location := r.Root() + c.panel.apiRoot(r) + "/runs/" + url.PathEscape(batch)

	return web.JSON(schema.AcceptedRun{Run: location}).
		WithStatus(http.StatusAccepted).
		WithHeader("Location", location).
		WithHeader("Cache-Control", "no-store")
}

// The outcome of each record and the run's data, or null without any.
func ranAnswer(outcomes []schema.RecordOutcome, result *bind.Result) (*web.Response, error) {
	data := jsontext.Value("null")
	if result != nil {
		if result.DataErr != nil {
			return nil, fmt.Errorf("the action's data doesn't encode: %w", result.DataErr)
		}
		if len(result.Data) > 0 {
			data = result.Data
		}
	}
	if outcomes == nil {
		outcomes = []schema.RecordOutcome{}
	}

	return web.JSON(schema.ActionRunResult{Records: outcomes, Data: data}).WithHeader("Cache-Control", "no-store"), nil
}

// apiActionPath is where the action of type action runs under the API, for halogentest: the one resource that opens
// it, or the panel.
func (p *panel) apiActionPath(action reflect.Type) (string, error) {
	var paths []string
	for _, res := range p.resources {
		exposure := res.exposures[bind.InterfaceAPI]
		for _, ref := range slices.Concat(exposure.Actions, exposure.BulkActions) {
			if ref.Type == action {
				paths = append(paths, "/"+res.labels.Slug+"/actions/"+ref.Name)
			}
		}
	}
	if p.ai.api != nil {
		for _, ref := range p.ai.api.Actions {
			if ref.Type == action {
				paths = append(paths, "/actions/"+ref.Name)
			}
		}
	}
	switch len(paths) {
	case 0:
		return "", fmt.Errorf("halogen: no resource's api.Access opens the action %s, nor does the %s panel's API", action, p.id)
	case 1:
		return paths[0], nil
	}

	return "", fmt.Errorf("halogen: the action %s opens to the API in several places (%s): call its path with Request", action, strings.Join(paths, ", "))
}

// apiPanelAction runs an action of the panel or of one of its pages that the API serves, which the credential's
// panel-wide actions scope opens.
func (p *panel) apiPanelAction(r *web.Request, name string) *web.Response {
	if r.Method != http.MethodPost {
		return methodNotAllowed("POST")
	}
	caller := apiCallerOf(r)
	if caller == nil || p.ai.api == nil || !slices.ContainsFunc(p.ai.api.Actions, func(ref bind.ActionRef) bool { return ref.Name == name }) {
		return web.Abort(http.StatusNotFound)
	}
	if !caller.grant.Allows(ai.ScopeActions, "") {
		return p.insufficientScope(r, ai.ResourceScope{Scope: ai.ScopeActions})
	}
	data, err := p.runPanelAction(r, name)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(schema.PanelActionResult{Data: data}).WithHeader("Cache-Control", "no-store")
}

func (p *panel) runPanelAction(r *web.Request, name string) (jsontext.Value, error) {
	// The boot found one place alone for each name that an interface opens.
	action, isOwn := p.ownAction(name)
	throttled, uploads := "panel|"+name, files.Target("")
	if !isOwn {
		var page *schemaPage
		for _, candidate := range p.pages {
			if found, ok := findAction(candidate.boundHeader, name); ok && found.Kind == bind.ActionPage {
				page, action = candidate, found
			}
		}
		if page == nil {
			return nil, web.Errorf(http.StatusNotFound, "Not Found")
		}
		if err := page.allows(r); err != nil {
			return nil, err
		}
		throttled, uploads = page.path()+"|"+name, files.PageActionTarget(page.path(), name)
	}
	if err := refuseProgramRun(action); err != nil {
		return nil, err
	}
	body, err := requestObject(r)
	if err != nil {
		return nil, err
	}
	input, err := inputOf(body)
	if err != nil {
		return nil, err
	}
	pages := &resourcePages{panel: p}
	if err := pages.offers(r, action, nil); err != nil {
		return nil, err
	}
	if err := pages.throttle(r, action.RateLimit, throttled); err != nil {
		return nil, err
	}
	run, err := programRequest(r.Context(), r, http.MethodPost, input, nil)
	if err != nil {
		return nil, err
	}
	prepared, err := action.Prepare(run)
	if err != nil {
		return nil, under("input", err)
	}
	prepared, stored, err := storeActionFiles(run, uploads, action, prepared)
	if err != nil {
		return nil, under("input", err)
	}
	var result *bind.Result
	err = inPanelTransaction(p, run, func(run *web.Request) error {
		// The action may write the stored files before it fails.
		stored.Hold(run)
		result, err = action.Handle(run, nil, prepared)
		return err
	})
	stored.Settle(run, err)
	if err != nil {
		return nil, under("input", err)
	}
	if result == nil || len(result.Data) == 0 {
		return jsontext.Value("null"), nil
	}
	if result.DataErr != nil {
		return nil, fmt.Errorf("the action's data doesn't encode: %w", result.DataErr)
	}

	return result.Data, nil
}

// apiRun answers the state of a queued run that the credential's user started, in the panel and the tenant where it
// started.
func (p *panel) apiRun(r *web.Request, id string) *web.Response {
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		return methodNotAllowed("GET, HEAD")
	}
	state, ok, err := p.findRun(r, id)
	if err != nil {
		return web.Fail(err)
	}
	if !ok {
		return web.Abort(http.StatusNotFound)
	}

	return web.JSON(state).WithHeader("Cache-Control", "no-store")
}

// apiSearch searches the records as the panel's global search does. A resource that keeps fields out of the API is left
// out, since a match in one of them would tell its value.
func (p *panel) apiSearch(r *web.Request) *web.Response {
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		return methodNotAllowed("GET, HEAD")
	}
	caller := apiCallerOf(r)
	if caller == nil || p.ai.api == nil || !p.ai.api.Search {
		return web.Abort(http.StatusNotFound)
	}
	key := "halogen.api-search|" + p.channelPath() + "|user:" + caller.user.AuthIdentifier()
	if _, err := rate.Attempt(r, key, apiSearchLimit); err != nil {
		return web.Fail(err)
	}
	text := strings.TrimSpace(r.URL.Query().Get("search"))
	if chars := []rune(text); len(chars) > 1000 {
		text = strings.TrimSpace(string(chars[:1000]))
	}
	groups := []GlobalSearchGroup{}
	if text == "" {
		return web.JSON(groups).WithHeader("Cache-Control", "no-store")
	}
	var searched []*resource
	for _, resource := range p.searched() {
		if resource.exposures[bind.InterfaceAPI].KeptOut != nil {
			continue
		}
		decided, err := can(r, caller, resource, through(bind.InterfaceAPI, bind.OperationSearch, ""), nil)
		if err != nil {
			return web.Fail(err)
		}
		if decided.kind == allowed {
			searched = append(searched, resource)
		}
	}
	groups, err := p.searchGroups(r, text, searched, nil)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(groups).WithHeader("Cache-Control", "no-store")
}

// apiRelationships links records to a record through the relation manager that the access opens, or unlinks them,
// as the record's edit page binds the manager. The related resource's policy decides on each record.
func (p *panel) apiRelationships(r *web.Request, place apiPlace, key, relation string) *web.Response {
	var unlinks bool
	switch r.Method {
	case http.MethodPost:
	case http.MethodDelete:
		unlinks = true
	default:
		return methodNotAllowed("POST, DELETE")
	}
	answer, err := p.relationships(r, place, key, relation, unlinks)
	if err != nil {
		return web.Fail(err)
	}

	return answer
}

func (p *panel) relationships(r *web.Request, place apiPlace, key, relation string, unlinks bool) (*web.Response, error) {
	caller := apiCallerOf(r)
	if caller == nil {
		return nil, web.Errorf(http.StatusUnauthorized, "Unauthorized")
	}
	resource := place.resource
	if resource.parent() != nil {
		bound, err := resource.nestUnder(r, p.base(r), place.parentKey)
		if err != nil {
			return nil, err
		}
		resource = bound
	}
	if !slices.Contains(resource.exposures[bind.InterfaceAPI].RelationManagers, relation) {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	slug := resource.ownSlug()
	if !caller.grant.Allows(ai.ScopeWrite, slug) {
		return p.insufficientScope(r, caller.grant.Needed(ai.ScopeWrite, slug)), nil
	}
	body, err := requestObject(r)
	if err != nil {
		return nil, err
	}
	keys, _ := keysIn(body["keys"])
	if len(keys) == 0 {
		return nil, invalidAt("keys", "Name the records by their keys.")
	}
	at := r.Clone(r.Context())
	at.SetPathValue("record", key)
	owner := builtRequest(at)
	pg := &resourcePages{panel: p, resource: resource}
	mp, err := pg.bindManagerNamed(owner, relation, recordEdit)
	if err != nil {
		return nil, err
	}
	if unlinks {
		return mp.unlinkAll(owner, keys)
	}
	input, err := inputOf(body)
	if err != nil {
		return nil, err
	}
	if err := mp.linkAll(owner, keys, input); err != nil {
		return nil, err
	}

	return web.NoContent(), nil
}

// linkAll attaches or associates the records, through whichever of the two the manager offers the user, with the join
// row that input fills when the attach has a JoinRowForm.
func (mp *managed) linkAll(r *web.Request, keys []string, input jsontext.Value) error {
	offered, err := mp.header(r)
	if err != nil {
		return err
	}
	var action *bind.Action
	for _, candidate := range bind.Actions(offered) {
		if candidate.Picker != nil && (candidate.Builtin == bind.BuiltinAttach || candidate.Builtin == bind.BuiltinAssociate) {
			action = candidate
			break
		}
	}
	if action == nil {
		return web.Errorf(http.StatusForbidden, "Forbidden")
	}
	joined, err := mp.joinedFrom(r, action, input)
	if err != nil {
		return err
	}
	err = db.Transaction(r, func(ctx context.Context) error {
		tx := r.WithContext(ctx)
		for _, key := range keys {
			if err := mp.link(tx, action, key, joined); err != nil {
				return err
			}
		}
		return nil
	})
	if invalid, ok := errors.AsType[*web.InputError](err); ok {
		for i := range invalid.Fields {
			if invalid.Fields[i].Field == linkedField {
				invalid.Fields[i].Field = "keys"
			}
		}
	}

	return err
}

// joinedFrom validates input as the attach modal's join row, and refuses any member where the link writes no join row.
func (mp *managed) joinedFrom(r *web.Request, action *bind.Action, input jsontext.Value) (db.Values, error) {
	if action.Builtin != bind.BuiltinAttach || mp.manager.joinForm == nil {
		var members map[string]jsontext.Value
		if json.Unmarshal(input, &members) == nil && len(members) > 0 {
			var invalid validation.Errors
			for _, name := range slices.Sorted(maps.Keys(members)) {
				invalid.Add("input."+name, fmt.Sprintf("`%s` isn't a field that this write takes.", name))
			}
			return nil, &web.InputError{Fields: invalid}
		}
		return nil, nil
	}
	run, err := programRequest(r.Context(), r, http.MethodPost, input, nil)
	if err != nil {
		return nil, err
	}
	joined, err := mp.manager.joinValues(run)

	return joined, under("input", err)
}

// unlinkAll detaches or dissociates each record as a bulk run does, rejecting alone one that the user may not unlink.
func (mp *managed) unlinkAll(r *web.Request, keys []string) (*web.Response, error) {
	var action *bind.Action
	for _, place := range []actionPlace{placeToolbar, placeRecord} {
		for _, candidate := range bind.Actions(mp.placed(place)) {
			if action == nil && (candidate.Builtin == bind.BuiltinDetach || candidate.Builtin == bind.BuiltinDissociate) {
				action = candidate
			}
		}
	}
	if action == nil {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}
	ctx, tell := gather(context.WithValue(r.Context(), batchKey{}, str.ULID()))
	defer tell()
	outcomes := mp.runEach(r.WithContext(ctx), newTrace(mp.resource, action.Schema.Name), action, keys, nil, nil)
	// The related records' titles are their own resource's, which may keep them from the API.
	untitle(outcomes)

	return ranAnswer(outcomes, nil)
}
