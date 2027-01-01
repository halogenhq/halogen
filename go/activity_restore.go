package halogen

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/http"
	"slices"
	"strings"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/urls"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// More fields than any form has.
const maxRestoredFields = 200

// A restore's write carries the entry that it restores, so that its update's entry names it.
type restoreMark struct {
	panel, resource, key, from string
}

type restoreKey struct{}

func restoredFrom(ctx context.Context, activity Activity) (string, bool) {
	mark, ok := ctx.Value(restoreKey{}).(restoreMark)
	if !ok || activity.Event != "updated" || mark != (restoreMark{activity.Panel, activity.Resource, activity.RecordKey, mark.from}) {
		return "", false
	}

	return mark.from, true
}

// restoreOffer is what a reader who may update a record may restore of its entries' changes.
type restoreOffer struct {
	resource *resource
	// The record's attributes as its JSON writes them, which leaves a secret's column out.
	attributes schema.ResourceRecord
	writable   map[string]bool
}

func newRestoreOffer(ctx context.Context, res *resource, record any) (*restoreOffer, error) {
	attributes, err := wire.Record(record)
	if err != nil {
		return nil, err
	}
	writable, err := res.writableNow(ctx, record)

	return &restoreOffer{resource: res, attributes: attributes, writable: writable}, err
}

// refusal returns why the change of name, one of entry's, can't be restored, as a key of the catalog under
// activity.restore, or "" when it can. shown are the entry's changes that the reader sees.
func (o *restoreOffer) refusal(entry storedActivity, shown []schema.ActivityChange, name string) string {
	column, _, _ := strings.Cut(name, ".")
	input, ok := o.resource.input(column, schema.OperationEdit)
	switch {
	case !ok:
		return "not_kept"
	case o.isSecret(entry, input):
		return "secret"
	// An editor's attached images stay with its content.
	case input.Upload != nil && input.Content == nil:
		return "file"
	case relatedValueOf(input) != nil:
		return "relation"
	case !o.writable[column]:
		return "forbidden"
	case !keepsEarlierValues(entry) || !slices.ContainsFunc(shown, func(change schema.ActivityChange) bool {
		return change.Field == name && change.Component != nil && change.Masked == nil
	}):
		return "not_kept"
	}

	return ""
}

// A secret is a password's field, or a column that the record's JSON leaves out, whose changes the log masks.
func (o *restoreOffer) isSecret(entry storedActivity, input bind.Input) bool {
	column := input.Field.Column
	if recordsPassword(input) {
		return true
	}
	for _, change := range entry.Changes {
		if change.Field == column && change.Label == "" && (bytes.Equal(change.Old, masked) || bytes.Equal(change.New, masked)) {
			return true
		}
	}
	_, written := o.attributes[column]

	return !written && !input.Field.Extra && relatedValueOf(input) == nil
}

// The entries of an update and of an action's run on the record hold what each field held before.
func keepsEarlierValues(entry storedActivity) bool {
	if kind, isWrite := writeKindOf(entry.Event); isWrite {
		return kind == schema.ActivityKindUpdated && entry.Event != pageSaved
	}

	return entry.RecordKey != "" && !slices.Contains(securityEvents, entry.Event)
}

// timelineRestores returns what the reader of record's timeline may restore, or nil when the resource isn't Restorable
// or they may not update the record, with the URL of an entry's restore.
func (pg *resourcePages) timelineRestores(r *web.Request, record any) (*restoreOffer, func(entry string) (string, error), error) {
	if !pg.resource.restorable {
		return nil, nil, nil
	}
	allowed, err := isAllowed(pg.authorize(r, schema.RecordAbilityUpdate, record))
	if err != nil || !allowed {
		return nil, nil, err
	}
	offer, err := newRestoreOffer(r, pg.resource, record)
	if err != nil {
		return nil, nil, err
	}
	routeKey, err := pg.resource.routeKeyOf(record)

	return offer, func(entry string) (string, error) {
		return urls.Route(r, pg.routeName("activity.restore.show"), pg.routeParams(r, "record", routeKey, "entry", entry)...)
	}, err
}

// mark flags each change of e that the reader may restore, and gives e its restore's URL when one is.
func (o *restoreOffer) mark(e *schema.ActivityEntry, stored storedActivity, url func(entry string) (string, error)) error {
	restorable := false
	for i := range e.Changes {
		if o.refusal(stored, e.Changes, e.Changes[i].Field) == "" {
			e.Changes[i].Restorable = new(true)
			restorable = true
		}
	}
	if !restorable {
		return nil
	}
	location, err := url(stored.id)
	e.RestoreURL = &location

	return err
}

