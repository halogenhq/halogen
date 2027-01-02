package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"net/url"
	"path"
	"slices"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/crypt"
	"go.laravel.com/db"
	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/rate"
	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/internal/safeurl"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

func (r *resource) lockRecord(ctx context.Context, record any) (any, error) {
	return r.records.lockRecord(ctx, r, record)
}

func (tableRecords) lockRecord(ctx context.Context, r *resource, record any) (any, error) {
	key, err := model.RouteKey(record, r.resolved.keyColumn)
	if err != nil {
		return nil, err
	}
	current, err := lockedInTransaction(ctx, r.includingTrash(ctx).Where(r.resolved.keyColumn, "=", key)).First(ctx)
	if err != nil {
		return nil, err
	}

	return current, r.loadRelated(ctx, current)
}

// Outside a transaction a lock ends with its own statement, and still asks the database user for UPDATE.
func lockedInTransaction(ctx context.Context, query rows.Rows) rows.Rows {
	if !db.InTransaction(ctx) {
		return query
	}

	return query.LockForUpdate()
}

func (r *resource) findLocked(ctx context.Context, key string) (any, error) {
	return r.records.findLocked(ctx, r, key)
}

func (tableRecords) findLocked(ctx context.Context, r *resource, key string) (any, error) {
	record, err := lockedInTransaction(ctx, r.includingTrash(ctx)).FromRouteBy(ctx, key, r.resolved.routeKey)
	if err != nil {
		return nil, err
	}

	return record, r.loadRelated(ctx, record)
}

func (r *resource) matchingKeys(ctx context.Context, query schema.TableQuery, except []string, most int) ([]string, bool, error) {
	left := make(map[string]bool, len(except))
	for _, key := range except {
		left[key] = true
	}
	if len(left) > most {
		return nil, false, nil
	}
	builder, err := r.matching(ctx, query)
	if err != nil {
		return nil, false, err
	}
	// One record more than most past those that except can hold tells
	// whether the selection fits.
	records, err := builder.OrderByDirection(r.resolved.keyColumn, db.Asc).Limit(most+len(left)+1).Reading(ctx, r.resolved.routeKey)
	if err != nil {
		return nil, false, err
	}
	keys := []string{}
	for _, record := range records {
		key, err := r.routeKeyOf(record)
		if err != nil {
			return nil, false, err
		}
		if !left[key] {
			keys = append(keys, key)
		}
	}

	return keys, len(keys) <= most, nil
}

func (pg *resourcePages) placed(place actionPlace) []bind.ActionItem {
	placed := pg.resource.boundActions(place)
	if added := pg.panel.addedTo(pg.resource); added != nil && pg.manager == nil {
		placed = slices.Concat(placed, added.actions[place])
	}
	if pg.readOnly {
		return withoutWrites(placed)
	}

	return placed
}

func (pg *resourcePages) recordAction(name string) (*bind.Action, bool) {
	for _, place := range []actionPlace{placeRecord, placeEditHeader, placeViewHeader} {
		if action, ok := findAction(pg.placed(place), name); ok && action.Kind != bind.ActionPage {
			return action, true
		}
	}

	if pg.resource != nil && pg.resource.hasSoftDeletes() && !pg.readOnly && name == "restore" {
		return bind.NewBuiltinAction(bind.BuiltinRestore, bind.ActionRecord), true
	}
	return nil, false
}

func (pg *resourcePages) recordLessAction(name string) (*bind.Action, bool) {
	for _, place := range []actionPlace{placeIndexHeader, placeCreateHeader, placeEditHeader, placeViewHeader, placeToolbar} {
		// Export and Import open their dialogs, which post to their own routes.
		if action, ok := findAction(pg.placed(place), name); ok && action.Kind == bind.ActionPage && action.Builtin != bind.BuiltinExport && action.Builtin != bind.BuiltinImport {
			return action, true
		}
	}

	return nil, false
}

