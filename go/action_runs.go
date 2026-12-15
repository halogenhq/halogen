package halogen

import (
	"bytes"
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
	"strconv"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// recordLocks is a resource whose runs read a record again, locked, to
// compare its version with the one the page showed.
type recordLocks interface {
	// recordVersion returns record's version, as its edit page shows it.
	recordVersion(ctx context.Context, record any) (schema.RecordVersion, error)
	// lockRecord reads record again within the resource's scope, locked
	// for update in ctx's transaction.
	lockRecord(ctx context.Context, record any) (any, error)
	// matchingKeys returns the route keys of the records that query
	// matches but except, in key order, and false when they are more than
	// most.
	matchingKeys(ctx context.Context, query schema.TableQuery, except []string, most int) ([]string, bool, error)
}

func (r *Resource[M, U]) recordVersion(_ context.Context, record any) (schema.RecordVersion, error) {
	attributes, err := r.editAttributes(record.(*M))
	if err != nil {
		return schema.RecordVersion{}, err
	}

	return r.versionOf(record.(*M), attributes)
}

func (r *Resource[M, U]) lockRecord(ctx context.Context, record any) (any, error) {
	if r.records != nil {
		// A store's record has no row to lock: its store reads it again.
		key, err := r.routeKeyOf(record)
		if err != nil {
			return nil, err
		}
		return r.find(ctx, key)
	}
	key, err := model.RouteKey(record, r.keyColumn)
	if err != nil {
		return nil, err
	}
	current, err := r.includingTrash(ctx).Where(r.keyColumn, "=", key).LockForUpdate().First(ctx)
	if err != nil {
		return nil, err
	}

	return &current, r.loadLinks(ctx, &current)
}

func (r *Resource[M, U]) matchingKeys(ctx context.Context, query schema.TableQuery, except []string, most int) ([]string, bool, error) {
	builder, err := r.matching(ctx, query)
	if err != nil {
		return nil, false, err
	}
	// One record more than most past those that except can hold tells
	// whether the selection fits.
	records, err := builder.OrderBy(r.keyColumn).Limit(most + len(except) + 1).Get(ctx)
	if err != nil {
		return nil, false, err
	}
	keys := []string{}
	for i := range records {
		key, err := r.routeKeyOf(&records[i])
		if err != nil {
			return nil, false, err
		}
		if !slices.Contains(except, key) {
			keys = append(keys, key)
		}
	}

	return keys, len(keys) <= most, nil
}

// placed returns the resource's actions in place, or the defaults of a
// resource that declares none of its own.
func (pg *resourcePages[U]) placed(place actionPlace) []bind.ActionItem {
	placed := defaultActions()[place]
	if lists, ok := pg.resource.(actionLists); ok {
		placed = lists.boundActions(place)
	}
	if added := pg.panel.addedTo(pg.resource); added != nil && pg.manager == nil {
		placed = slices.Concat(placed, added.actions[place])
	}

	return placed
}

// recordAction returns the action named name that a record offers on the
// list's rows or in a record page's header.
func (pg *resourcePages[U]) recordAction(name string) (*bind.Action, bool) {
	for _, place := range []actionPlace{placeRecord, placeEditHeader, placeViewHeader} {
		if action, ok := findAction(pg.placed(place), name); ok && action.Kind != bind.ActionPage {
			return action, true
		}
	}

	if pg.resource != nil && pg.resource.hasSoftDeletes() && name == "restore" {
		return bind.NewBuiltinAction(bind.BuiltinRestore, bind.ActionRecord), true
	}
	return nil, false
}

// recordLessAction returns the action named name that runs on no record, in
// a page's header or the table's toolbar.
func (pg *resourcePages[U]) recordLessAction(name string) (*bind.Action, bool) {
	for _, place := range []actionPlace{placeIndexHeader, placeCreateHeader, placeEditHeader, placeViewHeader, placeToolbar} {
		// Export and Import open their dialogs, which post to their own routes.
		if action, ok := findAction(pg.placed(place), name); ok && action.Kind == bind.ActionPage && action.Builtin != bind.BuiltinExport && action.Builtin != bind.BuiltinImport {
			return action, true
		}
	}

	return nil, false
}

// recordLessStates returns what each action of places that runs on no
// record is for the user, by name.
func (pg *resourcePages[U]) recordLessStates(r *web.Request, places ...actionPlace) (map[string]schema.RecordActionState, error) {
	states := map[string]schema.RecordActionState{}
	for _, place := range places {
		for _, action := range bind.Actions(pg.placed(place)) {
			if action.Kind != bind.ActionPage && (action.Kind != bind.ActionURL || action.Schema.ResourceAction == nil) {
				continue
			}
			state, err := pg.actionState(r, action, nil)
			if err != nil {
				return nil, err
			}
			if state != nil {
				states[action.Schema.Name] = *state
			}
		}
	}

	return states, nil
}

// authorizeAction checks whether the user may run action on record: a
// built-in by the resource's policy, any other by its own Authorize. In a
// relation manager, Detach and Dissociate need the related policy's Update,
// as any other action does beside its own Authorize, since each changes the
// record.
func (pg *resourcePages[U]) authorizeAction(r *web.Request, action *bind.Action, record any) error {
	if action.Builtin == bind.BuiltinReplicate {
		if _, ok := pg.resource.(replicates); !ok {
			return auth.DenyAsNotFound()
		}
		return pg.resource.authorizeCreate(r)
	}
	// A page's action runs through pages of no resource.
	if pg.resource != nil {
		switch action.Builtin {
		case bind.BuiltinRestore:
			return pg.resource.authorizeRestore(r, record)
		case bind.BuiltinForceDelete:
			return pg.resource.authorizeForceDelete(r, record)
		case bind.BuiltinDelete:
			if pg.resource.isTrashed(record) {
				return auth.Allow(false)
			}
		}
	}
	ability := map[bind.Builtin]schema.RecordAbility{
		bind.BuiltinView:       schema.RecordAbilityView,
		bind.BuiltinEdit:       schema.RecordAbilityUpdate,
		bind.BuiltinDelete:     schema.RecordAbilityDelete,
		bind.BuiltinDetach:     schema.RecordAbilityUpdate,
		bind.BuiltinDissociate: schema.RecordAbilityUpdate,
	}[action.Builtin]
	switch {
	case ability == "" && action.Authorize != nil:
		if err := action.Authorize(r, record); err != nil || pg.manager == nil {
			return err
		}
		return pg.resource.authorize(r, schema.RecordAbilityUpdate, record)
	case ability == "":
		return nil
	case pg.resource == nil:
		return auth.DenyAsNotFound()
	}

	return pg.resource.authorize(r, ability, record)
}

// actionState returns what action is on record for the user, as the page
// receives it, or nil when the record hides it, with its trigger's style on
// record and the badge that it reads for the user.
func (pg *resourcePages[U]) actionState(r *web.Request, action *bind.Action, record any) (*schema.RecordActionState, error) {
	state, err := pg.triggerState(r, action, record)
	if state == nil || err != nil {
		return state, err
	}
	if action.Style != nil && record != nil {
		style := action.Style(r, record)
		state.Label, state.Icon, state.Color, state.Badge = style.Label, style.Icon, style.Color, style.Badge
	}
	if action.CountBadge != nil {
		if state.Badge, err = action.CountBadge(r); err != nil {
			return nil, err
		}
	}

	return state, nil
}

// triggerState returns whether action shows on record for the user, and
// how: hidden when its VisibleFunc says so, or when the policy denies it,
// unless the action shows the denial's message, or its
// AuthorizationMessage, as a tooltip or a toast; disabled when its
// DisabledFunc says so. A URL action shows where it leads, and is hidden on
// a record whose URL isn't one that the panel opens.
func (pg *resourcePages[U]) triggerState(r *web.Request, action *bind.Action, record any) (*schema.RecordActionState, error) {
	if pg.panel.accounts.IsGuestRead(r) {
		return nil, nil
	}
	if action.Visible != nil && !action.Visible(r, record) {
		return nil, nil
	}
	if action.Kind == bind.ActionURL {
		if action.Authorize != nil {
			if allowed, err := isAllowed(action.Authorize(r, record)); !allowed || err != nil {
				return nil, err
			}
		}
		location, err := action.URL(r, record)
		if err != nil || location == "" || !safeurl.IsSafe(location) {
			return nil, err
		}
		return &schema.RecordActionState{URL: &location}, nil
	}
	denial, err := denialOf(pg.authorizeAction(r, action, record))
	if err != nil {
		return nil, err
	}
	if denial != nil {
		message, ok := denialMessage(denial)
		if !ok && action.DeniedMessage != "" && denial.Status == http.StatusForbidden {
			message, ok = action.Text(r.Context(), "deniedMessage", action.DeniedMessage), true
		}
		switch {
		case ok && action.Denied == bind.DeniedTooltip:
			return &schema.RecordActionState{Disabled: new(true), Tooltip: &message}, nil
		case ok && action.Denied == bind.DeniedNotification:
			return &schema.RecordActionState{AuthorizationNotification: &message}, nil
		}
		return nil, nil
	}
	if action.Disabled != nil && action.Disabled(r, record) {
		return &schema.RecordActionState{Disabled: new(true)}, nil
	}
	state := &schema.RecordActionState{}
	// A relation manager's Edit and View open its modals, at no page's URL.
	if pg.manager == nil && (action.Builtin == bind.BuiltinView || action.Builtin == bind.BuiltinEdit) {
		location, err := pg.recordURL(r, action.Builtin, record)
		if err != nil {
			return nil, err
		}
		state.URL = &location
	}

	return state, nil
}

// actionStates returns what each action of items is on record, by name,
// with the record's version for the actions that require it.
func (pg *resourcePages[U]) actionStates(r *web.Request, items []bind.ActionItem, record any) (map[string]schema.RecordActionState, error) {
	states := map[string]schema.RecordActionState{}
	for _, action := range bind.Actions(items) {
		state, err := pg.actionState(r, action, record)
		if err != nil {
			return nil, err
		}
		if state == nil {
			continue
		}
		if requiresVersion(action) {
			if locks, ok := pg.resource.(recordLocks); ok {
				version, err := locks.recordVersion(r, record)
				if err != nil {
					return nil, err
				}
				state.Version = &version
			}
		}
		if action.Optimistic != nil && (state.Disabled == nil || !*state.Disabled) {
			if state.Optimistic, err = action.Optimistic(r, record); err != nil {
				return nil, err
			}
		}
		states[action.Schema.Name] = *state
	}

	return states, nil
}

// bulkNames returns the toolbar's actions that record allows: those that it
// shows enabled, whose policy allows them.
func (pg *resourcePages[U]) bulkNames(r *web.Request, record any) ([]string, error) {
	names := []string{}
	for _, action := range bind.Actions(pg.placed(placeToolbar)) {
		if action.Kind != bind.ActionBulk {
			continue
		}
		allowed, err := pg.allows(r, action, record)
		if err != nil {
			return nil, err
		}
		if allowed {
			names = append(names, action.Schema.Name)
		}
	}

	return names, nil
}

// allows reports whether the user may run action on record: it shows there,
// enabled, and its policy allows it.
func (pg *resourcePages[U]) allows(r *web.Request, action *bind.Action, record any) (bool, error) {
	if (action.Visible != nil && !action.Visible(r, record)) || (action.Disabled != nil && action.Disabled(r, record)) {
		return false, nil
	}

	return isAllowed(pg.authorizeAction(r, action, record))
}

// recordURL returns the path of record's View page, or its edit page for
// the built-in Edit.
func (pg *resourcePages[U]) recordURL(r *web.Request, builtin bind.Builtin, record any) (string, error) {
	key, err := pg.resource.routeKeyOf(record)
	if err != nil {
		return "", err
	}
	verb := "show"
	if builtin == bind.BuiltinEdit {
		verb = "edit"
	}

	location, err := pageURL(r, pg.resource, verb, key)
	if err != nil {
		return "", err
	}
	// The page names a page of the panel by its path, as the navigation does.
	parsed, err := url.Parse(location)
	if err != nil {
		return "", err
	}

	return parsed.RequestURI(), nil
}

// action runs a record's action, POST {record}/actions/{action}, with the
// modal's input as the body: the built-in Delete deletes the record and goes
// to the list, the built-in Edit and View go to its pages, and any other
// action runs in a transaction, then shows its toast and goes where it
// leads, or back. A precognitive run validates the modal's input and runs
// nothing. An action that requires the record's version reads the
// version that the page showed from the query string's version, and a
// record that changed since is a 409, which shows as a danger toast. An
// action that the record doesn't offer the user is a 403, an unknown action
// or record a 404, invalid input a 422 and a run over the action's rate
// limit a 429 with a toast that tells when to try again. Any other error of
// the action's own that the user caused shows as a danger toast. A queued
// action runs on the queue, as queue says.
func (pg *resourcePages[U]) action(r *web.Request) *web.Response {
	action, ok := pg.recordAction(r.PathValue("action"))
	if !ok || action.Kind == bind.ActionURL {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	if err := pg.refuseReadOnly(r, action.Schema.Name, runRecord); err != nil {
		return web.Fail(err)
	}
	key := r.PathValue("record")
	trace := newTrace(pg.resource, action.Schema.Name)
	record, err := pg.find(r, trace)
	if err != nil {
		return web.Fail(err)
	}
	if err := trace.authorize(r, func(r *web.Request) error { return pg.offers(r, action, record) }); err != nil {
		return web.Fail(err)
	}
	if _, ok := precognitionOf(r); ok {
		_, err := pg.prepare(r, action)
		return prepared(r, err)
	}
	switch action.Builtin {
	case bind.BuiltinView, bind.BuiltinEdit:
		location, err := pg.recordURL(r, action.Builtin, record)
		if err != nil {
			return web.Fail(err)
		}
		return web.Redirect(location)
	case bind.BuiltinRestore, bind.BuiltinForceDelete:
		return pg.recoverRecord(r, action, record)
	case bind.BuiltinDelete:
		return pg.delete(replacingWrite(r, action.Delete), trace, record)
	case bind.BuiltinReplicate:
		return pg.replicate(r, trace, action, record)
	}
	input, err := pg.prepare(r, action)
	if err != nil {
		return web.Fail(err)
	}
	if isQueued(action) {
		if err := pg.throttle(r, action.RateLimit, pg.resource.Labels().Slug+"|"+action.Schema.Name+"|"+key); err != nil {
			return web.Fail(err)
		}
		return pg.queue(r, action, queuedRecord, []string{key}, nil)
	}
	if action.Downloads {
		return pg.pendDownload(r, action, key)
	}
	r = pg.collectUndo(r, action)
	running, span := trace.start(r, "write")
	result, failed := pg.run(running, action, key, record, input)
	span.End()
	if failed != nil {
		return failed
	}

	return pg.respondWithUndo(r, action, result, key)
}

// run runs action on record with input, once the user may: it counts the
// run against the action's rate limit, stores the modal's uploads and runs
// the action in a transaction, or for an action that requires the
// version on the record read again and locked in one. A download's run
// holds no transaction, since its file streams once the run has returned,
// and checks the version in one of its own. It returns the response of a
// run that failed.
func (pg *resourcePages[U]) run(r *web.Request, action *bind.Action, key string, record, input any) (*bind.Result, *web.Response) {
	slug := pg.resource.Labels().Slug
	if err := pg.throttle(r, action.RateLimit, slug+"|"+action.Schema.Name+"|"+key); err != nil {
		return nil, web.Fail(err)
	}
	input, stored, err := pg.storeModalFiles(r, action, input)
	if err != nil {
		return nil, web.Fail(err)
	}
	var result *bind.Result
	handle := func(r *web.Request, current any) error {
		// The action may write the stored files before it fails.
		stored.Hold(r)
		var err error
		before := snapshotOf(pg.resource, current)
		if result, err = action.Handle(r, current, input); err != nil {
			return err
		}
		return before.dispatch(r, current, slug, key, action.Schema.Name, "")
	}
	if action.Downloads {
		current := record
		if requiresVersion(action) {
			err = upload.InWriteTransaction(r, func(ctx context.Context) error {
				var err error
				current, err = pg.current(r.WithContext(ctx), action, record, r.URL.Query())
				return err
			})
		}
		if err == nil {
			err = handle(r, current)
		}
	} else {
		err = pg.runTransaction(r, pg.lockForRun(action), func(r *web.Request) error {
			current, err := pg.current(r, action, record, r.URL.Query())
			if err != nil {
				return err
			}
			return handle(r, current)
		})
	}
	if err = stored.Settle(r, err); err != nil {
		return nil, pg.actionFailed(r, err)
	}

	return result, nil
}

// pendingDownload is a download action's run that a user checked and
// hasn't downloaded yet, which its one-time link names.
type pendingDownload struct {
	Owner    string         `json:"owner"`
	Resource string         `json:"resource"`
	Key      string         `json:"key"`
	Action   string         `json:"action"`
	Input    jsontext.Value `json:"input"`
	Version  string         `json:"version,omitzero"`
}

// downloadLifetime is how long a download action's link works.
const downloadLifetime = 5 * time.Minute

func downloadKey(token string) string {
	return "halogen.actions.download:" + token
}

// claimOnce claims the one-time link whose pending entry is key, kept for
// lifetime, or fails with a 404 when a visit claimed it before: the cache
// adds the claim atomically, so of visits at the same time only one goes on.
func claimOnce(ctx context.Context, key string, lifetime time.Duration) error {
	claimed, err := cache.Add(ctx, key+":claimed", true, lifetime)
	switch {
	case err != nil:
		return err
	case !claimed:
		return web.Errorf(http.StatusNotFound, "Not Found")
	}

	return cache.Forget(ctx, key)
}

// pendDownload answers a download action's run, whose input is valid, with
// a full page load of a one-time link for the user, where the action runs
// and streams its file while the page stays.
func (pg *resourcePages[U]) pendDownload(r *web.Request, action *bind.Action, key string) *web.Response {
	body, err := r.JSON[map[string]jsontext.Value]()
	if err != nil {
		return web.Fail(err)
	}
	input, err := json.Marshal(body)
	if err != nil {
		return web.Fail(err)
	}
	token := str.Random(40)
	slug := pg.resource.Labels().Slug
	pending := pendingDownload{Owner: auth.ID(r), Resource: slug, Key: key, Action: action.Schema.Name, Input: input, Version: r.URL.Query().Get("version")}
	if err := cache.Put(r, downloadKey(token), pending, downloadLifetime); err != nil {
		return web.Fail(err)
	}
	location, err := urls.TemporarySignedRoute(r, pg.routeName("action-downloads"), downloadLifetime, pg.routeParams(r, "record", key, "downloads", "action-downloads", "token", token)...)
	if err != nil {
		return web.Fail(err)
	}

	return inertia.Location(location)
}

// actionDownload runs a download action that action checked, and streams
// its file: GET {record}/action-downloads/{token}, behind a valid
// signature. The link works once, for the user who ran the action: a
// second visit, another user's or one through another resource's or
// record's URL is a 404. The
// record is read again, and the action authorized, throttled and run as
// action runs one, before the first byte. An action that answers without
// a file is a 500.
func (pg *resourcePages[U]) actionDownload(r *web.Request) *web.Response {
	if !r.HasValidSignature() {
		return web.Abort(http.StatusForbidden)
	}
	key := downloadKey(r.PathValue("token"))
	pending, ok, err := cache.Get[pendingDownload](r, key)
	switch {
	case err != nil:
		return web.Fail(err)
	case !ok || pending.Owner != auth.ID(r) || pending.Resource != pg.resource.Labels().Slug || pending.Key != r.PathValue("record"):
		return web.Abort(http.StatusNotFound)
	}
	if err := claimOnce(r, key, downloadLifetime); err != nil {
		return web.Fail(err)
	}
	action, ok := pg.recordAction(pending.Action)
	if !ok || !action.Downloads {
		return web.Abort(http.StatusNotFound)
	}
	record, err := pg.resource.find(r, pending.Key)
	if err != nil {
		return web.Fail(err)
	}
	if err := pg.offers(r, action, record); err != nil {
		return web.Fail(err)
	}
	target := "/"
	if pending.Version != "" {
		target += "?" + url.Values{"version": {pending.Version}}.Encode()
	}
	request, err := http.NewRequestWithContext(r.Context(), http.MethodPost, target, bytes.NewReader(pending.Input))
	if err != nil {
		return web.Fail(err)
	}
	request.Header.Set("Content-Type", "application/json")
	run := builtRequest(request)
	input, err := pg.prepare(run, action)
	if err != nil {
		return web.Fail(err)
	}
	result, failed := pg.run(run, action, pending.Key, record, input)
	switch {
	case failed != nil:
		return failed
	case result == nil || result.Download == nil:
		return web.Fail(errors.New("a download action answered without a file: return action.Download"))
	}

	return result.Download
}

// resourceAction runs an action that runs on no record, POST
// actions/{action}, with the modal's input as the body, under the action's
// Authorize, then shows its toast and goes where it leads, or back. The
// list's header, the create page's, the toolbar's and the record pages'
// actions that run on no record run here. No transaction holds the run,
// whose action opens its own when its writes need one. A precognitive run
// validates the modal's input and runs nothing. An action that the resource
// offers nowhere is a 404, one that the page doesn't offer the user a 403,
// invalid input a 422 and a run over the action's rate limit a 429; any
// other error of the action's own that the user caused shows as a danger
// toast.
func (pg *resourcePages[U]) resourceAction(r *web.Request) *web.Response {
	action, ok := pg.recordLessAction(r.PathValue("action"))
	if !ok {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	if err := pg.refuseReadOnly(r, action.Schema.Name, runNoRecord); err != nil {
		return web.Fail(err)
	}
	if err := pg.offers(r, action, nil); err != nil {
		return web.Fail(err)
	}
	if _, ok := precognitionOf(r); ok {
		_, err := pg.prepare(r, action)
		return prepared(r, err)
	}
	if err := pg.throttle(r, action.RateLimit, pg.resource.Labels().Slug+"|"+action.Schema.Name); err != nil {
		return web.Fail(err)
	}
	input, err := pg.prepare(r, action)
	if err != nil {
		return web.Fail(err)
	}
	input, stored, err := pg.storeModalFiles(r, action, input)
	if err != nil {
		return web.Fail(err)
	}
	// The action may write the stored files before it fails.
	stored.Hold(r)
	result, err := action.Handle(r, nil, input)
	if err = stored.Settle(r, err); err != nil {
		return pg.actionFailed(r, err)
	}

	return pg.panel.respond(r, result)
}

// delete deletes record, which the built-in Delete runs, and goes to the
// list with a toast that says so.
func (pg *resourcePages[U]) delete(r *web.Request, trace trace, record any) *web.Response {
	var writes anyResource
	err := trace.authorize(r, func(r *web.Request) (err error) {
		writes, err = pg.writes(r, record, schema.RecordAbilityDelete)
		return err
	})
	if err != nil {
		return web.Fail(err)
	}
	err = trace.write(r, func(r *web.Request) error {
		return pg.deleteLocked(r, writes, record)
	})
	if err != nil {
		return web.Fail(err)
	}
	if err := pg.deletedToast(r, r.PathValue("record")); err != nil {
		return web.Fail(err)
	}

	return pg.redirect(r, "index", "")
}

// withEditWrite returns r with the write that the rows' Edit puts in place
// of the model's update, which a simple resource's or a relation manager's
// edit modal saves through.
func (pg *resourcePages[U]) withEditWrite(r *web.Request) *web.Request {
	for _, action := range bind.Actions(pg.placed(placeRecord)) {
		if action.Builtin == bind.BuiltinEdit && action.Save != nil {
			return replacingWrite(r, action.Save)
		}
	}

	return r
}

// offers checks that record offers action to the user: a 403 for one that
// it hides or disables, with the policy's denial when that is why.
func (pg *resourcePages[U]) offers(r *web.Request, action *bind.Action, record any) error {
	if (action.Visible != nil && !action.Visible(r, record)) || (action.Disabled != nil && action.Disabled(r, record)) {
		return web.Errorf(http.StatusForbidden, "Forbidden")
	}

	_, precognitive := precognitionOf(r)
	return pg.panel.accounts.CheckAction(r, action.Schema, pg.authorizeAction(r, action, record), precognitive)
}

// runTransaction runs run in a database transaction, which a run that
// compares the record's version needs for its lock, or else as the panel
// runs its writes.
func (pg *resourcePages[U]) runTransaction(r *web.Request, locks bool, run func(r *web.Request) error) error {
	// A store's record has no row to lock.
	if !locks || pg.resource != nil && pg.resource.isStored() {
		return pg.transaction(r, run)
	}

	return upload.InWriteTransaction(r, func(ctx context.Context) error { return run(r.WithContext(ctx)) })
}

// current returns the record that a run of action runs on: record, or for
// an action that requires the version that query sends, the record read
// again and locked, once it is still the version the page showed and still
// offers the action. A record that changed since is a 409.
func (pg *resourcePages[U]) current(ctx *web.Request, action *bind.Action, record any, query url.Values) (any, error) {
	locks, ok := pg.resource.(recordLocks)
	if !ok || !action.Undoable && (!requiresVersion(action) || !query.Has("version")) {
		return record, nil
	}
	current, err := locks.lockRecord(ctx, record)
	if err != nil {
		return nil, err
	}
	if !requiresVersion(action) || !query.Has("version") {
		return current, pg.offers(ctx, action, current)
	}
	version, err := locks.recordVersion(ctx, current)
	if err != nil {
		return nil, err
	}
	if version.String() != query.Get("version") {
		label := pg.resource.Labels().In(ctx).ModelLabel
		return nil, web.Errorf(http.StatusConflict, "%s", pg.panel.trans(ctx, "actions.changed_since_opened", map[string]string{"label": label}))
	}

	return current, pg.offers(ctx, action, current)
}

// actionFailed answers a run that failed: an error that the user caused,
// but a denial, a missing record, invalid input, a throttle and a lock,
// shows as a danger toast on the page, and any other error stays as it is.
func (pg *resourcePages[U]) actionFailed(r *web.Request, err error) *web.Response {
	status := web.StatusOf(err)
	kept := []int{http.StatusForbidden, http.StatusNotFound, http.StatusUnprocessableEntity, http.StatusTooManyRequests, http.StatusLocked}
	if status < http.StatusBadRequest || status >= http.StatusInternalServerError || slices.Contains(kept, status) {
		return web.Fail(err)
	}
	NewNotification(web.PublicMessage(r, err)).Status(schema.StatusDanger).send(r)

	return web.Back()
}

// respond sends result's toast in the panel's words and goes where it
// leads, or back: with an Inertia visit, a full page load, or a new tab that
// the page opens while it stays. A URL that isn't relative, nor over the
// web, mail or the phone, data that doesn't encode and a file, which only
// a download action's link answers with, fail the run with a 500.
func (p *Panel[U]) respond(r *web.Request, result *bind.Result) *web.Response {
	return p.respondSending(r, result, nil)
}

// respondSending responds with result as respond does, with send, when set,
// sending the run's own toast in place of the panel's.
func (p *Panel[U]) respondSending(r *web.Request, result *bind.Result, send func(ctx context.Context) error) *web.Response {
	if result == nil {
		return web.Back()
	}
	if result.Download != nil {
		return web.Fail(errors.New("the action answered with a download: set Downloads in its definition"))
	}
	if result.DataErr != nil {
		return web.Fail(fmt.Errorf("the action's data doesn't encode: %w", result.DataErr))
	}
	if result.Leads != bind.LeadsVisit && !safeurl.IsSafe(result.Redirect) {
		return web.Fail(fmt.Errorf("an action can't lead to %q: only to a relative URL, or one whose scheme is http, https, mailto or tel", result.Redirect))
	}
	if toast := p.toastOf(r, result); toast != nil {
		if err := toast.Send(r); err != nil {
			return web.Fail(err)
		}
	} else if send != nil {
		if err := send(r); err != nil {
			return web.Fail(err)
		}
	} else if result.Notification != nil {
		if err := (&Notification{toast: *result.Notification}).Send(r); err != nil {
			return web.Fail(err)
		}
	}
	switch {
	case result.Redirect == "":
		return web.Back()
	case result.Leads == bind.LeadsExternal:
		return inertia.Location(result.Redirect)
	case result.Leads == bind.LeadsNewTab:
		inertia.Flash(r, "openUrl", result.Redirect)
		return web.Back()
	}

	return web.Redirect(result.Redirect)
}

// toastOf returns the toast of a run that did part of its work: a warning
// whose body lists the steps that finished and those that didn't, after
// the run's own body, titled by the run's toast or else the panel. It is
// nil for any other run, whose own toast shows.
func (p *Panel[U]) toastOf(ctx context.Context, result *bind.Result) *Notification {
	if result.Partial == nil {
		return nil
	}
	list := func(steps []bind.Step) string {
		texts := make([]string, len(steps))
		for i, step := range steps {
			texts[i] = step.Label.Message(ctx)
			if reason := step.Reason.Message(ctx); reason != "" {
				texts[i] = p.trans(ctx, "actions.partial.step_because", map[string]string{"label": texts[i], "reason": reason})
			}
		}
		return strings.Join(texts, ", ")
	}
	toast := &Notification{toast: schema.Notification{Title: p.trans(ctx, "actions.partial.title", nil)}}
	var lines []string
	if result.Notification != nil {
		toast.toast = *result.Notification
		if body := result.Notification.Body; body != nil {
			lines = append(lines, *body)
		}
	}
	if len(result.Partial.Completed) > 0 {
		lines = append(lines, p.trans(ctx, "actions.partial.completed", map[string]string{"steps": list(result.Partial.Completed)}))
	}
	if len(result.Partial.Incomplete) > 0 {
		lines = append(lines, p.trans(ctx, "actions.partial.incomplete", map[string]string{"steps": list(result.Partial.Incomplete)}))
	}

	return toast.Body(strings.Join(lines, " ")).Status(schema.StatusWarning)
}

// throttle counts a run against limit under scope, for the user: a run over
// it sends the action's toast, or one that tells when to try again, and is a
// 429.
func (pg *resourcePages[U]) throttle(r *web.Request, limit *bind.RateLimit, scope string) error {
	if limit == nil {
		return nil
	}
	_, err := rate.Attempt(r, "halogen.action:"+panelOf(r)+"|"+scope+"|"+auth.ID(r), limit.Limit)
	if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
		if limit.Notification != nil {
			if sent := (&Notification{toast: limit.Notification(tooMany.RetryAfter)}).Send(r); sent != nil {
				return sent
			}
			return err
		}
		seconds := max((tooMany.RetryAfter+time.Second-1)/time.Second, 1)
		NewNotification(pg.panel.trans(r, "actions.throttled.title", nil)).
			Body(pg.panel.trans(r, "actions.throttled.body", map[string]string{"seconds": strconv.FormatInt(int64(seconds), 10)})).
			Status(schema.StatusDanger).
			send(r)
	}

	return err
}

// bulkRun is a bulk action's run: on the route keys in keys, or with all,
// on every record that the query string's search, filters and tab match but
// those in except, with the modal's input. versions holds the selected
// rows' versions as the list showed them, for an action that requires them.
type bulkRun struct {
	Keys     []string       `json:"keys"`
	All      bool           `json:"all"`
	Except   []string       `json:"except"`
	Versions map[string]any `json:"versions"`
}

// check refuses, with a 400, a run on some records and on every one, which
// says nothing sure about what to run on.
func (run bulkRun) check() error {
	if run.All && (run.Keys != nil || run.Versions != nil) || !run.All && run.Except != nil {
		return web.Errorf(http.StatusBadRequest, "Bad Request")
	}

	return nil
}

// bulkAction runs a toolbar action, POST bulk-actions/{action}, on each
// selected record, each in its own transaction, then goes back with a toast
// that sums the run up, and the run's outcome on each record in the flash's
// bulkOutcome. A record that the action doesn't offer the user is
// rejected, rather than failing the whole selection, and so is a record
// that changed since the user selected it, for an action that requires
// the rows' versions, whose run on each record holds the record's lock in
// a transaction of its own, whatever the panel's transactions. A
// precognitive run validates the modal's input alone. A selection of more
// records than the table's MaxSelectableRecords runs on none, and goes back
// with a danger toast, as does all for an action that requires the rows'
// versions, which only the rows on the page carry. A run stops between two
// records once inRequestBudget is spent. A queued action takes up to
// maxQueuedRecords, and runs them on the queue, as queue says.
func (pg *resourcePages[U]) bulkAction(r *web.Request) *web.Response {
	action, ok := findAction(pg.placed(placeToolbar), r.PathValue("action"))
	if !ok || action.Kind != bind.ActionBulk || action.Builtin == bind.BuiltinExport {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	if err := pg.refuseReadOnly(r, action.Schema.Name, runSelection); err != nil {
		return web.Fail(err)
	}
	input, err := pg.prepare(r, action)
	if _, ok := precognitionOf(r); ok {
		return prepared(r, err)
	}
	if err != nil {
		return web.Fail(err)
	}
	if err := pg.panel.accounts.CheckAction(r, action.Schema, nil, false); err != nil {
		return web.Fail(err)
	}
	r = r.WithContext(context.WithValue(r.Context(), batchKey{}, str.ULID()))
	run, err := r.Bind[bulkRun]()
	if err == nil {
		err = run.check()
	}
	if err != nil {
		return web.Fail(err)
	}
	if run.All && requiresVersion(action) {
		NewNotification(pg.panel.trans(r, "bulk_actions.requires_selection", nil)).Status(schema.StatusDanger).send(r)
		return web.Back()
	}
	keys, err := pg.selected(r, run, isQueued(action))
	if err != nil {
		return web.Fail(err)
	}
	if keys == nil {
		return web.Back()
	}
	slug := pg.resource.Labels().Slug
	if err := pg.throttle(r, action.RateLimit, slug+"|"+action.Schema.Name); err != nil {
		return web.Fail(err)
	}
	if isQueued(action) {
		return pg.queue(r, action, queuedBulk, keys, run.Versions)
	}
	r = pg.collectUndo(r, action)
	outcome := schema.BulkOutcome{Records: []schema.RecordOutcome{}}
	trace := newTrace(pg.resource, action.Schema.Name)
	if action.HandleCollection != nil {
		return pg.runCollection(r, trace, action, keys, run.Versions, input)
	}
	if action.Atomic {
		outcome.Records = pg.runAtomic(r, trace, action, keys, run.Versions, input)
	} else {
		outcome.Records = pg.runEach(r, trace, action, keys, run.Versions, input)
	}
	inertia.Flash(r, "bulkOutcome", outcome)
	if err := pg.bulkToast(r, action, outcome); err != nil {
		return web.Fail(err)
	}

	return web.Back()
}

// runEach runs a bulk action on the records of keys, each in a transaction
// of its own, until inRequestBudget is spent: it stops between two records,
// and those it didn't get to weren't attempted.
func (pg *resourcePages[U]) runEach(r *web.Request, trace trace, action *bind.Action, keys []string, versions map[string]any, input any) []schema.RecordOutcome {
	outcomes := make([]schema.RecordOutcome, 0, len(keys))
	deadline := time.Now().Add(inRequestBudget)
	for at, key := range keys {
		if time.Now().After(deadline) {
			reason := pg.panel.trans(r, "actions.queued.out_of_time", nil)
			for _, key := range keys[at:] {
				outcomes = append(outcomes, schema.RecordOutcome{Key: key, Outcome: schema.OutcomeNotAttempted, Reason: &reason})
			}
			break
		}
		err := trace.write(r, func(r *web.Request) error {
			return pg.runTransaction(r, pg.lockForRun(action), func(r *web.Request) error {
				return pg.runOn(r, action, key, versions, input)
			})
		})
		outcomes = append(outcomes, pg.outcomeOf(r, key, err))
	}

	return outcomes
}

// runAtomic runs an atomic bulk action on the records of keys in one
// transaction, each in a savepoint of it, so that a record that the run
// rejects or skips keeps its values alone, and any other error rolls back
// the whole run: the record it came from failed, and the others that the
// run didn't reject weren't attempted.
func (pg *resourcePages[U]) runAtomic(r *web.Request, trace trace, action *bind.Action, keys []string, versions map[string]any, input any) []schema.RecordOutcome {
	outcomes := make([]schema.RecordOutcome, 0, len(keys))
	failed := ""
	err := trace.write(r, func(r *web.Request) error {
		return upload.InWriteTransaction(r, func(ctx context.Context) error {
			run := r.WithContext(ctx)
			for _, key := range keys {
				err := upload.InWriteTransaction(run, func(ctx context.Context) error {
					return pg.runOn(run.WithContext(ctx), action, key, versions, input)
				})
				outcome := pg.outcomeOf(run, key, err)
				if outcome.Outcome == schema.OutcomeFailed {
					failed = key
					outcomes = append(outcomes, outcome)
					return err
				}
				outcomes = append(outcomes, outcome)
			}
			return nil
		})
	})
	if err == nil {
		return outcomes
	}
	if failed == "" {
		r.Report(err)
	}
	byKey := map[string]schema.RecordOutcome{}
	for _, outcome := range outcomes {
		byKey[outcome.Key] = outcome
	}
	// The records that the run rolled back weren't attempted, for the
	// failure's reason.
	reason := byKey[failed].Reason
	rolled := make([]schema.RecordOutcome, 0, len(keys))
	for _, key := range keys {
		outcome, ok := byKey[key]
		switch {
		case key == failed:
		case ok && outcome.Outcome == schema.OutcomeRejected:
		default:
			outcome = schema.RecordOutcome{Key: key, Outcome: schema.OutcomeNotAttempted, Reason: reason}
		}
		rolled = append(rolled, outcome)
	}

	return rolled
}

// selected returns the route keys that run selects, in its order, each
// once, or nil when they are more than the table's MaxSelectableRecords, or
// for a queued run maxQueuedRecords, which a danger toast then tells.
func (pg *resourcePages[U]) selected(r *web.Request, run bulkRun, queued bool) ([]string, error) {
	declared, err := pg.resource.declaredFor(r)
	if err != nil {
		return nil, err
	}
	most := int(declared.Table.MaxSelectableRecords)
	if queued {
		most = maxQueuedRecords
	}
	keys := []string{}
	seen := map[string]bool{}
	for _, key := range run.Keys {
		if !seen[key] {
			seen[key] = true
			keys = append(keys, key)
		}
	}
	fits := len(keys) <= most
	if run.All {
		locks, ok := pg.resource.(recordLocks)
		// A store's records are selected one at a time, never by a query.
		if !ok || pg.resource.isStored() {
			return nil, web.Errorf(http.StatusNotFound, "Not Found")
		}
		keys, fits, err = locks.matchingKeys(r, pg.resource.tableQuery(r), run.Except, most)
		if err != nil {
			return nil, err
		}
	}
	if !fits {
		NewNotification(pg.panel.trans(r, "bulk_actions.too_many", map[string]string{"max": strconv.Itoa(most)})).
			Status(schema.StatusDanger).
			send(r)
		return nil, nil
	}

	return keys, nil
}

// rejected is a record that a bulk run didn't run on, with the policy's
// message when it denied the run.
type rejected struct {
	message string
}

func (e *rejected) Error() string {
	return e.message
}

// runOn runs a bulk action on the record whose route key is key.
func (pg *resourcePages[U]) runOn(r *web.Request, action *bind.Action, key string, versions map[string]any, input any) error {
	record, err := pg.resource.find(r, key)
	if web.StatusOf(err) == http.StatusNotFound {
		return &rejected{}
	}
	if err != nil {
		return err
	}
	sent, check := versions[key]
	check = check && requiresVersion(action)
	if !check && pg.lockForRun(action) {
		if locks, ok := pg.resource.(recordLocks); ok {
			record, err = locks.lockRecord(r, record)
			if err != nil {
				return err
			}
		}
	}
	if check {
		if locks, ok := pg.resource.(recordLocks); ok {
			if record, err = locks.lockRecord(r, record); err != nil {
				return err
			}
			version, err := locks.recordVersion(r, record)
			if err != nil {
				return err
			}
			if version.String() != versionText(sent) {
				return &bind.Skip{Reason: pg.panel.trans(r, "bulk_actions.changed_since_selected", nil)}
			}
		}
	}
	if (action.Visible != nil && !action.Visible(r, record)) || (action.Disabled != nil && action.Disabled(r, record)) {
		return &rejected{}
	}
	denial, err := denialOf(pg.authorizeAction(r, action, record))
	if err != nil {
		return err
	}
	if denial != nil {
		message, _ := denialMessage(denial)
		return &rejected{message: message}
	}
	slug := pg.resource.Labels().Slug
	batch, _ := r.Value(batchKey{}).(string)
	before := snapshotOf(pg.resource, record)
	switch action.Builtin {
	case bind.BuiltinRestore, bind.BuiltinForceDelete:
		return pg.runRecovery(r, action, record, batch)
	case bind.BuiltinDelete:
		return pg.deleteWithEvent(r, pg.resource, record, action.Schema.Name, batch)
	case bind.BuiltinDetach, bind.BuiltinDissociate:
		links, ok := pg.resource.(linksRecords)
		if !ok {
			return &rejected{}
		}
		if err := links.unlink(r, action.Builtin, record); err != nil {
			return err
		}
	default:
		if _, err := action.Handle(r, record, input); err != nil {
			return err
		}
	}

	return before.dispatch(r, record, slug, key, action.Schema.Name, batch)
}

// outcomeOf returns the outcome of a bulk run on the record whose route key
// is key, which ended with err.
func (pg *resourcePages[U]) outcomeOf(r *web.Request, key string, err error) schema.RecordOutcome {
	outcome := schema.RecordOutcome{Key: key, Outcome: schema.OutcomeSucceeded}
	reason := func(text string) *string {
		if text == "" {
			return nil
		}
		return &text
	}
	if refused, ok := errors.AsType[*rejected](err); ok {
		outcome.Outcome, outcome.Reason = schema.OutcomeRejected, reason(refused.message)
	} else if skip, ok := errors.AsType[*bind.Skip](err); ok {
		outcome.Outcome, outcome.Reason = schema.OutcomeRejected, reason(skip.Reason)
	} else if fail, ok := errors.AsType[*bind.Fail](err); ok {
		outcome.Outcome, outcome.Reason = schema.OutcomeFailed, reason(fail.Reason)
	} else if err != nil {
		r.Report(err)
		outcome.Outcome = schema.OutcomeFailed
	}

	return outcome
}

// bulkSummary returns the toast of a run of the action labelled label, a
// delete's when deletes, on the records of outcome: how many records it
// ran on, and how many it didn't, with the records that it rejected, failed
// on or didn't attempt in its body, grouped by reason. It is a success when
// it ran on every record, a warning when it ran on some, and a danger when
// it ran on none. Its title is success when it ran on every record and
// failure when it didn't, unless they are "".
func (p *Panel[U]) bulkSummary(ctx context.Context, label string, deletes bool, outcome schema.BulkOutcome, success, failure string) *Notification {
	type group struct {
		outcome schema.Outcome
		reason  string
		count   int
	}
	var groups []*group
	succeeded := 0
	for _, record := range outcome.Records {
		if record.Outcome == schema.OutcomeSucceeded {
			succeeded++
			continue
		}
		reason := ""
		if record.Reason != nil {
			reason = *record.Reason
		}
		at := slices.IndexFunc(groups, func(g *group) bool { return g.outcome == record.Outcome && g.reason == reason })
		if at < 0 {
			groups = append(groups, &group{outcome: record.Outcome, reason: reason})
			at = len(groups) - 1
		}
		groups[at].count++
	}
	skipped := len(outcome.Records) - succeeded
	replace := map[string]string{"label": label, "count": strconv.Itoa(succeeded), "deleted": strconv.Itoa(succeeded), "skipped": strconv.Itoa(skipped)}
	key := "bulk_actions.ran"
	if deletes {
		key = "bulk_actions.deleted"
	}
	if skipped > 0 {
		key += "_and_skipped"
	}
	status := schema.StatusSuccess
	switch {
	case skipped > 0 && succeeded == 0:
		status = schema.StatusDanger
	case skipped > 0:
		status = schema.StatusWarning
	}
	title := p.trans(ctx, key, replace)
	switch {
	case skipped == 0 && success != "":
		title = success
	case skipped > 0 && failure != "":
		title = failure
	}
	notification := NewNotification(title).Status(status)
	var reasons []string
	for _, g := range groups {
		key := map[schema.Outcome]string{schema.OutcomeFailed: "bulk_actions.failed", schema.OutcomeNotAttempted: "bulk_actions.not_attempted"}[g.outcome]
		if key == "" {
			key = "bulk_actions.skipped"
		}
		if g.reason != "" {
			key += "_because"
		}
		reasons = append(reasons, p.trans(ctx, key, map[string]string{"records": strconv.Itoa(g.count), "reason": g.reason}))
	}
	if len(reasons) > 0 {
		notification.Body(strings.Join(reasons, " "))
	}

	return notification
}

// formActionRun is a form action's run: the save of the page that the form
// is on, the record's route key on the edit page, and the form's state, by
// field, as the browser holds it.
type formActionRun struct {
	Action string         `json:"action"`
	Key    string         `json:"key"`
	State  map[string]any `json:"state"`
}

// formAction runs a form's action on the server, POST
// form-actions/{action}, over the form's state, and answers what it changed
// in the form, its toast and where it leads, a FormActionResult. It writes
// nothing of the form, and is authorized as the page's save is: the
// policy's Create, or its Update of the record whose route key is key,
// within the resource's scope; then by the action's own Authorize. An
// action that the page doesn't show the user, such as one beside a field
// hidden from them, is a 404.
func (pg *resourcePages[U]) formAction(r *web.Request) *web.Response {
	lists, ok := pg.resource.(actionLists)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	var run formActionRun
	if err := r.ValidateInto(&run, rule.Field(&run.Action, rule.Required, rule.In("create", "update"))); err != nil {
		return web.Fail(err)
	}
	operation, record := schema.OperationCreate, any(nil)
	if run.Action == "update" {
		if run.Key == "" {
			return web.Abort(http.StatusNotFound)
		}
		found, err := pg.resource.find(r, run.Key)
		if err != nil {
			return web.Fail(err)
		}
		operation, record = schema.OperationEdit, found
		if _, err := pg.writes(r, record, schema.RecordAbilityUpdate); err != nil {
			return web.Fail(err)
		}
	} else if _, err := pg.writes(r, nil, ""); err != nil {
		return web.Fail(err)
	}
	name := r.PathValue("action")
	at := slices.IndexFunc(lists.boundFormActions(), func(action bind.FormAction) bool {
		return action.IsServer() && action.Schema.Name == name
	})
	if at < 0 {
		return web.Abort(http.StatusNotFound)
	}
	action := lists.boundFormActions()[at]
	reach, err := pg.reach(r, operation)
	if err != nil {
		return web.Fail(err)
	}
	if action.Field != "" && !reach.isShown(action.Field) {
		return web.Abort(http.StatusNotFound)
	}
	if action.Authorize != nil {
		if err := action.Authorize(r, record); err != nil {
			return web.Fail(err)
		}
	}
	// A run on the edit page counts against its record alone.
	scope := "form:" + pg.resource.Labels().Slug + "|" + name
	if run.Action == "update" {
		scope += "|" + run.Key
	}
	if err := pg.throttle(r, action.RateLimit, scope); err != nil {
		return web.Fail(err)
	}
	state, err := stateOf(run.State)
	if err != nil {
		return web.Fail(err)
	}
	result, err := pg.panel.runFormAction(r, action, reach, state)
	if err != nil {
		// The browser reads the answer itself, and shows a failure's message as a toast.
		return web.Fail(err)
	}

	return web.JSON(result)
}

// runFormAction runs action on state, the values of the fields that the
// user may see, and keeps of what it changed the values of the fields that
// they may change and how the page shows those that they may see.
func (p *Panel[U]) runFormAction(r *web.Request, action bind.FormAction, reach reach, state map[string]jsontext.Value) (schema.FormActionResult, error) {
	if err := p.accounts.CheckAction(r, action.Schema.Action, nil, false); err != nil {
		return schema.FormActionResult{}, err
	}
	values := maps.Clone(state)
	maps.DeleteFunc(values, func(name string, _ jsontext.Value) bool { return !reach.isShown(name) })
	if values == nil {
		values = map[string]jsontext.Value{}
	}
	patch, result, err := action.Handle(r, reach.operation, values)
	if err != nil {
		return schema.FormActionResult{}, err
	}
	maps.DeleteFunc(patch.State, func(name string, _ jsontext.Value) bool { return !reach.isWritable(name) })
	maps.DeleteFunc(patch.Fields, func(name string, _ schema.FieldPatch) bool { return !reach.isShown(name) })
	answer := schema.FormActionResult{FormStatePatch: patch}
	if result != nil && (result.Download != nil || result.Leads != bind.LeadsVisit) {
		return answer, errors.New("this action can only visit a page: a full page load, a new tab or a download needs a page's action")
	}
	if result != nil && result.DataErr != nil {
		return answer, fmt.Errorf("the action's data doesn't encode: %w", result.DataErr)
	}
	if result != nil {
		answer.Notification = result.Notification
		if toast := p.toastOf(r, result); toast != nil {
			answer.Notification = &toast.toast
		}
		if result.Redirect != "" {
			answer.Redirect = &result.Redirect
		}
	}

	return answer, nil
}

// reach returns what the user may read and change of the resource's form
// on operation's page.
func (pg *resourcePages[U]) reach(ctx context.Context, operation schema.Operation) (reach, error) {
	if pg.resource == nil {
		return reach{operation: operation}, nil
	}
	inputs := pg.resource.formInputs()
	access, err := bind.ResolveAccess(ctx, inputs)
	if err != nil {
		return reach{}, err
	}

	return reach{inputs: inputs, access: access, operation: operation}, nil
}

// formActionStates returns what each of the form's actions that run on the
// server is for the user on operation's page, by name: an action beside a
// field that the page doesn't show them is left out, and so is one whose
// Authorize denies them, unless it shows the denial's message as a tooltip
// or a toast.
func (pg *resourcePages[U]) formActionStates(r *web.Request, operation schema.Operation, record any) (map[string]schema.RecordActionState, error) {
	states := map[string]schema.RecordActionState{}
	lists, ok := pg.resource.(actionLists)
	if !ok {
		return states, nil
	}
	reach, err := pg.reach(r, operation)
	if err != nil {
		return nil, err
	}
	for _, action := range lists.boundFormActions() {
		if !action.IsServer() || (action.Field != "" && !reach.isShown(action.Field)) {
			continue
		}
		state := schema.RecordActionState{}
		if action.Authorize != nil {
			denial, err := denialOf(action.Authorize(r, record))
			if err != nil {
				return nil, err
			}
			if denial != nil {
				message, ok := denialMessage(denial)
				switch {
				case ok && action.Denied == bind.DeniedTooltip:
					state = schema.RecordActionState{Disabled: new(true), Tooltip: &message}
				case ok && action.Denied == bind.DeniedNotification:
					state = schema.RecordActionState{AuthorizationNotification: &message}
				default:
					continue
				}
			}
		}
		states[action.Schema.Name] = state
	}

	return states, nil
}

func (r *Resource[M, U]) formInputs() []bind.Input {
	return r.inputs
}

// stateOf returns a form's state as the request binds it, each field's
// value as its JSON.
func stateOf(bound map[string]any) (map[string]jsontext.Value, error) {
	state := make(map[string]jsontext.Value, len(bound))
	for name, value := range bound {
		encoded, err := json.Marshal(value)
		if err != nil {
			return nil, err
		}
		state[name] = encoded
	}

	return state, nil
}

// requiresVersion reports whether a run of action carries the record's
// version as the page showed it.
func requiresVersion(action *bind.Action) bool {
	return action.Schema.RequiresVersion != nil && *action.Schema.RequiresVersion
}

// versionText returns a version as a run sends it back, as text.
func versionText(version any) string {
	switch version := version.(type) {
	case string:
		return version
	case float64:
		return strconv.FormatFloat(version, 'f', -1, 64)
	default:
		return fmt.Sprint(version)
	}
}

// denialOf splits an authorization check's error into the policy's denial
// and any other failure.
func denialOf(err error) (*auth.Denial, error) {
	if denial, ok := errors.AsType[*auth.Denial](err); ok {
		return denial, nil
	}

	return nil, err
}

// denialMessage returns the words of a denial that the user may read: a
// 403's own message, but the framework's for a policy that denied with no
// words of its own.
func denialMessage(denial *auth.Denial) (string, bool) {
	if denial.Status != http.StatusForbidden || denial.Message == "" || denial.Message == auth.Allow(false).Error() {
		return "", false
	}

	return denial.Message, true
}

// prepare validates the input of action's modal in the request's body, and
// checks that each relationship select of the modal chooses a record that
// the resource's form's select on its column may choose.
func (pg *resourcePages[U]) prepare(r *web.Request, action *bind.Action) (any, error) {
	input, err := action.Prepare(r)
	if err != nil {
		return nil, err
	}

	return pg.withSelection(r, action, input, checkChosen(r, pg.resource, action.Inputs, input))
}

// checkChosen checks that each relationship select of a modal's inputs
// chooses, in input, the modal's validated input, records that resource's
// form's select of the same column may choose: of the related model's
// resource in the panel, within its scope, for a user whom it lets list
// them, that the form's select keeps. Any other is a 422 under the field
// with the exists rule's message, as is a select that no form's select
// stands for, which the panel refuses at boot.
func checkChosen(r *web.Request, resource anyResource, inputs []bind.Input, input any) error {
	values := reflect.ValueOf(input)
	for values.Kind() == reflect.Pointer && !values.IsNil() {
		values = values.Elem()
	}
	var fields []reflect.StructField
	var chosen []reflect.Value
	var selects []bind.Input
	for _, field := range inputs {
		if field.Related == nil || field.Exists == nil || values.Kind() != reflect.Struct {
			continue
		}
		value := values.FieldByIndex(field.Field.Index)
		if value.Kind() == reflect.Pointer {
			if value.IsNil() {
				continue
			}
			value = value.Elem()
		}
		if value.IsZero() {
			continue
		}
		fields = append(fields, reflect.StructField{Name: "F" + strconv.Itoa(len(fields)), Type: value.Type(), Tag: reflect.StructTag(`json:"` + field.Field.Column + `"`)})
		chosen, selects = append(chosen, value), append(selects, field)
	}
	if len(selects) == 0 {
		return nil
	}
	var form []bind.Input
	// A page's action runs through pages of no resource.
	if resource != nil {
		form = resource.formInputs()
	}
	panel, _ := r.Context().Value(panelKey{}).(requestPanel)
	scratch := reflect.New(reflect.StructOf(fields))
	rules := make([]validation.FieldRules, len(selects))
	for i, field := range selects {
		scratch.Elem().Field(i).Set(chosen[i])
		choice := choiceRule{keys: keysOf(chosen[i])}
		if offered, ok := formSelect(form, field); ok && panel != nil {
			choice.related, choice.offered = panel.resourceOf(field.Related)
			choice.holds = offered.Holds
		}
		rules[i] = validate.Field{Ptr: scratch.Elem().Field(i).Addr().Interface(), Rules: validate.WithMessages([]validation.Rule{choice}, field.MessagesIn(r)), Label: field.AttributeIn(r)}
	}
	failed, err := validation.Validator{}.Validate(r.Context(), validation.Input{Target: scratch.Interface(), Fields: rules})
	switch {
	case err != nil:
		return err
	case len(failed) > 0:
		return &web.InputError{Fields: failed}
	}

	return nil
}

// keysOf returns the keys that a select's value chooses: the value, or each
// item of a list.
func keysOf(value reflect.Value) []any {
	if value.Kind() != reflect.Slice {
		return []any{value.Interface()}
	}
	var keys []any
	for i := range value.Len() {
		if key := value.Index(i).Interface(); !slices.Contains(keys, key) {
			keys = append(keys, key)
		}
	}

	return keys
}

// formSelect returns the relationship select of form that stands for
// field, a modal's: the one of its column, over the same model.
func formSelect(form []bind.Input, field bind.Input) (bind.Input, bool) {
	for _, input := range form {
		if input.Field.Column == field.Field.Column && input.Related == field.Related && input.Exists != nil && input.Link == nil {
			return input, true
		}
	}

	return bind.Input{}, false
}

// choiceRule is a modal's relationship select's rule: its keys are records
// of related's scope, for a user whom it lets list them, that holds keeps,
// when offered, a form's select stands for the modal's in a panel with the
// related model's resource.
type choiceRule struct {
	keys    []any
	related scopedResource
	holds   func(ctx context.Context, base any, keys []any) (bool, error)
	offered bool
}

// Validate fails with the exists rule's message on a record that the user
// may not choose.
func (c choiceRule) Validate(ctx context.Context, _ validation.Field) error {
	allowed := c.offered
	if allowed {
		var err error
		if allowed, err = reaches(ctx, c.related, c.holds, c.keys); err != nil {
			return err
		}
	}
	if !allowed {
		return &validation.Failure{Rule: "exists"}
	}

	return nil
}

// Implicit runs the rule whatever the value: its keys are the modal's own.
func (choiceRule) Implicit() bool {
	return true
}

// modalLabels returns the labels of the records that the relationship
// selects of action's modal choose in fill, by field, as the resource's
// form's select words them, which the modal shows before any search: a
// text for one record, and the options of a list's. A record that the user
// may not choose has none.
func (pg *resourcePages[U]) modalLabels(r *web.Request, action *bind.Action, fill map[string]jsontext.Value) (map[string]jsontext.Value, error) {
	panel, inPanel := r.Context().Value(panelKey{}).(requestPanel)
	if pg.resource == nil || !inPanel {
		return nil, nil
	}
	labels := map[string]jsontext.Value{}
	for _, field := range action.Inputs {
		filled, ok := fill[field.Field.Column]
		if field.Related == nil || !ok || string(filled) == "null" {
			continue
		}
		offered, ok := formSelect(pg.resource.formInputs(), field)
		related, has := panel.resourceOf(field.Related)
		if !ok || !has || offered.OptionLabels == nil {
			continue
		}
		many := filled.Kind() == '['
		var items []jsontext.Value
		if !many {
			items = []jsontext.Value{filled}
		} else if err := json.Unmarshal(filled, &items); err != nil {
			continue
		}
		var options []schema.SelectOption
		for _, item := range items {
			key := reflect.New(field.WireType())
			if err := json.Unmarshal(item, key.Interface()); err != nil {
				continue
			}
			reached, err := reaches(r, related, offered.Holds, keysOf(key.Elem()))
			if err != nil {
				return nil, err
			}
			if !reached {
				continue
			}
			found, err := offered.OptionLabels(r, []string{fmt.Sprint(key.Elem().Interface())})
			if err != nil {
				return nil, err
			}
			options = append(options, found...)
		}
		var label any = options
		if !many {
			if len(options) == 0 {
				continue
			}
			label = options[0].Label
		}
		encoded, err := json.Marshal(label)
		if err != nil {
			return nil, err
		}
		labels[field.Field.Column] = encoded
	}

	return labels, nil
}

// modalSelect is a relationship select of the modal of a resource's
// action: whether a select of the resource's form stands for it, and the
// model it chooses among.
type modalSelect struct {
	action, column string
	related        reflect.Type
	inForm         bool
}

// modalSelects returns the relationship selects of the modals of the
// resource's actions, their footer actions' included. A form's select of
// the same column, model and title column stands for one: the modal's
// chooses among the records that the form's does.
func (r *Resource[M, U]) modalSelects() []modalSelect {
	titles := relationshipTitles(r.declared.Form.Components)
	var selects []modalSelect
	var collect func(action *bind.Action)
	collect = func(action *bind.Action) {
		modal := relationshipTitles(action.Schema.Schema)
		for _, input := range action.Inputs {
			if input.Related == nil || input.Exists == nil {
				continue
			}
			_, offered := formSelect(r.inputs, input)
			title, ok := titles[input.Field.Column]
			selects = append(selects, modalSelect{
				action:  action.Schema.Name,
				column:  input.Field.Column,
				related: input.Related,
				inForm:  offered && ok && title == modal[input.Field.Column],
			})
		}
		for _, footer := range action.Footers {
			collect(footer)
		}
	}
	for place := range places {
		for _, action := range bind.Actions(r.actions.bound[place]) {
			collect(action)
		}
	}

	return selects
}

// relationshipTitles returns the title column of each relationship select
// among components, inside layouts or not, by its column.
func relationshipTitles(components []schema.Component) map[string]string {
	titles := map[string]string{}
	for _, component := range components {
		var props struct {
			Name         string               `json:"name"`
			Relationship *schema.Relationship `json:"relationship"`
			Children     []schema.Component   `json:"children"`
		}
		encoded, err := json.Marshal(component.Props)
		if err != nil || json.Unmarshal(encoded, &props) != nil {
			continue
		}
		if component.Component == "Select" && props.Relationship != nil {
			titles[props.Name] = props.Relationship.TitleAttribute
		}
		maps.Copy(titles, relationshipTitles(props.Children))
	}

	return titles
}

// modalSelectProblems refuses the relationship selects of the modals of
// each resource that booted that choose among records that no select of the
// resource's form offers, of the same column and title, or of a model that
// the panel has no resource of, whose policy and scope bound the records
// that a select chooses.
func (p *Panel[U]) modalSelectProblems(booted map[anyResource]bool) []error {
	var problems []error
	for _, resource := range p.resources {
		if !booted[resource] {
			continue
		}
		var unrelated []string
		for _, s := range resource.modalSelects() {
			if !s.inForm {
				unrelated = append(unrelated, fmt.Sprintf("the %s action's %s", s.action, s.column))
				continue
			}
			if _, ok := p.resourceOf(s.related); !ok {
				problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource's %s action's %s select: the panel has no resource of %s, whose policy and scope bound the records it chooses: register one", p.id, resource.Labels().Slug, s.action, s.column, s.related.Name()))
			}
		}
		if len(unrelated) > 0 {
			problems = append(problems, fmt.Errorf("halogen: the %s panel's %s resource: its form has no relationship select of the same column and title as %s: an action's relationship select chooses among the records that the form's does", p.id, resource.Labels().Slug, strings.Join(unrelated, ", ")))
		}
	}

	return problems
}
