package halogen

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"maps"
	"net/http"
	"reflect"
	"slices"
	"strings"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/str"
	"go.laravel.com/urls"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

const undoLifetime = 10 * time.Minute

type pendingUndo struct {
	Owner    string
	Resource string
	Records  []inverse
	// Expires is when the toast's Undo ends.
	Expires time.Time
	// Origin is the assistant's call that offered it.
	Origin undoOrigin `json:",omitzero"`
}

// Version is the record's after the run, so that the undo overwrites no later change.
type inverse struct {
	Key      string
	Previous schema.ResourceRecord
	Version  string
}

type collectingUndo struct {
	resource *resource
	changes  map[string]inverse
}

type undoKey struct{}

func (pg *resourcePages) collectUndo(r *web.Request, a *bind.Action) *web.Request {
	if !a.Undoable {
		return r
	}
	return r.WithContext(context.WithValue(r.Context(), undoKey{}, collectingUndo{pg.resource, map[string]inverse{}}))
}

// Read the committed values of the run before its transaction releases the record.
func keepUndo(ctx context.Context, key string, changes []FieldChange) error {
	run, ok := ctx.Value(undoKey{}).(collectingUndo)
	if !ok {
		return nil
	}
	previous := schema.ResourceRecord{}
	for _, change := range changes {
		// Undoing the edit that made a related record keeps the record, as no save deletes one.
		input, _ := run.resource.input(change.Field, schema.OperationEdit)
		if editsRelated(input) && string(change.Old) == "null" {
			continue
		}
		// A value whose passwords are masked or left out can't go back, since writing it would lose them.
		if recordsPassword(input) || bytes.Contains(change.Old, masked) || bytes.Contains(change.New, masked) {
			continue
		}
		previous[change.Field] = change.Old
	}
	if len(previous) == 0 {
		return nil
	}
	record, err := run.resource.find(ctx, key)
	if err != nil {
		if web.StatusOf(err) == http.StatusNotFound {
			return nil
		}
		return err
	}
	undo := inverse{Key: key, Previous: previous}
	if run.resource.checksVersion() {
		version, err := run.resource.undoVersion(ctx, record, previous)
		if err != nil {
			return err
		}
		undo.Version = version.String()
	}
	run.changes[key] = undo

	return nil
}

// An undo of the record's own columns holds though a related record changed since.
func (r *resource) undoVersion(ctx context.Context, record any, previous schema.ResourceRecord) (schema.StoredVersion, error) {
	if r.writesHashed(previous) {
		return r.formVersion(ctx, record)
	}

	return r.recordVersion(ctx, record)
}

func (r *resource) checksVersion() bool { return !r.withoutVersionCheck }

// recordToast says what a write did to record, whose title it carries.
func (pg *resourcePages) recordToast(r *web.Request, message string, record any) (*Notification, error) {
	label := pg.resource.Labels().In(r).ModelLabel
	toast := NewNotification(str.UpperFirst(pg.panel.trans(r, message, map[string]string{"label": label}))).Status(schema.StatusSuccess)
	title, err := pg.resource.recordTitle(r, record)
	if err != nil {
		return nil, err
	}
	if title != "" {
		toast.Body(title)
	}

	return toast, nil
}

func (pg *resourcePages) deletedToast(r *web.Request, key string, record any) error {
	toast, err := pg.recordToast(r, "resources.notifications.deleted", record)
	if err != nil {
		return err
	}

	return pg.offerUndo(r, toast, []string{key}, true, pg.manager == nil)
}

func (pg *resourcePages) bulkToast(r *web.Request, a *bind.Action, outcomes []schema.RecordOutcome) error {
	toast := pg.panel.bulkSummary(r, pg.panel.actionLabel(r, a), a.Builtin == bind.BuiltinDelete, outcomes, a.Text(r.Context(), "successTitle", a.SuccessTitle), a.Text(r.Context(), "failureTitle", a.FailureTitle))
	var keys []string
	if a.Undoable || a.Builtin == bind.BuiltinDelete {
		for _, result := range outcomes {
			if result.Outcome == schema.OutcomeSucceeded {
				keys = append(keys, result.Key)
			}
		}
	}
	return pg.offerUndo(r, toast, keys, a.Builtin == bind.BuiltinDelete, false)
}

