package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"maps"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// An actionRun is one run of an action, whoever asks for it: a page, a program, a queued job or a download's link.
type actionRun struct {
	action *bind.Action
	// The modal's values by field, as JSON, and the input that prepare makes of them.
	values map[string]jsontext.Value
	input  any
	// The record's own version as the user saw it, or nothing to compare none, and those of a selection's records by key.
	version  string
	versions map[string]string
	// The session that uploaded the files whose tokens the values hold.
	session string
	// What a Precognition request asks to validate, or nil for a run.
	check *validate.Precognition
	// What the events of a selection's records share.
	batch string
	// A job has no request that waits for it.
	queued bool
	// Whether a download's link asks for the run.
	isLink bool
	// Whether another request takes the user's current password, which this run's values then lack.
	confirmed bool
	// Whether a queued run keeps the records' titles from the program that asks for it.
	withoutTitles bool
	// keep stores what the records of a queued run on a selection came to so far, before it runs on another.
	keep func(ended []schema.RecordOutcome, running string)
	// The keys of the records that a run on a selection detached from the manager's owner so far.
	detached *[]string
	// What the run runs on.
	on runsOn
}

// runsOn is what a run runs on: no record at a place, one record, or the records of a selection.
type runsOn struct {
	place *runPlace
	// The record as the request found it, which the run reads again.
	key    string
	record any
	keys   []string
	many   bool
}

// at returns the run on no record at place.
func (run actionRun) at(place runPlace) actionRun {
	run.on = runsOn{place: &place}
	return run
}

// onRecord returns the run on record, whose route key is key.
func (run actionRun) onRecord(key string, record any) actionRun {
	run.on = runsOn{key: key, record: record}
	return run
}

// onKeys returns the run on the records of keys.
func (run actionRun) onKeys(keys []string) actionRun {
	run.on = runsOn{keys: keys, many: true}
	return run
}

// runAnswer is what a run answers: the action's result, and each record's outcome on a selection.
type runAnswer struct {
	result   *bind.Result
	outcomes []schema.RecordOutcome
}

// A bulk run's body holds the modal's input beside the selection.
func inputMember(action *bind.Action) string {
	if action.Kind == bind.ActionBulk {
		return "input"
	}

	return ""
}

// sentRun returns the run of action that the request of its modal asks for.
func sentRun(r *web.Request, action *bind.Action) (actionRun, error) {
	values, err := validate.Values(r)
	if err == nil && inputMember(action) != "" {
		values, err = validate.Members(values[inputMember(action)])
	}

	return actionRun{action: action, values: values, session: upload.SessionOf(r), check: precognitionOf(r)}, err
}

// prepare validates the run's values into its input.
func (pg *resourcePages) prepare(ctx context.Context, run actionRun) (actionRun, error) {
	input, err := modalInput(ctx, run)
	if err != nil {
		return run, err
	}
	run.input, err = pg.withSelection(ctx, run, input)

	return run, err
}

// modalInput validates the run's values as a create of the modal's fields, and returns the action's input that they
// fill. A Precognition request validates what its check names alone.
func modalInput(ctx context.Context, run actionRun) (any, error) {
	action := run.action
	if action.NewInput == nil {
		return nil, nil
	}
	input := action.NewInput()
	if len(action.Inputs) > 0 {
		sent := validate.Form{Inputs: action.Inputs, Operation: schema.OperationCreate, Values: run.values, Asked: run.check}
		if run.confirmed {
			sent.Inputs = withoutCurrentPasswords(action.Inputs)
		}
		checked, err := validate.Check(ctx, sent)
		if err == nil && run.check == nil {
			err = checkCurrentPasswords(ctx, sent.Fields(checked.Validated), run.values)
		}
		if err != nil {
			return nil, err
		}
		if err := checked.Into(input); err != nil {
			return nil, err
		}
	}

	return reflect.ValueOf(input).Elem().Interface(), nil
}

func withoutCurrentPasswords(inputs []bind.Input) []bind.Input {
	return slices.DeleteFunc(slices.Clone(inputs), func(input bind.Input) bool { return input.CurrentPassword })
}

// keptValues returns values, a form's of inputs, as what outlives their request keeps them: without the user's current
// password.
func keptValues(inputs []bind.Input, values map[string]jsontext.Value) map[string]jsontext.Value {
	kept := maps.Clone(values)
	for _, input := range inputs {
		if input.CurrentPassword {
			delete(kept, input.Field.Column)
		}
	}

	return kept
}

