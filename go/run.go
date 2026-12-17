package halogen

import (
	"context"
	"encoding/json/jsontext"

	"go.laravel.com/db"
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
	// The version of the record as the user saw it, or nothing to compare none, and those of a selection's records.
	version  string
	versions map[string]any
	// The session that uploaded the files whose tokens the values hold.
	session string
	// What the events of a selection's records share.
	batch string
	// A job has no request that waits for it.
	queued bool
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

	return actionRun{action: action, values: values, version: r.URL.Query().Get("version"), session: upload.SessionOf(r)}, err
}

// prepare validates the run's values into its input.
func (pg *resourcePages) prepare(ctx context.Context, run actionRun) (actionRun, error) {
	input, err := run.action.Prepare(ctx, run.values)
	if err != nil {
		return run, err
	}
	run.input, err = pg.withSelection(ctx, run, input)

	return run, err
}

// runAlone runs an action that takes no record, whose files it stores for target, in the panel's transaction when
// transacts.
func (pg *resourcePages) runAlone(r *web.Request, run actionRun, target files.Target, transacts bool) (*bind.Result, error) {
	input, stored, err := storeActionFiles(r, run, target)
	if err != nil {
		return nil, err
	}
	var result *bind.Result
	handle := func(r *web.Request) error {
		// The action may write the stored files before it fails.
		stored.Hold(r)
		var err error
		result, err = run.action.Handle(r, nil, input)
		return err
	}
	if transacts {
		err = pg.runTransaction(r, run.action, false, handle)
	} else {
		err = handle(r)
	}
	stored.Settle(r, err)

	return result, err
}

// answerAlone answers the request for a run of an action that takes no record, which counts under scope.
func (pg *resourcePages) answerAlone(r *web.Request, action *bind.Action, scope string, target files.Target, transacts bool) *web.Response {
	if err := pg.offers(r, action, nil); err != nil {
		return web.Fail(err)
	}
	if answer := pg.asked(r, action); answer != nil {
		return answer
	}
	if err := pg.throttle(r, action.RateLimit, scope); err != nil {
		return web.Fail(err)
	}
	run, err := sentRun(r, action)
	if err == nil {
		run, err = pg.prepare(r, run)
	}
	if err != nil {
		return web.Fail(err)
	}
	result, err := pg.runAlone(r, run, target, transacts)
	if err != nil {
		return pg.actionFailed(r, err)
	}

	return pg.panel.respond(r, result)
}

// answerOnRecord answers the request for a run on record, which the user may run action on.
func (pg *resourcePages) answerOnRecord(r *web.Request, action *bind.Action, key string, record any) *web.Response {
	// A download counts as its link runs it.
	if !action.Downloads {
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
	if isQueued(action) {
		return pg.queue(r, run, queuedRecord, []string{key})
	}
	if action.Downloads {
		return pg.pendDownload(r, run, key)
	}
	r = pg.collectUndo(r, action)
	running, span := newTrace(pg.resource, action.Schema.Name).start(r, "write")
	result, err := pg.runAction(running, run, key, record)
	span.End()
	if err != nil {
		return pg.actionFailed(r, err)
	}

	return pg.respondWithUndo(r, action, result, key)
}

// runAction runs the action on record as the last write left it. A download's run holds no transaction, since its file
// streams once the run has returned.
func (pg *resourcePages) runAction(r *web.Request, run actionRun, key string, record any) (*bind.Result, error) {
	input, stored, err := storeActionFiles(r, run, files.ResourceActionTarget(pg.resource.Labels().Slug, run.action.Schema.Name))
	if err != nil {
		return nil, err
	}
	var result *bind.Result
	handle := func(r *web.Request, current any) error {
		// The action may write the stored files before it fails.
		stored.Hold(r)
		var err error
		before := snapshotOf(pg.resource, current)
		if result, err = run.action.Handle(r, current, input); err != nil {
			return err
		}
		return before.dispatch(r, current, pg.resource.Labels().Slug, key, run.action.Schema.Name, "")
	}
	if run.action.Downloads {
		current := record
		if requiresVersion(run.action) {
			err = db.Transaction(r, func(ctx context.Context) error {
				var err error
				current, err = pg.current(r.WithContext(ctx), run.action, record, run.version)
				return err
			})
		}
		if err == nil {
			err = handle(r, current)
		}
	} else {
		err = pg.runTransaction(r, run.action, pg.lockForRun(run.action), func(r *web.Request) error {
			current, err := pg.current(r, run.action, record, run.version)
			if err != nil {
				return err
			}
			return handle(r, current)
		})
	}
	stored.Settle(r, err)
	if err != nil {
		return nil, err
	}

	return result, nil
}

// runOnKeys runs a bulk action on the records of keys: together, as one, or each on its own.
func (pg *resourcePages) runOnKeys(r *web.Request, run actionRun, keys []string) ([]schema.RecordOutcome, *bind.Result, error) {
	trace := newTrace(pg.resource, run.action.Schema.Name)
	switch {
	case run.action.HandleCollection != nil:
		return pg.collect(r, trace, run, keys)
	case run.action.Atomic:
		return pg.runAtomic(r, trace, run, keys), nil, nil
	}

	return pg.runEach(r, trace, run, keys), nil, nil
}
