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
	"go.laravel.com/db"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

type recordLocks interface {
	recordVersion(ctx context.Context, record any) (schema.RecordVersion, error)
	lockRecord(ctx context.Context, record any) (any, error)
	// In key order, without except, and false when they are more than most.
	matchingKeys(ctx context.Context, query schema.TableQuery, except []string, most int) ([]string, bool, error)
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

func (pg *resourcePages[U]) recordLessAction(name string) (*bind.Action, bool) {
	for _, place := range []actionPlace{placeIndexHeader, placeCreateHeader, placeEditHeader, placeViewHeader, placeToolbar} {
		// Export and Import open their dialogs, which post to their own routes.
		if action, ok := findAction(pg.placed(place), name); ok && action.Kind == bind.ActionPage && action.Builtin != bind.BuiltinExport && action.Builtin != bind.BuiltinImport {
			return action, true
		}
	}

	return nil, false
}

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

// In a relation manager, Detach and Dissociate change the record, so they need the related policy's Update.
func (pg *resourcePages[U]) authorizeAction(r *web.Request, action *bind.Action, record any) error {
	if action.Builtin == bind.BuiltinReplicate {
		if _, ok := pg.resource.(replicates); !ok {
			return auth.DenyAsNotFound()
		}
		return pg.decisions.of(nil, "create", func() error { return pg.resource.authorizeCreate(r) })
	}
	// A page's action runs through pages of no resource.
	if pg.resource != nil {
		switch action.Builtin {
		case bind.BuiltinRestore:
			return pg.decisions.of(record, "restore", func() error { return pg.resource.authorizeRestore(r, record) })
		case bind.BuiltinForceDelete:
			return pg.decisions.of(record, "force_delete", func() error { return pg.resource.authorizeForceDelete(r, record) })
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
		return pg.authorize(r, schema.RecordAbilityUpdate, record)
	case ability == "":
		return nil
	case pg.resource == nil:
		return auth.DenyAsNotFound()
	}

	return pg.authorize(r, ability, record)
}

func (pg *resourcePages[U]) actionState(r *web.Request, action *bind.Action, record any) (*schema.RecordActionState, error) {
	state, err := pg.triggerState(r, action, record)
	if state == nil || err != nil {
		return state, err
	}
	if action.Style != nil && record != nil {
		style := action.Style(r, record)
		state.Label, state.Icon, state.Color, state.Badge = style.Label, style.Icon, style.Color, style.Badge
	}

	return state, nil
}

// The badges that the page's actions read for its user, which load after it shows: none without an action that reads one
// and has a state.
func actionBadges(items []bind.ActionItem, states map[string]schema.RecordActionState) *inertia.Prop {
	actions := slices.DeleteFunc(bind.Actions(items), func(action *bind.Action) bool {
		_, shown := states[action.Schema.Name]
		return !shown || action.CountBadge == nil
	})
	if len(actions) == 0 {
		return nil
	}

	return inertia.Defer(func(ctx context.Context) (map[string]schema.NavigationBadge, error) {
		badges := map[string]schema.NavigationBadge{}
		for _, action := range actions {
			badge, err := action.CountBadge(ctx)
			if err != nil {
				return nil, err
			}
			if badge != nil {
				badges[action.Schema.Name] = *badge
			}
		}

		return badges, nil
	})
}

// A record page's states are lazy, so they are read here only for a header that has an action with a badge to load.
func recordPageBadges(items []bind.ActionItem, states func() (map[string]schema.RecordActionState, error)) (*inertia.Prop, error) {
	if !slices.ContainsFunc(bind.Actions(items), func(action *bind.Action) bool { return action.CountBadge != nil }) {
		return nil, nil
	}
	shown, err := states()
	if err != nil {
		return nil, err
	}

	return actionBadges(items, shown), nil
}

// An action that the policy denies is hidden, unless it shows the denial's message as a tooltip or a toast.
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

func (pg *resourcePages[U]) allows(r *web.Request, action *bind.Action, record any) (bool, error) {
	if (action.Visible != nil && !action.Visible(r, record)) || (action.Disabled != nil && action.Disabled(r, record)) {
		return false, nil
	}

	return isAllowed(pg.authorizeAction(r, action, record))
}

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

// A download's run holds no transaction, since its file streams once the run has returned.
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
			err = db.Transaction(r, func(ctx context.Context) error {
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
	stored.Settle(r, err)
	if err != nil {
		return nil, pg.actionFailed(r, err)
	}

	return result, nil
}

type pendingDownload struct {
	Owner    string         `json:"owner"`
	Resource string         `json:"resource"`
	Key      string         `json:"key"`
	Action   string         `json:"action"`
	Input    jsontext.Value `json:"input"`
	Version  string         `json:"version,omitzero"`
}

const downloadLifetime = 5 * time.Minute

func downloadKey(token string) string {
	return "halogen.actions.download:" + token
}

// claimOnce adds the claim atomically, so of visits at the same time only one goes on.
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

// The link works once, for the user who ran the action, and what it runs is authorized and throttled again.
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

// No transaction holds the run: the action opens its own when its writes need one.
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
	stored.Settle(r, err)
	if err != nil {
		return pg.actionFailed(r, err)
	}

	return pg.panel.respond(r, result)
}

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

	return pg.leaveRecord(r)
}

func (pg *resourcePages[U]) leaveRecord(r *web.Request) *web.Response {
	list, err := pageURL(r, pg.resource, "index", "")
	if err != nil {
		return web.Fail(err)
	}

	return web.Redirect(keepListQuery(list, r.Referer()))
}

func (pg *resourcePages[U]) withEditWrite(r *web.Request) *web.Request {
	for _, action := range bind.Actions(pg.placed(placeRecord)) {
		if action.Builtin == bind.BuiltinEdit && action.Save != nil {
			return replacingWrite(r, action.Save)
		}
	}

	return r
}

// What the action's modal reads before a run, which alone needs a recent password confirmation.
func (pg *resourcePages[U]) shows(r *web.Request, action *bind.Action, record any) error {
	if (action.Visible != nil && !action.Visible(r, record)) || (action.Disabled != nil && action.Disabled(r, record)) {
		return web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return pg.authorizeAction(r, action, record)
}

func (pg *resourcePages[U]) offers(r *web.Request, action *bind.Action, record any) error {
	_, precognitive := precognitionOf(r)
	return pg.panel.accounts.CheckAction(r, action.Schema, pg.shows(r, action, record), precognitive)
}

func (pg *resourcePages[U]) runTransaction(r *web.Request, locks bool, run func(r *web.Request) error) error {
	// A store's record has no row to lock.
	if !locks || pg.resource != nil && pg.resource.isStored() {
		return pg.transaction(r, run)
	}

	return db.Transaction(r, func(ctx context.Context) error { return run(r.WithContext(ctx)) })
}

// An action that requires the version runs on the record read again and locked, which the version is compared with.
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

func (pg *resourcePages[U]) actionFailed(r *web.Request, err error) *web.Response {
	status := web.StatusOf(err)
	kept := []int{http.StatusForbidden, http.StatusNotFound, http.StatusUnprocessableEntity, http.StatusTooManyRequests, http.StatusLocked}
	if status < http.StatusBadRequest || status >= http.StatusInternalServerError || slices.Contains(kept, status) {
		return web.Fail(err)
	}
	NewNotification(web.PublicMessage(r, err)).Status(schema.StatusDanger).send(r)

	return web.Back()
}

func (p *Panel[U]) respond(r *web.Request, result *bind.Result) *web.Response {
	return p.respondSending(r, result, nil)
}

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

	return web.Redirect(keepListQuery(result.Redirect, r.Referer()))
}

// A run that leads to the list that it started on keeps what the list showed, but the modal that it ran from. The
// redirect keeps its own path, so a forged Referer can't lead elsewhere.
func keepListQuery(to, referer string) string {
	list, listErr := url.Parse(to)
	page, err := url.Parse(referer)
	if listErr != nil || err != nil || page.EscapedPath() != list.RequestURI() {
		return to
	}
	query := slices.DeleteFunc(strings.Split(page.RawQuery, "&"), func(pair string) bool {
		name, _, _ := strings.Cut(pair, "=")
		return name == "" || name == "create" || name == "edit"
	})
	if len(query) == 0 {
		return to
	}

	return to + "?" + strings.Join(query, "&")
}

// toastOf returns nil unless the run did part of its work, so that its own toast shows.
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

// versions are the selected rows' versions as the list showed them, for an action that requires them.
type bulkRun struct {
	Keys     []string       `json:"keys"`
	All      bool           `json:"all"`
	Except   []string       `json:"except"`
	Versions map[string]any `json:"versions"`
}

// A run on some records and on every one says nothing sure about what to run on.
func (run bulkRun) check() error {
	if run.All && (run.Keys != nil || run.Versions != nil) || !run.All && run.Except != nil {
		return web.Errorf(http.StatusBadRequest, "Bad Request")
	}

	return nil
}

// Each record runs in its own transaction, and one that the user may not run on is rejected alone.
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
	ctx, tell := gather(pg.collectUndo(r, action))
	defer tell()
	r = r.WithContext(ctx)
	trace := newTrace(pg.resource, action.Schema.Name)
	if action.HandleCollection != nil {
		return pg.runCollection(r, trace, action, keys, run.Versions, input)
	}
	var outcomes []schema.RecordOutcome
	if action.Atomic {
		outcomes = pg.runAtomic(r, trace, action, keys, run.Versions, input)
	} else {
		outcomes = pg.runEach(r, trace, action, keys, run.Versions, input)
	}
	if err := pg.bulkToast(r, action, outcomes); err != nil {
		return web.Fail(err)
	}

	return web.Back()
}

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
		var record any
		err := trace.write(r, func(r *web.Request) error {
			return pg.runTransaction(r, pg.lockForRun(action), func(r *web.Request) (err error) {
				record, err = pg.runOn(r, action, key, versions, input)
				return err
			})
		})
		outcomes = append(outcomes, pg.outcomeOf(r, key, record, err))
	}

	return outcomes
}