// A runPlace is what offers an action that takes no record.
type runPlace struct {
	// What its runs count under.
	scope string
	// What its modal's files are for.
	target files.Target
	// Whether the panel's transaction holds its run.
	transacts bool
	ran       func(panel, action, actor string) writeEvent
	// What a queued run of it runs on, with the path of the page whose header holds it, "" for the panel's own.
	queued queuedKind
	page   string
}

func onResource(slug, action string) runPlace {
	return runPlace{
		scope: slug + "|" + action, target: files.ResourceActionTarget(slug, action), queued: queuedRecordLess,
		ran: func(panel, action, actor string) writeEvent {
			return ResourceActionRan{Panel: panel, Resource: slug, Action: action, Actor: actor}
		},
	}
}

// The browser names an action of a modal's footer after its parent, as publish.preview, which its uploads are for.
func onPage(path string, action *bind.Action, sent string) runPlace {
	return runPlace{
		scope: path + "|" + action.Schema.Name, target: files.PageActionTarget(path, sent), transacts: true,
		queued: queuedPage, page: path,
		ran: func(panel, action, actor string) writeEvent {
			return PageActionRan{Panel: panel, Page: path, Action: action, Actor: actor}
		},
	}
}

func onPanel(scope string) runPlace {
	return runPlace{scope: scope, transacts: true, ran: func(panel, action, actor string) writeEvent {
		return PanelActionRan{Panel: panel, Action: action, Actor: actor}
	}}
}

// run runs the action of run on what it runs on, for a page, a program, a queued job and a download's link alike: on no
// record at its place, on one record as the last write left it, or on the records of a selection, together, as one or
// each on its own.
func (pg *resourcePages) run(r *web.Request, run actionRun) (runAnswer, error) {
	ran, err := pg.runOnIts(r, run)
	if err != nil || ran.result == nil {
		return ran, err
	}
	if ran.result.Revealed != nil && !run.action.Reveals {
		return runAnswer{}, errUndeclaredReveal
	}
	if ran.result.Download == nil {
		return ran, nil
	}
	if !run.action.Downloads {
		return runAnswer{}, errUndeclaredDownload
	}
	ran.result.Download.IsOpenable = run.action.Openable

	return ran, nil
}

// The modal's files are stored before the action runs, and settle with its outcome.
func (pg *resourcePages) runOnIts(r *web.Request, run actionRun) (runAnswer, error) {
	on := run.on
	if on.many {
		trace := newTrace(pg.resource, run.action.Schema.Name)
		switch {
		case run.action.HandleCollection != nil:
			outcomes, result, err := pg.collect(r, trace, run, on.keys)
			return runAnswer{result: result, outcomes: outcomes}, err
		case run.action.Atomic:
			return runAnswer{outcomes: pg.runAtomic(r, trace, run, on.keys)}, nil
		}
		return runAnswer{outcomes: pg.runEach(r, trace, run, on.keys)}, nil
	}
	var target files.Target
	if on.place != nil {
		target = on.place.target
	} else {
		target = files.ResourceActionTarget(pg.resource.Labels().Slug, run.action.Schema.Name)
	}
	input, stored, err := storeActionFiles(r, run, target)
	if err != nil {
		return runAnswer{}, err
	}
	run.input = input
	r, stored = takingUploads(r, run, target, stored)
	// The action may write the stored files before it fails.
	hold := func(r *web.Request) { stored.Hold(r) }
	var result *bind.Result
	if on.place != nil {
		result, err = pg.runAlone(r, run, *on.place, hold)
	} else {
		result, err = pg.runOnOne(r, run, hold)
	}
	stored.Settle(r, err)
	if err != nil {
		return runAnswer{}, err
	}

	return runAnswer{result: result}, nil
}

// runAlone runs an action that takes no record at place.
func (pg *resourcePages) runAlone(r *web.Request, run actionRun, place runPlace, hold func(r *web.Request)) (*bind.Result, error) {
	var result *bind.Result
	handle := func(r *web.Request) error {
		hold(r)
		var err error
		if result, err = run.action.Handle(r, nil, run.input); err != nil {
			return err
		}
		return dispatchWrite(pg.resource.logged(r), place.ran(panelOf(r), run.action.Schema.Name, auth.ID(r)))
	}
	var err error
	// A file is written once the transaction would be over.
	if place.transacts && !run.action.Downloads {
		err = pg.runTransaction(r, run.action, false, handle)
	} else {
		err = handle(r)
	}

	return result, err
}