// The entries whose values the timeline's restores put back, read at once, by ID. One that the log pruned is left out.
func (p *panel) restoredSources(ctx context.Context, entries []storedActivity) (map[string]schema.ActivityRestoredFrom, error) {
	var ids []string
	for _, entry := range entries {
		if entry.RestoredFrom != "" && !slices.Contains(ids, entry.RestoredFrom) {
			ids = append(ids, entry.RestoredFrom)
		}
	}
	if len(ids) == 0 {
		return nil, nil
	}
	found, err := p.activity.log.find(ctx, p.rowsPath(), ids)
	if err != nil {
		return nil, err
	}
	sources := make(map[string]schema.ActivityRestoredFrom, len(found))
	for _, source := range found {
		sources[source.id] = schema.ActivityRestoredFrom{ID: source.id, CreatedAt: source.createdAt.UTC().Format(time.RFC3339Nano)}
	}

	return sources, nil
}

// A restore of an entry's earlier values, as its request asks for it.
type activityRestore struct {
	record     any
	key        string
	entry      storedActivity
	projection *activityProjection
	opens      openPages
	// The entry's changes that the reader sees.
	shown []schema.ActivityChange
	offer *restoreOffer
}

// restoreOf returns the restore that r asks for: of a record that the reader may view the history of and update, and
// of one of its entries.
func (pg *resourcePages) restoreOf(r *web.Request) (*activityRestore, error) {
	res := pg.resource
	record, err := res.find(r, r.PathValue("record"))
	if err != nil {
		return nil, err
	}
	if res.policy.viewActivity != nil {
		err = res.authorizeActivity(r, record)
	} else {
		err = pg.authorize(r, schema.RecordAbilityView, record)
	}
	if err != nil {
		return nil, err
	}
	if err := pg.authorize(r, schema.RecordAbilityUpdate, record); err != nil {
		return nil, err
	}
	key, err := res.recordKeyOf(record)
	if err != nil {
		return nil, err
	}
	id := r.PathValue("entry")
	if len(id) > 26 {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	found, err := pg.panel.activity.log.find(r, pg.panel.rowsPath(), []string{id})
	if err != nil {
		return nil, err
	}
	restore := &activityRestore{record: record, key: fmt.Sprint(key)}
	if len(found) != 1 || found[0].Resource != res.logName() || found[0].RecordKey != restore.key || pg.panel.isUncertain(found[0]) {
		return nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	restore.entry = found[0]
	if restore.projection, err = res.activityProjection(r); err != nil {
		return nil, err
	}
	if restore.opens, err = res.openPages(r, record); err != nil {
		return nil, err
	}
	restore.shown = restore.projection.changes(restore.entry.Changes, restore.opens)
	restore.offer, err = newRestoreOffer(r, res, record)

	return restore, err
}

// chosen returns the fields that the restore puts back: asked, or else each change that the reader may restore. A field
// that they may not restore fails under its name with the reason.
func (a *activityRestore) chosen(ctx context.Context, p *panel, asked []string) ([]string, error) {
	if len(asked) == 0 {
		for _, change := range a.shown {
			if a.offer.refusal(a.entry, a.shown, change.Field) == "" {
				asked = append(asked, change.Field)
			}
		}
		if len(asked) == 0 {
			return nil, refusedInput("fields", p.trans(ctx, "activity.restore.none", nil))
		}

		return asked, nil
	}
	if len(asked) > maxRestoredFields {
		return nil, refusedInput("fields", p.trans(ctx, "activity.restore.none", nil))
	}
	var refused validation.Errors
	for _, name := range asked {
		if reason := a.offer.refusal(a.entry, a.shown, name); reason != "" {
			refused.Add(name, p.trans(ctx, "activity.restore."+reason, map[string]string{"label": a.label(name)}))
		}
	}
	if len(refused) > 0 {
		return nil, &web.InputError{Fields: refused}
	}
	var unique []string
	for _, name := range asked {
		if !slices.Contains(unique, name) {
			unique = append(unique, name)
		}
	}

	return unique, nil
}

// A content locale's change is named by its field's label, and a field that the reader doesn't see as they asked for it.
func (a *activityRestore) label(name string) string {
	column, _, _ := strings.Cut(name, ".")
	fields := slices.Clone(a.projection.fields)
	for _, field := range a.projection.pageFields {
		fields = append(fields, field.field)
	}
	for _, field := range fields {
		var label string
		if bind.FieldOf(field) == column && json.Unmarshal(field.Props["label"], &label) == nil {
			return label
		}
	}

	return name
}

// write returns the write of the earlier values of fields, each a field's or a content locale's of a translatable one,
// as summary.vi, whose other locales keep their values.
func (a *activityRestore) write(fields []string) (write, error) {
	values := schema.ResourceRecord{}
	locales := map[string]map[string]jsontext.Value{}
	var formatted []bind.Input
	for _, name := range fields {
		change := a.shown[slices.IndexFunc(a.shown, func(change schema.ActivityChange) bool { return change.Field == name })]
		column, locale, translated := strings.Cut(name, ".")
		if translated {
			if locales[column] == nil {
				locales[column] = map[string]jsontext.Value{}
			}
			locales[column][locale] = change.Old
			continue
		}
		values[column] = change.Old
		if input, ok := a.offer.resource.input(column, schema.OperationEdit); ok {
			formatted = append(formatted, input)
		}
	}
	for column, earlier := range locales {
		encoded, err := json.Marshal(earlier)
		if err != nil {
			return write{}, err
		}
		values[column] = encoded
	}
	// The form takes its own values back, not its columns'.
	if err := formatStates(formatted, values); err != nil {
		return write{}, err
	}

	return write{kind: writeProgram, values: values}, nil
}

// previewRestore answers what a restore of the entry's earlier values would change, all that the reader may restore or
// the field that the query names, with the record's version that a restore then carries. It writes nothing.
func (pg *resourcePages) previewRestore(r *web.Request) *web.Response {
	restore, err := pg.restoreOf(r)
	if err != nil {
		return web.Fail(err)
	}
	var asked []string
	if field := r.URL.Query().Get("field"); field != "" {
		asked = []string{field}
	}
	fields, err := restore.chosen(r, pg.panel, asked)
	if err != nil {
		return web.Fail(err)
	}
	w, err := restore.write(fields)
	if err != nil {
		return web.Fail(err)
	}
	var preview schema.ActivityRestorePreview
	if pg.resource.checksVersion() {
		version, err := pg.resource.undoVersion(r, restore.record, w.values)
		if err != nil {
			return web.Fail(err)
		}
		tag, err := pg.resource.tagged(restore.record, version)
		if err != nil {
			return web.Fail(err)
		}
		preview.Version, w.version = &tag, version.String()
	}
	changes, err := pg.resource.previewUpdate(r, restore.record, w)
	if err != nil {
		return web.Fail(err)
	}
	preview.Changes = restore.projection.changes(changes, restore.opens)
	if err := restore.projection.name(r, shownChanges(Activity{Changes: changes}, preview.Changes)); err != nil {
		return web.Fail(err)
	}
	if preview.Changes == nil {
		preview.Changes = []schema.ActivityChange{}
	}
	preview.IconNodes = icons.Of(preview.Changes)

	return web.JSON(preview)
}

// restoreValues puts back the earlier values of the fields that the body names, through the record's form, over the
// version that If-Match names, the preview's, and goes back with a toast: none when they hold them already, and nothing
// written when a save overtook the preview.
func (pg *resourcePages) restoreValues(r *web.Request) *web.Response {
	restore, err := pg.restoreOf(r)
	if err != nil {
		return web.Fail(err)
	}
	body, err := validate.Values(r)
	if err != nil {
		return web.Fail(err)
	}
	version, err := pg.resource.expected(r.Header.Get("If-Match"), restore.record)
	if err != nil {
		return web.Fail(err)
	}
	var asked []string
	if held, ok := body["fields"]; ok && json.Unmarshal(held, &asked) != nil {
		asked = nil
	}
	if len(asked) == 0 {
		return web.Fail(refusedInput("fields", pg.panel.trans(r, "activity.restore.none", nil)))
	}
	fields, err := restore.chosen(r, pg.panel, asked)
	if err != nil {
		return web.Fail(err)
	}
	w, err := restore.write(fields)
	if err != nil {
		return web.Fail(err)
	}
	w.version = version
	label := pg.resource.Labels().In(r).ModelLabel
	mark := restoreMark{pg.panel.path, pg.resource.logName(), restore.key, restore.entry.id}
	unchanged := false
	err = db.Transaction(r, func(ctx context.Context) error {
		// A save since the preview makes the restore stale, though the record holds the values that it restores.
		if w.version != "" {
			version, same, err := pg.resource.sameVersion(ctx, restore.record, w)
			if err != nil {
				return err
			}
			if !same {
				return pg.resource.conflict(ctx, restore.record, version)
			}
		}
		changes, err := pg.resource.previewUpdate(ctx, restore.record, w)
		if err != nil || len(changes) == 0 {
			unchanged = err == nil
			return err
		}

		return pg.resource.update(context.WithValue(ctx, restoreKey{}, mark), restore.record, w)
	})
	switch {
	case errors.As(err, new(*conflictError)):
		NewNotification(pg.panel.trans(r, "activity.restore.stale", map[string]string{"label": label})).Status(schema.StatusDanger).send(r)
	case err != nil:
		return web.Fail(err)
	case unchanged:
		NewNotification(pg.panel.trans(r, "activity.restore.nothing", nil)).Status(schema.StatusInfo).send(r)
	default:
		NewNotification(pg.panel.trans(r, "activity.restore.restored", nil)).Status(schema.StatusSuccess).send(r)
	}

	return web.Back()
}