// Each record has a savepoint: a rejected one keeps its values alone, and any other error rolls back the whole run.
func (pg *resourcePages[U]) runAtomic(r *web.Request, trace trace, action *bind.Action, keys []string, versions map[string]any, input any) []schema.RecordOutcome {
	outcomes := make([]schema.RecordOutcome, 0, len(keys))
	failed := ""
	err := trace.write(r, func(r *web.Request) error {
		return db.Transaction(r, func(ctx context.Context) error {
			run := r.WithContext(ctx)
			for _, key := range keys {
				var record any
				err := db.Transaction(run, func(ctx context.Context) (err error) {
					record, err = pg.runOn(run.WithContext(ctx), action, key, versions, input)
					return err
				})
				outcome := pg.outcomeOf(run, key, record, err)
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
			outcome = schema.RecordOutcome{Key: key, Title: outcome.Title, Outcome: schema.OutcomeNotAttempted, Reason: reason}
		}
		rolled = append(rolled, outcome)
	}

	return rolled
}

func (pg *resourcePages[U]) selected(r *web.Request, run bulkRun, queued bool) ([]string, error) {
	most := int(pg.resource.declaration().schema.Table.MaxSelectableRecords)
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
		var err error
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

type rejected struct {
	message string
}

func (e *rejected) Error() string {
	return e.message
}

// The record comes back beside the error, for its title.
func (pg *resourcePages[U]) runOn(r *web.Request, action *bind.Action, key string, versions map[string]any, input any) (any, error) {
	record, err := pg.resource.find(r, key)
	if web.StatusOf(err) == http.StatusNotFound {
		return nil, &rejected{}
	}
	if err != nil {
		return nil, err
	}

	return record, pg.runOnRecord(r, action, key, record, versions, input)
}

func (pg *resourcePages[U]) runOnRecord(r *web.Request, action *bind.Action, key string, record any, versions map[string]any, input any) error {
	var err error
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

func (pg *resourcePages[U]) outcomeOf(r *web.Request, key string, record any, err error) schema.RecordOutcome {
	outcome := schema.RecordOutcome{Key: key, Title: pg.titleOf(r, record), Outcome: schema.OutcomeSucceeded}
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

func (pg *resourcePages[U]) titleOf(r *web.Request, record any) *string {
	if record == nil {
		return nil
	}
	title, err := pg.resource.recordTitle(record)
	if err != nil {
		r.Report(err)
	}
	if title == "" {
		return nil
	}

	return &title
}

const (
	maxNamedRecords = 3
	maxNamedReasons = 3
)

type outcomeGroup struct {
	outcome schema.Outcome
	reason  string
	count   int
	titles  []string
}

// A toast gives the first reasons, and counts the records of the others, since a run can have one for each record.
func outcomeGroups(outcomes []schema.RecordOutcome) []*outcomeGroup {
	var groups []*outcomeGroup
	find := func(outcome schema.Outcome, reason string) int {
		return slices.IndexFunc(groups, func(g *outcomeGroup) bool { return g.outcome == outcome && g.reason == reason })
	}
	reasons := 0
	for _, record := range outcomes {
		if record.Outcome == schema.OutcomeSucceeded {
			continue
		}
		reason := ""
		if record.Reason != nil {
			reason = *record.Reason
		}
		at := find(record.Outcome, reason)
		if at < 0 && reason != "" && reasons == maxNamedReasons {
			reason = ""
			at = find(record.Outcome, reason)
		}
		if at < 0 {
			if reason != "" {
				reasons++
			}
			at = len(groups)
			groups = append(groups, &outcomeGroup{outcome: record.Outcome, reason: reason})
		}
		groups[at].count++
		if record.Title != nil {
			groups[at].titles = append(groups[at].titles, *record.Title)
		}
	}

	return groups
}

func (p *Panel[U]) recordsOf(ctx context.Context, group *outcomeGroup) string {
	if len(group.titles) != group.count {
		return strconv.Itoa(group.count)
	}
	if group.count <= maxNamedRecords {
		return strings.Join(group.titles, ", ")
	}

	return p.trans(ctx, "bulk_actions.records_and_more", map[string]string{
		"records": strings.Join(group.titles[:maxNamedRecords], ", "),
		"more":    strconv.Itoa(group.count - maxNamedRecords),
	})
}

func (p *Panel[U]) bulkSummary(ctx context.Context, label string, deletes bool, outcomes []schema.RecordOutcome, success, failure string) *Notification {
	succeeded := 0
	for _, record := range outcomes {
		if record.Outcome == schema.OutcomeSucceeded {
			succeeded++
		}
	}
	skipped := len(outcomes) - succeeded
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
	for _, g := range outcomeGroups(outcomes) {
		key := map[schema.Outcome]string{schema.OutcomeFailed: "bulk_actions.failed", schema.OutcomeNotAttempted: "bulk_actions.not_attempted"}[g.outcome]
		if key == "" {
			key = "bulk_actions.skipped"
		}
		if g.reason != "" {
			key += "_because"
		}
		// The message ends the sentence that a policy's denial is.
		reason := strings.TrimSuffix(g.reason, ".")
		reasons = append(reasons, p.trans(ctx, key, map[string]string{"records": p.recordsOf(ctx, g), "reason": reason}))
	}
	if len(reasons) > 0 {
		notification.Body(strings.Join(reasons, " "))
	}

	return notification
}

type formActionRun struct {
	Action string         `json:"action"`
	Key    string         `json:"key"`
	State  map[string]any `json:"state"`
}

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
	answer := schema.FormActionResult{FormStatePatch: reach.patch(patch)}
	if result != nil && (result.Download != nil || result.Leads != bind.LeadsVisit) {
		return answer, errors.New("this action can only visit a page: a full page load, a new tab or a download needs a page's action")
	}
	if result != nil && result.DataErr != nil {
		return answer, fmt.Errorf("the action's data doesn't encode: %w", result.DataErr)
	}
	if result != nil {
		notification := result.Notification
		if toast := p.toastOf(r, result); toast != nil {
			notification = &toast.toast
		}
		if notification != nil {
			shown := *notification
			shown.IconNodes = icons.Of(shown)
			answer.Notification = &shown
		}
		if result.Redirect != "" {
			answer.Redirect = &result.Redirect
		}
	}

	return answer, nil
}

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

func requiresVersion(action *bind.Action) bool {
	return action.Schema.RequiresVersion != nil && *action.Schema.RequiresVersion
}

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

func denialOf(err error) (*auth.Denial, error) {
	if denial, ok := errors.AsType[*auth.Denial](err); ok {
		return denial, nil
	}

	return nil, err
}

func denialMessage(denial *auth.Denial) (string, bool) {
	if denial.Status != http.StatusForbidden || denial.Message == "" || denial.Message == auth.Allow(false).Error() {
		return "", false
	}

	return denial.Message, true
}

func (pg *resourcePages[U]) prepare(r *web.Request, action *bind.Action) (any, error) {
	input, err := action.Prepare(r)
	if err != nil {
		return nil, err
	}

	return pg.withSelection(r, action, input, checkChosen(r, pg.resource, action.Inputs, input))
}

// checkChosen refuses a record that the form's select of the same column wouldn't offer the user.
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

func formSelect(form []bind.Input, field bind.Input) (bind.Input, bool) {
	for _, input := range form {
		if input.Field.Column == field.Field.Column && input.Related == field.Related && input.Exists != nil && input.Link == nil {
			return input, true
		}
	}

	return bind.Input{}, false
}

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

// A record that the user may not choose has no label.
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

type modalSelect struct {
	action, column string
	related        reflect.Type
	inForm         bool
}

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

// A modal's select takes its policy and its scope from the form's select that stands for it, so one without is refused.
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