// answerAlone answers the request for a run of an action that takes no record at place.
func (pg *resourcePages) answerAlone(r *web.Request, action *bind.Action, place runPlace) *web.Response {
	if err := pg.offers(r, action, nil); err != nil {
		return web.Fail(err)
	}
	if answer := pg.asked(r, action); answer != nil {
		return answer
	}
	// A run that waits for its link counts as the link runs it.
	if !pg.waitsForLink(action) {
		if err := pg.throttle(r, action.RateLimit, place.scope); err != nil {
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
	if isQueued(action) && place.queued != "" {
		return pg.queueAlone(r, run, place)
	}
	if pg.waitsForLink(action) {
		return pendDownload(r, run)
	}
	ran, err := pg.run(r, run.at(place))
	if err != nil {
		return pg.actionFailed(r, err)
	}
	result := ran.result
	at := originOf(r, pg.panel, place.page)
	if pg.resource != nil {
		at = pg.resource.originAt(r, pg.panel)
	}
	if err := pg.flashFile(r, result, at); err != nil {
		return web.Fail(err)
	}
	if page, ok := pg.ownPage(r, place); ok && (result == nil || result.Redirect == "") {
		if result == nil {
			result = &bind.Result{}
		}
		result.Redirect = page
	}

	return pg.panel.respond(r, result)
}

// ownPage is the page whose header holds the action, which a run goes back to when its request names none, as a
// program's or a test's.
func (pg *resourcePages) ownPage(r *web.Request, place runPlace) (string, bool) {
	if place.queued != queuedPage || r.Header.Get("Referer") != "" {
		return "", false
	}

	return cmp.Or(strings.TrimSuffix(pg.panel.base(r)+"/"+place.page, "/"), "/"), true
}

// answerOnRecord answers the request for a run on record, which the user may run action on.
func (pg *resourcePages) answerOnRecord(r *web.Request, action *bind.Action, key string, record any) *web.Response {
	version, err := pg.versionToRun(r, action, record)
	if err != nil {
		return pg.actionFailed(r, err)
	}
	// A run that waits for its link counts as the link runs it.
	if !pg.waitsForLink(action) {
		if err := pg.throttleRun(r, action, key); err != nil {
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
	run.version = version
	if isQueued(action) {
		return pg.queue(r, run, queuedRecord, []string{key})
	}
	if pg.waitsForLink(action) {
		return pendDownload(r, run)
	}
	r = pg.collectUndo(r, action)
	running, span := newTrace(pg.resource, action.Schema.Name).start(r, "write")
	ran, err := pg.run(running, run.onRecord(key, record))
	span.End()
	if err != nil {
		return pg.actionFailed(r, err)
	}

	pg.reversed(r, key, action.Schema.Name)
	if err := pg.flashFile(r, ran.result, pg.resource.originAt(r, pg.panel)); err != nil {
		return web.Fail(err)
	}

	return pg.respondWithUndo(r, action, ran.result, key)
}

// runOnOne runs the action on its record as the last write left it. A download's run holds no transaction, since its
// file is written once the run has returned.
func (pg *resourcePages) runOnOne(r *web.Request, run actionRun, hold func(r *web.Request)) (*bind.Result, error) {
	key, record := run.on.key, run.on.record
	var result *bind.Result
	handle := func(r *web.Request, current any) error {
		hold(r)
		var err error
		before := snapshotOf(pg.resource, current)
		if result, err = run.action.Handle(before.reporting(r), current, run.input); err != nil {
			return err
		}
		return before.dispatch(r, current, pg.resource.Labels().Slug, key, run.action.Schema.Name, "")
	}
	if !run.action.Downloads {
		err := pg.runTransaction(r, run.action, run.version != "" || pg.lockForRun(run.action), func(r *web.Request) error {
			current, err := pg.current(r, run.action, record, run.version)
			if err != nil {
				return err
			}
			return handle(r, current)
		})
		return result, err
	}
	current := record
	if requiresVersion(run.action) {
		var err error
		if current, err = pg.current(r, run.action, record, run.version); err != nil {
			return nil, err
		}
	}
	err := handle(r, current)

	return result, err
}
