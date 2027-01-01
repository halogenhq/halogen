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
	"halogenhq.dev/halogen/internal/etag"
	"halogenhq.dev/halogen/internal/httpapi"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// A program's search counts against a budget of its own, by its user, beside the API's.
var apiSearchLimit = rate.PerMinute(60)

// requestObject reads a program's body as a JSON object, and an empty body as an empty one.
func requestObject(r *web.Request) (map[string]jsontext.Value, error) {
	body, err := requestJSON(r)
	if err != nil {
		return nil, err
	}
	var object map[string]jsontext.Value
	if json.Unmarshal(body, &object) != nil || object == nil {
		return nil, refusedInput("", "The body must be a JSON object.")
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
		return nil, refusedInput("input", "The input must be an object.")
	}

	return input, nil
}

// apiActions runs an action of the resource that its access opens, as the resource's pages run it.
func (p *panel) apiActions(r *web.Request, place apiPlace, name string) *web.Response {
	if r.Method != http.MethodPost {
		return methodNotAllowed("POST")
	}
	kind := bind.OperationAction
	bulk := slices.ContainsFunc(place.resource.resolved.exposures[bind.InterfaceAPI].BulkActions, func(ref bind.ActionRef) bool { return ref.Name == name })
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
	if sent := body["selection"]; bulk && (len(sent) == 0 || sent.Kind() == 'n') {
		return nil, refusedInput("selection", "This action runs on a selection of records: send their `keys`, or `all`.")
	}
	if !bulk && (selected.all || len(selected.keys) > 0) {
		if action, err := c.action(name, runsOnResource); err == nil {
			if err := c.pages().offers(r, action, nil); err != nil {
				return nil, err
			}
			return nil, refusedInput("selection", "This action runs on no record: name none.")
		}
	}
	run, err := runOn(bulk, selected)
	if err != nil {
		return nil, err
	}
	action, err := c.action(name, run.target)
	if err != nil {
		if other, ok := c.pages().recordAction(name); ok && other.Kind == bind.ActionRecord && run.target == runsOnResource {
			return nil, refusedInput("selection.keys", "This action runs on a record: name its key.")
		}
		return nil, err
	}
	run.versions = ifMatched(r)
	ready, err := c.ready(r, action, run, input)
	var ran ranAction
	if err == nil {
		ran, err = ready.run()
	}
	if _, ok := errors.AsType[*missingVersions](err); ok {
		return nil, httpapi.PreconditionRequired()
	}
	if changed, ok := errors.AsType[*changedVersion](err); ok {
		if run.target == runsOnRecord {
			return c.stale(r, run.key), nil
		}
		return nil, web.Errorf(http.StatusPreconditionFailed, "%s", changed.Error())
	}
	if err != nil {
		return nil, err
	}
	if ran.batch != "" {
		return c.queued(r, ran.batch), nil
	}

	return ranAnswer(ran), nil
}

// If-Match: * runs on the records whatever their versions.
func ifMatched(r *web.Request) sentVersions {
	header := r.Header.Get("If-Match")
	asked := etag.ParseIfMatch(header)

	return sentVersions{sent: header != "", any: asked.Any, of: func(key string) (string, bool) {
		version, ok := asked.VersionOf(key, schema.StoredVersion{})
		return version.String(), ok
	}}
}

func ranAnswer(ran ranAction) *web.Response {
	return web.JSON(schema.ActionRunResult{Records: ran.outcomes, Data: ran.data}).WithHeader("Cache-Control", "no-store")
}

// The 202 of a run that the queue runs, whose state is at its Location.
func (c *apiCall) queued(r *web.Request, batch string) *web.Response {
	location := r.Root() + c.panel.apiRoot(r) + "/runs/" + url.PathEscape(batch)

	return web.JSON(schema.AcceptedRun{Run: location}).
		WithStatus(http.StatusAccepted).
		WithHeader("Location", location).
		WithHeader("Cache-Control", "no-store")
}