// offerRecordUndo sends the toast of a record's undoable run, its own or else the result's notification, with its
// Undo.
func (pg *resourcePages) offerRecordUndo(r *web.Request, toast *Notification, result *bind.Result, key string) error {
	if toast == nil && result.Notification != nil {
		toast = &Notification{toast: *result.Notification}
	}
	if result.Undo != nil {
		return pg.offerReversal(r, toast, key, result.Undo)
	}

	return pg.offerUndo(r, toast, []string{key}, false, false)
}

func (pg *resourcePages) respondWithUndo(r *web.Request, a *bind.Action, result *bind.Result, key string) *web.Response {
	if result == nil {
		result = &bind.Result{}
	}
	if a.Undoable || result.Undo != nil {
		toast := pg.panel.toastOf(r, result)
		if toast != nil {
			result.Partial = nil
		}
		return pg.panel.respondSending(r, result, func(context.Context) error { return pg.offerRecordUndo(r, toast, result, key) })
	}
	return pg.panel.respond(r, result)
}

func (pg *resourcePages) offerReversal(r *web.Request, toast *Notification, key string, target reflect.Type) error {
	for _, place := range []actionPlace{placeRecord, placeEditHeader, placeViewHeader} {
		a, ok := findActionOf(pg.placed(place), target)
		if !ok {
			continue
		}
		if a.Kind != bind.ActionRecord || a.Downloads || len(a.Schema.Schema) > 0 || requiresVersion(a) {
			return fmt.Errorf("the %s action cannot run from a toast", a.Schema.Name)
		}
		record, err := pg.resource.find(r, key)
		if err != nil {
			// The run took the record out of the user's reach, and has succeeded.
			if web.StatusOf(err) == http.StatusNotFound {
				return sendOriginal(r, toast)
			}
			return err
		}
		allowed, err := isAllowed(pg.offers(r, a, record))
		if err != nil {
			return err
		}
		if !allowed {
			return sendOriginal(r, toast)
		}
		location, err := urls.Route(r, pg.routeName("actions"), pg.routeParams(r, "record", key, "action", a.Schema.Name)...)
		if err != nil {
			return err
		}
		if location, err = pg.keepReversal(r, key, a.Schema.Name, location); err != nil {
			return err
		}
		return pg.sendUndo(r, toast, a.Schema.Name, a.Schema.Label, location, offersUntil(r))
	}
	return fmt.Errorf("the %s resource has no record action %s to undo the run", pg.resource.Labels().Slug, target.Name())
}

func sendOriginal(ctx context.Context, toast *Notification) error {
	if toast == nil {
		return nil
	}
	return toast.Send(ctx)
}

func (pg *resourcePages) sendUndo(r *web.Request, toast *Notification, name, label, location string, expires time.Time) error {
	if toast == nil {
		toast = NewNotification(pg.panel.trans(r, "actions.done", nil)).Status(schema.StatusSuccess)
	}
	if collected, ok := r.Value(toastsKey{}).(*toasts); ok {
		collected.undo = &schema.ToolUndo{Action: name, ExpiresAt: expires.UTC().Format(time.RFC3339)}
	}

	return toast.Persistent().Actions(NewNotificationAction(name).Label(label).RunURL(location).Close()).Send(r)
}