func (pg *resourcePages) recordLessStates(r *web.Request, places ...actionPlace) (map[string]schema.RecordActionState, error) {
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
func (pg *resourcePages) authorizeAction(r *web.Request, action *bind.Action, record any) error {
	if action.Builtin == bind.BuiltinReplicate {
		if pg.resource == nil {
			return auth.DenyAsNotFound()
		}
		return pg.authorizeReplicate(r, record)
	}
	// A page's action runs through pages of no resource.
	if pg.resource != nil {
		switch action.Builtin {
		case bind.BuiltinView:
			return pg.authorizeViewPage(r, record)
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

// A policy without Replicate leaves a copy to its View and its Create.
func (pg *resourcePages) authorizeReplicate(r *web.Request, record any) error {
	if err := pg.authorize(r, schema.RecordAbilityView, record); err != nil {
		return err
	}
	if err := pg.decisions.of(nil, "create", func() error { return pg.resource.authorizeCreate(r) }); err != nil {
		return err
	}

	return pg.decisions.of(record, "replicate", func() error {
		return pg.resource.asks(r, "replicate", pg.resource.policy.replicate, record)
	})
}

func (pg *resourcePages) actionState(r *web.Request, action *bind.Action, record any) (*schema.RecordActionState, error) {
	state, err := pg.triggerState(r, action, record)
	if state == nil || err != nil {
		return state, err
	}
	if action.Style != nil && record != nil {
		style := action.Style(r, record)
		state.Label, state.Icon, state.Color, state.Badge = style.Label, style.Icon, style.Color, style.Badge
		// A denial's message tells why the trigger is off.
		if state.Tooltip == nil {
			state.Tooltip = style.Tooltip
		}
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
			if badge := shownBadge(ctx, action.CountBadge); badge != nil {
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
func (pg *resourcePages) triggerState(r *web.Request, action *bind.Action, record any) (*schema.RecordActionState, error) {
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
		return deniedState(denial, action.Denied, action.Text(r.Context(), "deniedMessage", action.DeniedMessage)), nil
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

func (pg *resourcePages) actionStates(r *web.Request, items []bind.ActionItem, record any) (map[string]schema.RecordActionState, error) {
	states := map[string]schema.RecordActionState{}
	for _, action := range bind.Actions(items) {
		state, err := pg.actionState(r, action, record)
		if err != nil {
			return nil, err
		}
		if state == nil {
			continue
		}
		if pg.takesVersion(action) {
			if state.Version, err = pg.shownVersion(r, action, record); err != nil {
				return nil, err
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

// editStates are the states of the edit page's header, whose Delete carries the version that the page shows.
func (pg *resourcePages) editStates(r *web.Request, record any) (map[string]schema.RecordActionState, error) {
	states, err := pg.actionStates(r, pg.placed(placeEditHeader), record)
	if err != nil || !pg.resource.checksVersion() {
		return states, err
	}
	for _, action := range bind.Actions(pg.placed(placeEditHeader)) {
		state, ok := states[action.Schema.Name]
		if !ok || action.Builtin != bind.BuiltinDelete {
			continue
		}
		if state.Version, err = pg.shownVersion(r, action, record); err != nil {
			return nil, err
		}
		states[action.Schema.Name] = state
	}

	return states, nil
}

func (pg *resourcePages) bulkNames(r *web.Request, record any) ([]string, error) {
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

func (pg *resourcePages) allows(r *web.Request, action *bind.Action, record any) (bool, error) {
	if (action.Visible != nil && !action.Visible(r, record)) || (action.Disabled != nil && action.Disabled(r, record)) {
		return false, nil
	}

	return isAllowed(pg.authorizeAction(r, action, record))
}

func (pg *resourcePages) recordURL(r *web.Request, builtin bind.Builtin, record any) (string, error) {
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

func (pg *resourcePages) action(r *web.Request) *web.Response {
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
	if answer := pg.asked(r, action); answer != nil {
		return answer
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
		return pg.delete(r, trace, action, record)
	case bind.BuiltinReplicate:
		return pg.replicate(r, trace, action, record)
	}

	return pg.answerOnRecord(r, action, key, record)
}

type pendingDownload struct {
	Owner string `json:"owner"`
	// The address that the link is under, which names what the action runs on.
	Path     string                    `json:"path"`
	Action   string                    `json:"action"`
	Input    map[string]jsontext.Value `json:"input"`
	Version  string                    `json:"version,omitzero"`
	Keys     []string                  `json:"keys,omitzero"`
	Versions map[string]string         `json:"versions,omitzero"`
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

// The link is beside the address of the run that it is for: /{record}/action-downloads/{token} for one on a record,
// /actions/downloads/{token} or /bulk-actions/downloads/{token} for one on no record or on a selection.
func pendDownload(r *web.Request, run actionRun) *web.Response {
	at := path.Dir(r.URL.EscapedPath())
	if run.action.Kind == bind.ActionRecord {
		at = path.Dir(at) + "/action-downloads"
	} else {
		at += "/downloads"
	}
	token := str.Random(40)
	sealed, err := crypt.Encrypt(r, pendingDownload{
		Owner: auth.ID(r), Path: at, Action: r.PathValue("action"), Input: keptValues(run.action.Inputs, run.values), Version: run.version, Keys: run.on.keys, Versions: run.versions,
	})
	if err == nil {
		err = cache.Put(r, downloadKey(token), sealed, downloadLifetime)
	}
	if err != nil {
		return web.Fail(err)
	}
	location, err := urls.TemporarySignedURL(r, at+"/"+token, downloadLifetime, nil)
	if err != nil {
		return web.Fail(err)
	}

	return inertia.Location(location)
}

// The link works once, for the user who ran the action, and what it runs is authorized and throttled again.
func claimDownload(r *web.Request) (pendingDownload, error) {
	if !r.HasValidSignature() {
		return pendingDownload{}, web.Errorf(http.StatusForbidden, "Forbidden")
	}
	key := downloadKey(r.PathValue("token"))
	sealed, _, err := cache.Get[string](r, key)
	if err != nil {
		return pendingDownload{}, err
	}
	pending, err := crypt.Decrypt[pendingDownload](r, sealed)
	if err != nil || pending.Owner != auth.ID(r) || pending.Path != path.Dir(r.URL.EscapedPath()) {
		return pendingDownload{}, web.Errorf(http.StatusNotFound, "Not Found")
	}

	return pending, claimOnce(r, key, downloadLifetime)
}

// download runs the action that pending waits to run.
func (pg *resourcePages) download(r *web.Request, action *bind.Action, pending pendingDownload, on func(run actionRun) actionRun) (runAnswer, error) {
	run, err := pg.prepare(r, on(actionRun{
		action: action, values: pending.Input, version: pending.Version, versions: pending.Versions, session: upload.SessionOf(r), batch: str.ULID(), confirmed: true, isLink: true,
	}))
	if err != nil {
		return runAnswer{}, err
	}

	return pg.run(r, run)
}

// answerFile answers with the file of a run, or goes back with the toast that says why it made none.
func (p *panel) answerFile(r *web.Request, result *bind.Result) *web.Response {
	switch {
	case result != nil && result.Download != nil:
		return web.StreamDownload(result.Download.Name, result.Download.Write)
	case result == nil || result.Notification == nil && result.Partial == nil:
		return web.Fail(errors.New("a download action answered without a file: return action.Download, or a toast that says why"))
	}

	return p.respond(r, result)
}

func (pg *resourcePages) resourceDownload(r *web.Request) *web.Response {
	return pg.downloadAlone(r, pg.recordLessAction, func(action *bind.Action, _ string) runPlace {
		return onResource(pg.resource.Labels().Slug, action.Schema.Name)
	})
}

func (pg *resourcePages) actionDownload(r *web.Request) *web.Response {
	key := r.PathValue("record")
	pending, err := claimDownload(r)
	if err != nil {
		return web.Fail(err)
	}
	action, ok := pg.recordAction(pending.Action)
	if !ok || !action.Downloads {
		return web.Abort(http.StatusNotFound)
	}
	record, err := pg.resource.find(r, key)
	if err != nil {
		return web.Fail(err)
	}
	if err := pg.offers(r, action, record); err != nil {
		return web.Fail(err)
	}
	if err := pg.throttleRun(r, action, key); err != nil {
		return web.Fail(err)
	}
	ran, err := pg.download(r, action, pending, func(run actionRun) actionRun { return run.onRecord(key, record) })
	if err != nil {
		return pg.actionFailed(r, err)
	}

	return pg.panel.answerFile(r, ran.result)
}

// downloadAlone answers the link of an action that takes no record, which find finds and which runs at its place.
func (pg *resourcePages) downloadAlone(r *web.Request, find func(name string) (*bind.Action, bool), at func(action *bind.Action, sent string) runPlace) *web.Response {
	pending, err := claimDownload(r)
	if err != nil {
		return web.Fail(err)
	}
	action, ok := find(pending.Action)
	if !ok || !action.Downloads {
		return web.Abort(http.StatusNotFound)
	}
	if err := pg.offers(r, action, nil); err != nil {
		return web.Fail(err)
	}
	place := at(action, pending.Action)
	if err := pg.throttle(r, action.RateLimit, place.scope); err != nil {
		return web.Fail(err)
	}
	ran, err := pg.download(r, action, pending, func(run actionRun) actionRun { return run.at(place) })
	if err != nil {
		return pg.actionFailed(r, err)
	}

	return pg.panel.answerFile(r, ran.result)
}

func (pg *resourcePages) bulkDownload(r *web.Request) *web.Response {
	if err := pg.resource.authorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	pending, err := claimDownload(r)
	if err != nil {
		return web.Fail(err)
	}
	action, ok := findAction(pg.placed(placeToolbar), pending.Action)
	if !ok || action.Kind != bind.ActionBulk || !action.Downloads {
		return web.Abort(http.StatusNotFound)
	}
	if err := pg.throttleRun(r, action, ""); err != nil {
		return web.Fail(err)
	}
	ran, err := pg.download(r, action, pending, func(run actionRun) actionRun { return run.onKeys(pending.Keys) })
	if err != nil {
		return web.Fail(err)
	}
	if !slices.ContainsFunc(ran.outcomes, isLeft) {
		return pg.panel.answerFile(r, ran.result)
	}
	if err := pg.bulkToast(r, action, ran.outcomes); err != nil {
		return web.Fail(err)
	}

	return web.Back()
}

func isLeft(outcome schema.RecordOutcome) bool {
	return outcome.Outcome != schema.OutcomeSucceeded
}

// linkToFile sends the browser to the file of the selected records that the user may take, with a toast of those that it
// leaves out.
func (pg *resourcePages) linkToFile(r *web.Request, run actionRun, keys []string) *web.Response {
	outcomes, taken, err := pg.chosen(r, run, keys)
	if err != nil {
		return web.Fail(err)
	}
	if len(taken) == 0 || len(taken) < len(keys) {
		if err := pg.bulkToast(r, run.action, outcomes); err != nil {
			return web.Fail(err)
		}
	}
	if len(taken) == 0 {
		return web.Back()
	}
	kept := make([]string, 0, len(taken))
	for _, i := range slices.Sorted(maps.Keys(taken)) {
		kept = append(kept, keys[i])
	}

	return pendDownload(r, run.onKeys(kept))
}

// No transaction holds the run: the action opens its own when its writes need one.
func (pg *resourcePages) resourceAction(r *web.Request) *web.Response {
	action, ok := pg.recordLessAction(r.PathValue("action"))
	if !ok {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	if err := pg.refuseReadOnly(r, action.Schema.Name, runNoRecord); err != nil {
		return web.Fail(err)
	}

	return pg.answerAlone(r, action, onResource(pg.resource.Labels().Slug, action.Schema.Name))
}

func (pg *resourcePages) delete(r *web.Request, trace trace, action *bind.Action, record any) *web.Response {
	var writes *resource
	err := trace.authorize(r, func(r *web.Request) (err error) {
		writes, err = pg.writes(r, record, schema.RecordAbilityDelete)
		return err
	})
	if err != nil {
		return web.Fail(err)
	}
	version, err := pg.namedVersion(r, action, record)
	if err != nil {
		return web.Fail(err)
	}
	err = trace.write(r, func(r *web.Request) error {
		return pg.deleteLocked(r, writes, action, record, version)
	})
	if err != nil {
		return pg.actionFailed(r, err)
	}
	if err := pg.deletedToast(r, r.PathValue("record"), record); err != nil {
		return web.Fail(err)
	}

	return pg.leaveRecord(r)
}

func (pg *resourcePages) leaveRecord(r *web.Request) *web.Response {
	list, err := pageURL(r, pg.resource, "index", "")
	if err != nil {
		return web.Fail(err)
	}

	return web.Redirect(keepListQuery(list, r.Referer()))
}

// editWrite is the SaveFunc of the built-in Edit, whose modal the save is of, or nil for the resource's own save.
func (pg *resourcePages) editWrite() func(ctx context.Context, record any, values db.Values) error {
	for _, action := range bind.Actions(pg.placed(placeRecord)) {
		if action.Builtin == bind.BuiltinEdit && action.Save != nil {
			return action.Save
		}
	}

	return nil
}

// What the action's modal reads before a run, which alone needs a recent password confirmation.
func (pg *resourcePages) shows(r *web.Request, action *bind.Action, record any) error {
	if (action.Visible != nil && !action.Visible(r, record)) || (action.Disabled != nil && action.Disabled(r, record)) {
		return web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return pg.authorizeAction(r, action, record)
}

func (pg *resourcePages) offers(r *web.Request, action *bind.Action, record any) error {
	return pg.panel.accounts.CheckAction(r, action.Schema, pg.shows(r, action, record), asksOnly(r))
}

func (pg *resourcePages) runTransaction(r *web.Request, action *bind.Action, locks bool, run func(r *web.Request) error) error {
	if action.WithoutTransactions {
		return run(r)
	}
	// A store's record has no row to lock.
	if !locks || pg.resource != nil && pg.resource.isStored() {
		return pg.transaction(r, run)
	}

	return db.Transaction(r, func(ctx context.Context) error { return run(r.WithContext(ctx)) })
}

// The record as the last write left it, whose row the run's transaction locks, and which is offered the action again.
func (pg *resourcePages) current(ctx *web.Request, action *bind.Action, record any, sent string) (any, error) {
	compared := sent != ""
	if pg.resource.isStored() && !action.Undoable && !compared {
		return record, nil
	}
	current, err := pg.resource.lockRecord(ctx, record)
	if err != nil {
		return nil, err
	}
	if !compared {
		return current, pg.offers(ctx, action, current)
	}
	if err := pg.sameRun(ctx, action, current, sent); err != nil {
		return nil, err
	}

	return current, pg.offers(ctx, action, current)
}

// runVersion is the version that a page shows for a run of action on record: the form's for a Delete, which takes the
// related records along, and the record's own for another.
func (pg *resourcePages) runVersion(ctx context.Context, action *bind.Action, record any) (schema.StoredVersion, error) {
	if action.Builtin == bind.BuiltinDelete {
		return pg.resource.formVersion(ctx, record)
	}

	return pg.resource.recordVersion(ctx, record)
}

func (pg *resourcePages) shownVersion(ctx context.Context, action *bind.Action, record any) (*schema.RecordVersion, error) {
	version, err := pg.runVersion(ctx, action, record)
	if err != nil {
		return nil, err
	}
	tag, err := pg.resource.tagged(record, version)

	return &tag, err
}

// sameRun refuses a run over a version that record no longer has.
func (pg *resourcePages) sameRun(ctx context.Context, action *bind.Action, record any, sent string) error {
	version, err := pg.runVersion(ctx, action, record)
	if err != nil || version.String() == sent {
		return err
	}
	label := pg.resource.Labels().In(ctx).ModelLabel
	message := pg.panel.trans(ctx, "actions.changed_since_opened", map[string]string{"label": label})

	return &changedVersion{cause: web.Errorf(http.StatusConflict, "%s", message)}
}

// takesVersion reports whether the pages' runs of action carry their records' versions.
func (pg *resourcePages) takesVersion(action *bind.Action) bool {
	return requiresVersion(action) && pg.resource.checksVersion()
}

// versionToRun returns the version at which the request runs action on record. One that the record has left is refused
// before the modal's input is read, and compared again on the locked record.
func (pg *resourcePages) versionToRun(r *web.Request, action *bind.Action, record any) (string, error) {
	if precognitionOf(r) != nil {
		return "", nil
	}
	version, err := pg.namedVersion(r, action, record)
	if err != nil || version == "" {
		return "", err
	}

	return version, pg.sameRun(r, action, record, version)
}

// namedVersion returns the version that the request names for a run of action on record: "" for any, which an action that
// requires no version may leave out.
func (pg *resourcePages) namedVersion(r *web.Request, action *bind.Action, record any) (string, error) {
	named := r.Header.Get("If-Match")
	if strings.TrimSpace(named) == "" && !requiresVersion(action) {
		return "", nil
	}

	return pg.resource.expected(named, record)
}

func (pg *resourcePages) actionFailed(r *web.Request, err error) *web.Response {
	status := web.StatusOf(err)
	kept := []int{http.StatusForbidden, http.StatusNotFound, http.StatusUnprocessableEntity, http.StatusPreconditionRequired, http.StatusTooManyRequests, http.StatusLocked}
	if status < http.StatusBadRequest || status >= http.StatusInternalServerError || slices.Contains(kept, status) {
		return web.Fail(err)
	}
	NewNotification(web.PublicMessage(r, err)).Status(schema.StatusDanger).send(r)

	return web.Back()
}

func (p *panel) respond(r *web.Request, result *bind.Result) *web.Response {
	return p.respondSending(r, result, nil)
}

func (p *panel) respondSending(r *web.Request, result *bind.Result, send func(ctx context.Context) error) *web.Response {
	if result == nil {
		return web.Back()
	}
	if result.Download != nil {
		return web.Fail(errUndeclaredDownload)
	}
	if result.DataErr != nil {
		return web.Fail(fmt.Errorf("the action's data doesn't encode: %w", result.DataErr))
	}
	if result.Leads != bind.LeadsVisit && !safeurl.IsSafe(result.Redirect) {
		return web.Fail(fmt.Errorf("an action can't lead to %q: only to a relative URL, or one whose scheme is http, https, mailto or tel", result.Redirect))
	}
	if err := flashRevealed(r, result); err != nil {
		return web.Fail(err)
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
func (p *panel) toastOf(ctx context.Context, result *bind.Result) *Notification {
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

// throttleRun counts a run of an action of the resource, on the record of key alone where it runs on one. It counts the
// run before its input is checked, so that what a refused input says of the records is limited too.
func (pg *resourcePages) throttleRun(r *web.Request, action *bind.Action, key string) error {
	scope := pg.resource.Labels().Slug + "|" + action.Schema.Name
	if key != "" {
		scope += "|" + key
	}

	return pg.throttle(r, action.RateLimit, scope)
}

func (pg *resourcePages) throttle(r *web.Request, limit *bind.RateLimit, scope string) error {
	if limit == nil {
		return nil
	}
	_, err := rate.Attempt(r, "halogen.action:"+panelOf(r)+"|"+scope+"|"+auth.ID(r), limit.Limit)
	if tooMany, ok := errors.AsType[*rate.TooManyAttemptsError](err); ok {
		if limit.Notification != nil {
			if sent := (&Notification{toast: limit.Notification(r, tooMany.RetryAfter)}).Send(r); sent != nil {
				return sent
			}
			return err
		}
		seconds := strconv.FormatInt(wholeSeconds(tooMany.RetryAfter), 10)
		NewNotification(pg.panel.trans(r, "actions.throttled.title", nil)).
			Body(pg.panel.trans(r, "actions.throttled.body", map[string]string{"seconds": seconds})).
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

// expected returns the version at which a run of an action that requires them runs on each of keys: none for *, and one
// that no record has for a record that the request leaves out.
func (run bulkRun) expected(keys []string) (map[string]string, error) {
	if run.Versions == nil {
		return nil, errVersionMissing
	}
	versions := make(map[string]string, len(keys))
	for _, key := range keys {
		named, _ := run.Versions[key].(string)
		version, err := expectedVersion(named, key)
		if err != nil {
			version = noVersion
		}
		if version != "" {
			versions[key] = version
		}
	}

	return versions, nil
}

// Each record runs in its own transaction, and one that the user may not run on is rejected alone.
func (pg *resourcePages) bulkAction(r *web.Request) *web.Response {
	action, ok := findAction(pg.placed(placeToolbar), r.PathValue("action"))
	if !ok || action.Kind != bind.ActionBulk || action.Builtin == bind.BuiltinExport {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	if err := pg.refuseReadOnly(r, action.Schema.Name, runSelection); err != nil {
		return web.Fail(err)
	}
	// The outcomes name records, whichever way they were selected.
	if err := pg.resource.authorizeViewAny(r); err != nil {
		return web.Fail(err)
	}
	if err := pg.authorizeKey(r, action.Builtin); err != nil {
		return web.Fail(err)
	}
	if asksOnly(r) {
		return pg.asked(r, action)
	}
	if err := pg.panel.accounts.CheckAction(r, action.Schema, nil, false); err != nil {
		return web.Fail(err)
	}
	selection, err := r.Bind[bulkRun]()
	if err == nil {
		err = selection.check()
	}
	if err != nil {
		return web.Fail(err)
	}
	if selection.All && pg.takesVersion(action) {
		NewNotification(pg.panel.trans(r, "bulk_actions.requires_selection", nil)).Status(schema.StatusDanger).send(r)
		return web.Back()
	}
	keys, err := pg.selected(r, selection, isQueued(action))
	if err != nil {
		return web.Fail(err)
	}
	if keys == nil {
		return web.Back()
	}
	var versions map[string]string
	if pg.takesVersion(action) && precognitionOf(r) == nil {
		if versions, err = selection.expected(keys); err != nil {
			return web.Fail(err)
		}
	}
	// A run that waits for its link counts as the link runs it.
	if !pg.waitsForLink(action) {
		if err := pg.throttleRun(r, action, ""); err != nil {
			return web.Fail(err)
		}
	}
	run, err := sentRun(r, action)
	if err == nil {
		run, err = pg.prepare(r, run)
	}
	if err != nil {
		return web.Fail(err)
	}
	run.versions, run.batch = versions, str.ULID()
	if isQueued(action) {
		return pg.queue(r, run, queuedBulk, keys)
	}
	if pg.waitsForLink(action) {
		return pg.linkToFile(r, run, keys)
	}
	ctx, tell := gather(pg.collectUndo(r, action))
	defer tell()
	r = r.WithContext(ctx)
	ran, err := pg.run(r, run.onKeys(keys))
	if err != nil {
		return web.Fail(err)
	}
	if ran.result != nil && ran.result.Download != nil {
		if err := pg.flashFile(r, ran.result, pg.resource.originAt(r, pg.panel)); err != nil {
			return web.Fail(err)
		}
		// A file shows no toast, unless it lacks some of the records.
		if slices.ContainsFunc(ran.outcomes, isLeft) {
			ran.result = nil
		}
	}
	if ran.result != nil {
		// Revealed values show no toast either, unless they lack some of the records.
		if ran.result.Revealed != nil && ran.result.Notification == nil && slices.ContainsFunc(ran.outcomes, isLeft) {
			return pg.panel.respondSending(r, ran.result, func(context.Context) error { return pg.bulkToast(r, action, ran.outcomes) })
		}
		return pg.panel.respond(r, ran.result)
	}
	if err := pg.bulkToast(r, action, ran.outcomes); err != nil {
		return web.Fail(err)
	}

	return web.Back()
}

func (pg *resourcePages) runEach(r *web.Request, trace trace, run actionRun, keys []string) []schema.RecordOutcome {
	outcomes := make([]schema.RecordOutcome, 0, len(keys))
	run.detached = &[]string{}
	deadline := time.Now().Add(inRequestBudget)
	for at, key := range keys {
		if run.queued && isTimedOut(r) || !run.queued && time.Now().After(deadline) {
			reason := pg.panel.trans(r, "actions.queued.out_of_time", nil)
			for _, key := range keys[at:] {
				outcomes = append(outcomes, schema.RecordOutcome{Key: key, Outcome: schema.OutcomeNotAttempted, Reason: &reason})
			}
			break
		}
		if run.keep != nil {
			run.keep(outcomes, key)
		}
		var title *string
		detached := *run.detached
		err := trace.write(r, func(r *web.Request) error {
			return pg.runTransaction(r, run.action, pg.lockForRun(run.action), func(r *web.Request) (err error) {
				*run.detached = detached
				title, err = pg.runOn(r, run, key)
				return err
			})
		})
		if err != nil {
			*run.detached = detached
		}
		if err != nil && run.queued && isTimedOut(r) {
			outcomes = append(outcomes, pg.panel.outOfTime(r, key))
			continue
		}
		outcomes = append(outcomes, pg.outcomeOf(r, key, title, err))
	}
	// The records are detached already, so a log that fails is no failure of the run.
	if err := pg.tellLinks(r, nil, *run.detached); err != nil {
		r.Report(err)
	}

	return outcomes
}

// Each record has a savepoint: a rejected one keeps its values alone, and any other error rolls back the whole run.
func (pg *resourcePages) runAtomic(r *web.Request, trace trace, run actionRun, keys []string) []schema.RecordOutcome {
	outcomes := make([]schema.RecordOutcome, 0, len(keys))
	failed := ""
	err := trace.write(r, func(r *web.Request) error {
		return db.Transaction(r, func(ctx context.Context) error {
			r := r.WithContext(ctx)
			for _, key := range keys {
				var title *string
				err := db.Transaction(r, func(ctx context.Context) (err error) {
					title, err = pg.runOn(r.WithContext(ctx), run, key)
					return err
				})
				outcome := pg.outcomeOf(r, key, title, err)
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

func (pg *resourcePages) selected(r *web.Request, run bulkRun, queued bool) ([]string, error) {
	most := int(pg.resource.declaration().schema.Table.MaxSelectableRecords)
	if queued {
		most = maxQueuedRecords
	}
	refuse := func(message string, replace map[string]string) ([]string, error) {
		NewNotification(pg.panel.trans(r, message, replace)).Status(schema.StatusDanger).send(r)
		return nil, nil
	}
	keys := []string{}
	named := map[string]bool{}
	for _, key := range run.Keys {
		if !named[key] {
			named[key] = true
			keys = append(keys, key)
		}
	}
	fits := len(keys) <= most
	if run.All {
		// A store's records are selected one at a time, never by a query.
		if pg.resource.isStored() {
			return nil, web.Errorf(http.StatusNotFound, "Not Found")
		}
		seen, err := pg.resource.tableFor(r)
		if err != nil {
			return nil, err
		}
		unread, err := seen.list.Unread(r, r.URL.RawQuery)
		if err != nil {
			return nil, err
		}
		// What the list leaves out would widen the run to records that the user didn't select.
		if len(unread) > 0 {
			return refuse("bulk_actions.stale_list", nil)
		}
		keys, fits, err = pg.resource.matchingKeys(r, listQuery(r, seen.list), run.Except, most)
		if err != nil {
			return nil, err
		}
	}
	if !fits {
		return refuse("bulk_actions.too_many", map[string]string{"max": strconv.Itoa(most)})
	}

	return keys, nil
}

type rejected struct {
	message string
}

func (e *rejected) Error() string {
	return e.message
}

// The record's title comes back beside the error, asked before the run, which may change it or who may view the record.
func (pg *resourcePages) runOn(r *web.Request, run actionRun, key string) (*string, error) {
	record, err := pg.resource.findLocked(r, key)
	if web.StatusOf(err) == http.StatusNotFound {
		return nil, &rejected{}
	}
	if err != nil {
		return nil, err
	}
	// A key's type may read a text that isn't how the key is written, such as
	// +7. A selection of both would run on the record twice.
	own, err := pg.resource.routeKeyOf(record)
	if err != nil {
		return nil, err
	}
	if own != key {
		return nil, &rejected{}
	}

	title := pg.titleOf(r, record)

	return title, pg.runOnRecord(r, run, key, record)
}

// refusal is why a run on a selection leaves the record out, or nil for one that it takes.
func (pg *resourcePages) refusal(r *web.Request, run actionRun, key string, record any) (refusal, err error) {
	action := run.action
	if sent, ok := run.versions[key]; ok && requiresVersion(action) {
		version, err := pg.resource.recordVersion(r, record)
		if err != nil {
			return nil, err
		}
		if version.String() != sent {
			return &bind.Skip{Reason: pg.panel.trans(r, "bulk_actions.changed_since_selected", nil)}, nil
		}
	}
	if (action.Visible != nil && !action.Visible(r, record)) || (action.Disabled != nil && action.Disabled(r, record)) {
		return &rejected{}, nil
	}
	denial, err := denialOf(pg.authorizeAction(r, action, record))
	if err != nil {
		return nil, err
	}
	if denial != nil {
		message, _ := denialMessage(denial)
		return &rejected{message: message}, nil
	}

	return nil, nil
}

func (pg *resourcePages) runOnRecord(r *web.Request, run actionRun, key string, record any) error {
	action, batch := run.action, run.batch
	if refusal, err := pg.refusal(r, run, key, record); refusal != nil || err != nil {
		return cmp.Or(err, refusal)
	}
	slug := pg.resource.Labels().Slug
	before := snapshotOf(pg.resource, record)
	switch action.Builtin {
	case bind.BuiltinRestore, bind.BuiltinForceDelete:
		return pg.runRecovery(r, action, record, batch)
	case bind.BuiltinDelete:
		return pg.deleteWithEvent(r, pg.resource, action, record, action.Schema.Name, batch)
	case bind.BuiltinDetach, bind.BuiltinDissociate:
		if action.Builtin == bind.BuiltinDissociate {
			reason, err := pg.resource.formLockReason(r, record)
			if err != nil {
				return err
			}
			if reason != "" {
				return &rejected{message: reason}
			}
		}
		if err := pg.resource.unlink(r, action.Builtin, record); err != nil {
			return err
		}
		if run.detached != nil {
			detached, err := pg.resource.recordKeyOf(record)
			if err != nil {
				return err
			}
			*run.detached = append(*run.detached, fmt.Sprint(detached))
		}
	default:
		if _, err := action.Handle(before.reporting(r), record, run.input); err != nil {
			return err
		}
	}

	return before.dispatch(r, record, slug, key, action.Schema.Name, batch)
}

func (pg *resourcePages) outcomeOf(r *web.Request, key string, title *string, err error) schema.RecordOutcome {
	outcome := schema.RecordOutcome{Key: key, Title: title, Outcome: schema.OutcomeSucceeded}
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
	} else if status := web.StatusOf(err); err != nil && status >= 400 && status < 500 && !db.IsNotFound(err) {
		outcome.Outcome, outcome.Reason = schema.OutcomeFailed, reason(web.PublicMessage(r, err))
	} else if err != nil {
		r.Report(err)
		outcome.Outcome = schema.OutcomeFailed
	}

	return outcome
}

func (pg *resourcePages) titleOf(r *web.Request, record any) *string {
	if pg.namesViewed {
		allowed, err := isAllowed(pg.resource.authorize(r, schema.RecordAbilityView, record))
		if err != nil {
			r.Report(err)
		}
		if !allowed {
			return nil
		}
	}
	title, err := pg.resource.recordTitle(r, record)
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

func (p *panel) recordsOf(ctx context.Context, group *outcomeGroup) string {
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

func (p *panel) bulkSummary(ctx context.Context, label string, deletes bool, outcomes []schema.RecordOutcome, success, failure string) *Notification {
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
	// What the action's modal collected.
	Input map[string]any `json:"input"`
}

func (pg *resourcePages) formAction(r *web.Request) *web.Response {
	var run formActionRun
	if err := r.ValidateInto(&run, validate.Worded(rule.Field(&run.Action, rule.Required, rule.In("create", "update")))...); err != nil {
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
	at := slices.IndexFunc(pg.resource.boundFormActions(), func(action bind.FormAction) bool {
		return action.IsServer() && action.Schema.Name == name
	})
	if at < 0 {
		return web.Abort(http.StatusNotFound)
	}
	action := pg.resource.boundFormActions()[at]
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
	result, err := pg.panel.runFormAction(r, action, reach, run)
	if err == nil {
		err = pg.formActionRan(r, name, record)
	}
	if err != nil {
		// The browser reads the answer itself, and shows a failure's message as a toast.
		return web.Fail(err)
	}

	return web.JSON(result)
}

// What a form action sets reaches the record with the save, so its run's event has no changes: on the edit page's
// record, or on the resource from a create page.
func (pg *resourcePages) formActionRan(r *web.Request, name string, record any) error {
	slug := pg.resource.Labels().Slug
	if record == nil {
		return dispatchWrite(pg.resource.logged(r), onResource(slug, name).ran(panelOf(r), name, auth.ID(r)))
	}
	key, err := pg.resource.recordKeyOf(record)
	if err != nil {
		return err
	}
	title, err := pg.resource.reportedTitle(r, record)
	if err != nil {
		return err
	}

	return dispatchWrite(pg.resource.logged(r), ActionRan{Panel: panelOf(r), Resource: slug, Key: key, Title: title, Action: name, Actor: auth.ID(r)})
}

func (p *panel) runFormAction(r *web.Request, action bind.FormAction, reach reach, run formActionRun) (schema.FormActionResult, error) {
	if err := p.accounts.CheckAction(r, action.Schema.Action, nil, false); err != nil {
		return schema.FormActionResult{}, err
	}
	sent, err := stateOf(run.Input)
	if err != nil {
		return schema.FormActionResult{}, err
	}
	input, err := modalInput(r, actionRun{action: action.Modal, values: sent})
	if err != nil {
		return schema.FormActionResult{}, err
	}
	state, err := stateOf(run.State)
	if err != nil {
		return schema.FormActionResult{}, err
	}
	held, err := reach.state(r, state)
	if err != nil {
		return schema.FormActionResult{}, err
	}
	patch, result, err := action.Handle(r, held, input)
	if err != nil {
		return schema.FormActionResult{}, err
	}
	answer := schema.FormActionResult{FormStatePatch: reach.patch(patch)}
	if result != nil && (result.Download != nil || result.Revealed != nil || result.Leads != bind.LeadsVisit) {
		return answer, errors.New("this action can only visit a page: a full page load, a new tab, a download or values to reveal need a page's action")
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

func (pg *resourcePages) reach(ctx context.Context, operation schema.Operation) (reach, error) {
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

func (pg *resourcePages) formActionStates(r *web.Request, operation schema.Operation, record any) (map[string]schema.RecordActionState, error) {
	states := map[string]schema.RecordActionState{}
	if pg.resource == nil {
		return states, nil
	}
	reach, err := pg.reach(r, operation)
	if err != nil {
		return nil, err
	}
	for _, action := range pg.resource.boundFormActions() {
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
				denied := deniedState(denial, action.Denied, action.DeniedMessage(r))
				if denied == nil {
					continue
				}
				state = *denied
			}
		}
		states[action.Schema.Name] = state
	}

	return states, nil
}

func (r *resource) formInputs() []bind.Input {
	return r.resolved.inputs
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

// It is nil for an action that the denial hides. The fallback words a policy's plain no.
func deniedState(denial *auth.Denial, shown bind.Denied, fallback string) *schema.RecordActionState {
	message, ok := denialMessage(denial)
	if !ok && denial.Status == http.StatusForbidden {
		message, ok = fallback, fallback != ""
	}
	switch {
	case ok && shown == bind.DeniedTooltip:
		return &schema.RecordActionState{Disabled: new(true), Tooltip: &message}
	case ok && shown == bind.DeniedNotification:
		return &schema.RecordActionState{AuthorizationNotification: &message}
	}

	return nil
}

func denialMessage(denial *auth.Denial) (string, bool) {
	if denial.Status != http.StatusForbidden || denial.Message == "" || denial.Message == auth.Allow(false).Error() {
		return "", false
	}

	return denial.Message, true
}