// apiActionPath is where the action of type action runs under the API, for halogentest: the one resource that opens
// it, or the panel.
func (p *panel) apiActionPath(action reflect.Type) (string, error) {
	var paths []string
	for _, res := range p.resources {
		exposure := res.resolved.exposures[bind.InterfaceAPI]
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
	opened, ok := p.panelRun(name)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	if err := opened.subscribed(r); err != nil {
		return web.Fail(err)
	}
	body, err := requestObject(r)
	if err != nil {
		return web.Fail(err)
	}
	input, err := inputOf(body)
	if err != nil {
		return web.Fail(err)
	}
	ready, err := opened.ready(r, input, false)
	if err != nil {
		return web.Fail(err)
	}
	ran, err := ready.run()
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(schema.PanelActionResult{Data: ran.data}).WithHeader("Cache-Control", "no-store")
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
	text := bind.AskedText(r.URL.Query().Get("search"))
	if chars := []rune(text); len(chars) > 1000 {
		text = strings.TrimSpace(string(chars[:1000]))
	}
	groups := []GlobalSearchGroup{}
	if text == "" {
		return web.JSON(groups).WithHeader("Cache-Control", "no-store")
	}
	var searched []*resource
	for _, resource := range p.searched() {
		if resource.resolved.exposures[bind.InterfaceAPI].KeptOut != nil {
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
	if !slices.Contains(resource.resolved.exposures[bind.InterfaceAPI].RelationManagers, relation) {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	slug := resource.ownSlug()
	if !caller.grant.Allows(ai.ScopeWrite, slug) {
		return p.insufficientScope(r, caller.grant.Needed(ai.ScopeWrite, slug)), nil
	}
	if err := p.refusesUnsubscribed(r, resource, bind.Operation{Kind: bind.OperationRelationship, Action: relation}); err != nil {
		return nil, err
	}
	body, err := requestObject(r)
	if err != nil {
		return nil, err
	}
	keys, _ := keysIn(body["keys"])
	if len(keys) == 0 {
		return nil, refusedInput("keys", "Name the records by their keys.")
	}
	r.SetPathValue("record", key)
	pg := &resourcePages{panel: p, resource: resource}
	mp, err := pg.bindManagerNamed(r, relation, recordEdit)
	if err != nil {
		return nil, err
	}
	if unlinks {
		action, err := mp.unlinker(r)
		if err != nil {
			return nil, err
		}
		ctx, tell := gather(r.Context())
		defer tell()
		outcomes := mp.unlinkEach(r.WithContext(ctx), action, keys)
		// The related records' titles are their own resource's, which may keep them from the API.
		untitle(outcomes)
		return ranAnswer(ranAction{outcomes: outcomes, data: jsontext.Value("null")}), nil
	}
	action, err := mp.linker(r, "")
	if err != nil {
		return nil, err
	}
	input, err := inputOf(body)
	if err != nil {
		return nil, err
	}
	joined, err := mp.joinedFrom(r, action, input)
	if err != nil {
		return nil, err
	}
	if err := mp.linkAll(r, action, keys, joined); err != nil {
		return nil, err
	}

	return web.NoContent(), nil
}

// linker is the attach or the associate named name, or either when name is "", that the manager's header offers the
// user, who may link records through none other.
func (mp *managed) linker(r *web.Request, name string) (*bind.Action, error) {
	offered, err := mp.header(r)
	if err != nil {
		return nil, err
	}
	for _, candidate := range bind.Actions(offered) {
		links := candidate.Builtin == bind.BuiltinAttach || candidate.Builtin == bind.BuiltinAssociate
		if candidate.Picker != nil && links && (name == "" || candidate.Schema.Name == name) {
			return candidate, mp.authorizeKey(r, candidate.Builtin)
		}
	}

	return nil, web.Errorf(http.StatusForbidden, "Forbidden")
}

// linkAll attaches or associates the records through action in one transaction, with the join row's values.
func (mp *managed) linkAll(r *web.Request, action *bind.Action, keys []string, joined db.Values) error {
	err := db.Transaction(r, func(ctx context.Context) error {
		tx := r.WithContext(ctx)
		for _, key := range keys {
			if err := mp.link(tx, action, key, joined); err != nil {
				return err
			}
		}
		return mp.tellLinks(tx, keys, nil)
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
func (mp *managed) joinedFrom(ctx context.Context, action *bind.Action, input jsontext.Value) (db.Values, error) {
	values, err := validate.Members(input)
	if err != nil {
		return nil, err
	}
	if action.Builtin != bind.BuiltinAttach || mp.manager.joinForm == nil {
		if len(values) > 0 {
			var invalid validation.Errors
			for _, name := range slices.Sorted(maps.Keys(values)) {
				invalid.Add("input."+name, fmt.Sprintf("`%s` isn't a field that this write takes.%s", name, offered("fields", nil)))
			}
			return nil, &web.InputError{Fields: invalid}
		}
		return nil, nil
	}
	joined, err := mp.manager.joinValues(ctx, values)

	return joined, under("input", err)
}

// unlinker is the detach or the dissociate that the manager's toolbar runs on a selection, or else that its rows run on
// one record at a time.
func (mp *managed) unlinker(ctx context.Context) (*bind.Action, error) {
	for _, place := range []actionPlace{placeToolbar, placeRecord} {
		for _, candidate := range bind.Actions(mp.placed(place)) {
			if candidate.Builtin == bind.BuiltinDetach || candidate.Builtin == bind.BuiltinDissociate {
				return candidate, mp.authorizeKey(ctx, candidate.Builtin)
			}
		}
	}

	return nil, web.Errorf(http.StatusForbidden, "Forbidden")
}

// unlinkEach detaches or dissociates each record through action as a bulk run does, rejecting alone one that the user
// may not unlink.
func (mp *managed) unlinkEach(r *web.Request, action *bind.Action, keys []string) []schema.RecordOutcome {
	return mp.runEach(r, newTrace(mp.resource, action.Schema.Name), actionRun{action: action, batch: str.ULID()}, keys)
}