func (pg *resourcePages) offerUndo(r *web.Request, toast *Notification, keys []string, restore, direct bool) error {
	switch {
	case pg.manager == nil:
	case pg.manager.nested != nil:
		// It is bound to the parent record, which the undo's URL names.
		pg = &resourcePages{panel: pg.panel, resource: pg.resource}
	default:
		related, ok := pg.panel.resourceOf(pg.manager.relatedModel())
		if !ok || related.isNested() {
			return sendOriginal(r, toast)
		}
		// The related resource is the panel's, of its users.
		pg = &resourcePages{panel: pg.panel, resource: related}
	}
	if restore && !pg.resource.hasSoftDeletes() {
		return sendOriginal(r, toast)
	}
	run, _ := r.Value(undoKey{}).(collectingUndo)
	pending := pendingUndo{Owner: auth.ID(r), Resource: pg.undoPlace(r), Expires: offersUntil(r), Origin: undoOriginOf(r)}
	for _, key := range keys {
		undo := run.changes[key]
		if !restore && len(undo.Previous) == 0 {
			continue
		}
		record, err := pg.resource.find(r, key)
		if err != nil {
			if web.StatusOf(err) == http.StatusNotFound {
				continue
			}
			return err
		}
		if restore {
			err = pg.resource.authorizeRestore(r, record)
		} else {
			err = pg.resource.authorize(r, schema.RecordAbilityUpdate, record)
		}
		allowed, err := isAllowed(err)
		if err != nil {
			return err
		}
		if allowed {
			undo.Key = key
			pending.Records = append(pending.Records, undo)
		}
	}
	if len(pending.Records) == 0 {
		return sendOriginal(r, toast)
	}
	label := "actions.undo.label"
	if restore {
		label = "actions.restore"
	}
	name := "undo"
	var location string
	var err error
	if direct {
		name = "restore"
		location, err = urls.Route(r, pg.routeName("actions"), pg.routeParams(r, "record", keys[0], "action", name)...)
	} else {
		token := str.Random(40)
		location, err = urls.Route(r, pg.routeName("undo"), pg.routeParams(r, "token", token)...)
		if err == nil {
			err = cache.Put(r, "halogen.undo:"+token, pending, undoLifetime)
		}
	}
	if err != nil {
		return err
	}
	return pg.sendUndo(r, toast, name, pg.panel.trans(r, label, nil), location, pending.Expires)
}

func (pg *resourcePages) undo(r *web.Request) *web.Response {
	key := "halogen.undo:" + r.PathValue("token")
	pending, ok, err := cache.Get[pendingUndo](r, key)
	if err != nil {
		return web.Fail(err)
	}
	if !ok || pending.Owner != auth.ID(r) || pending.Resource != pg.undoPlace(r) {
		return web.Abort(http.StatusNotFound)
	}
	if r.Method == http.MethodDelete {
		if err := claimOnce(r, key, undoLifetime); err != nil {
			return web.Fail(err)
		}
		return web.NoContent()
	}
	var answer *web.Response
	if err := marking(r, pending.Origin, func(context.Context) error {
		answer = pg.runUndo(r, key, pending)
		return nil
	}); err != nil {
		return web.Fail(err)
	}

	return answer
}

func (pg *resourcePages) runUndo(r *web.Request, key string, pending pendingUndo) *web.Response {
	if err := claimOnce(r, key, undoLifetime); err != nil {
		return web.Fail(err)
	}
	ctx, tell := gather(r)
	defer tell()
	transaction := db.Transaction
	if pg.resource.isStored() {
		// A store saves each record on its own.
		transaction = func(ctx context.Context, write func(ctx context.Context) error) error { return write(ctx) }
	}
	var restored, kept, refused int
	var reasons refusalReasons
	var last any
	var written *db.TransactionObserver
	var marked bool
	undone := func() schema.UndoneRun { return schema.UndoneRun{Restored: restored, Kept: kept, Refused: refused} }
	err := transaction(ctx, func(ctx context.Context) error {
		written, _ = db.ObserveTransaction(ctx)
		for _, patch := range pending.Records {
			var record any
			err := transaction(ctx, func(ctx context.Context) (err error) {
				record, err = pg.putBack(ctx, patch)
				return err
			})
			switch {
			case err == nil:
				restored++
				last = record
			case errors.As(err, new(*conflictError)):
				kept++
			case web.StatusOf(err) >= 400 && web.StatusOf(err) < 500:
				refused++
				reasons.add(r, err)
			default:
				return err
			}
		}
		var err error
		if marked, err = pg.panel.markUndone(r, ctx, pending.Origin, undone()); err != nil && pg.resource.isStored() {
			// The store keeps what it put back.
			r.Report(err)
			return nil
		}
		return err
	})
	if err != nil {
		// The user may try again what left nothing written.
		if written == nil || !rolledBack(written) {
			return web.Fail(err)
		}
		isKept, failed := giveBack(context.WithoutCancel(ctx), key, pending)
		if failed != nil {
			r.Report(failed)
		}
		if isKept {
			err = keptUndoError{err}
		}
		return web.Fail(err)
	}
	if marked {
		flashUndone(r, pending.Origin, undone())
	}
	title, status := "actions.undo.undone", schema.StatusSuccess
	if restored == 0 {
		title, status = "actions.undo.nothing", schema.StatusDanger
	} else if kept+refused > 0 {
		status = schema.StatusWarning
	}
	if restored == 1 && kept+refused == 0 {
		message := "actions.undo.change_undone"
		if len(pending.Records[0].Previous) == 0 {
			message = "resources.notifications.restored"
		}
		toast, err := pg.recordToast(r, message, last)
		if err != nil {
			return web.Fail(err)
		}
		toast.send(r)
		return web.Back()
	}
	toast := NewNotification(pg.panel.trans(r, title, nil)).Status(status)
	var lines []string
	for i, count := range []int{kept, refused - reasons.explained} {
		if count == 0 {
			continue
		}
		labels := pg.resource.Labels().In(r)
		label := labels.PluralModelLabel
		if count == 1 {
			label = labels.ModelLabel
		}
		text := pg.panel.transChoice(r, []string{"actions.undo.kept", "actions.undo.refused"}[i], count)
		lines = append(lines, strings.ReplaceAll(text, ":label", label))
	}
	lines = append(lines, reasons.messages...)
	if len(lines) > 0 {
		toast.Body(strings.Join(lines, " "))
	}
	toast.send(r)
	return web.Back()
}

// What the refusals of an undo say beyond that the user may not, for the first few that differ.
type refusalReasons struct {
	messages  []string
	explained int
}

func (w *refusalReasons) add(r *web.Request, err error) {
	if status := web.StatusOf(err); status == http.StatusForbidden || status == http.StatusNotFound {
		return
	}
	message := web.PublicMessage(r, err)
	if !slices.Contains(w.messages, message) {
		if len(w.messages) == maxNamedReasons {
			return
		}
		w.messages = append(w.messages, message)
	}
	w.explained++
}

// keptUndoError tells the toast that its Undo may run again.
type keptUndoError struct{ error }

func (e keptUndoError) Unwrap() error { return e.error }

func (keptUndoError) Header() http.Header { return http.Header{"Halogen-Undo": {"kept"}} }

func rolledBack(transaction *db.TransactionObserver) bool {
	outcome, done := transaction.Outcome()

	return done && outcome == db.TransactionRolledBack
}

// giveBack lets the undo that claimed key run again within the time that its toast gave it, and tells whether it may.
func giveBack(ctx context.Context, key string, pending pendingUndo) (bool, error) {
	left := pending.Expires.Sub(date.Now(ctx))
	if left <= 0 {
		return false, nil
	}
	if err := cache.Put(ctx, key, pending, left); err != nil {
		return false, err
	}
	if err := cache.Forget(ctx, key+":claimed"); err != nil {
		return false, err
	}

	return true, nil
}

func (pg *resourcePages) putBack(ctx context.Context, patch inverse) (any, error) {
	record, err := pg.resource.find(ctx, patch.Key)
	if err != nil {
		return nil, err
	}
	if len(patch.Previous) == 0 {
		current, err := pg.resource.lockRecord(ctx, record)
		if err != nil {
			return nil, err
		}
		return current, pg.resource.restore(ctx, current)
	}
	if err := pg.resource.authorize(ctx, schema.RecordAbilityUpdate, record); err != nil {
		return nil, err
	}
	// The form takes its own values back, not its columns'.
	var changed []bind.Input
	for _, input := range recordInputs(pg.resource.resolved.inputs) {
		if _, ok := patch.Previous[input.Field.Column]; ok {
			changed = append(changed, input)
		}
	}
	previous := maps.Clone(patch.Previous)
	if err := formatStates(changed, previous); err != nil {
		return nil, err
	}

	return record, pg.resource.update(ctx, record, write{kind: writeUndo, values: previous, version: patch.Version})
}
