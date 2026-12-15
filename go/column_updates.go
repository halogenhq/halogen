package halogen

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"maps"
	"net/http"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/str"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/schema"
)

// cellWrites is a resource whose list writes a column from its cells.
type cellWrites interface {
	editableColumn(ctx context.Context, name string) (bind.Editable, bool, error)
	formInputs() []bind.Input
}

// editableColumn returns the editable column name of the resource's table
// as the user on ctx sees it, or false when the user's table doesn't edit
// it.
func (r *Resource[M, U]) editableColumn(ctx context.Context, name string) (bind.Editable, bool, error) {
	table, _, err := r.list.For(ctx)
	if err != nil {
		return bind.Editable{}, false, err
	}
	column, ok := table.Editable[name]
	column.InfiniteScroll = optional.Value(table.Schema.InfiniteScroll)

	return column, ok, nil
}

// editableProblems returns a problem for each editable column of the table
// that no field of the form writes on the edit page, since a cell's write is
// that field's save.
func (r *Resource[M, U]) editableProblems() []error {
	var problems []error
	for _, name := range slices.Sorted(maps.Keys(r.list.Editable)) {
		if !slices.ContainsFunc(r.inputs, func(input bind.Input) bool {
			return input.Field.Column == name && input.Writes(schema.OperationEdit) && writesChoice(r.list.Editable[name], input)
		}) {
			problems = append(problems, fmt.Errorf("its table's %s column writes through the form's field of the same column, which the form must have and its edit page write: add the field, or show the column with a column that doesn't edit", name))
		}
	}

	return problems
}

// updateColumn writes one column of a record from its cell in the list,
// PATCH {record}/columns/{column} with {"value", "version"}, for a toggle,
// checkbox, select or input column that the user's table shows.
//
// The write is the edit page's save of that field alone, through the form's
// field of the column: it checks the policy's update, the field's rules and
// its VisibleFor and EditableFor, the column's DisabledFunc on the record,
// the save's hooks and event, and the row's version, so that a write over a
// change made since the list loaded writes nothing. A select column's value
// is one of its options but the disabled ones.
//
// It goes back with a toast: the panel's saved toast, or, on a version
// conflict, one that tells the record changed. A column that the user's
// table doesn't edit is a 404; a policy, a field that the user may not
// change, or a read-only cell, a 403; and an invalid value a 422 with the
// field's error, so that the cell rolls back.
func (pg *resourcePages[U]) updateColumn(r *web.Request) *web.Response {
	cells, ok := pg.resource.(cellWrites)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	name := r.PathValue("column")
	column, ok, err := cells.editableColumn(r, name)
	if err != nil {
		return web.Fail(err)
	}
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	access, err := bind.ResolveAccess(r, cells.formInputs())
	if err != nil {
		return web.Fail(err)
	}
	if access.IsLocked(name) {
		return web.Abort(http.StatusForbidden)
	}
	if err := pg.refuseReadOnly(r, "", runSelection); err != nil {
		return web.Fail(err)
	}
	trace := newTrace(pg.resource, "update")
	record, err := pg.find(r, trace)
	if err != nil {
		return web.Fail(err)
	}
	var writes anyResource
	err = trace.authorize(r, func(r *web.Request) (err error) {
		writes, err = pg.writes(r, record, schema.RecordAbilityUpdate)
		return err
	})
	if err != nil {
		return web.Fail(err)
	}
	if column.Disabled != nil && column.Disabled(record) {
		return web.Abort(http.StatusForbidden)
	}
	sent, err := r.Bind[map[string]any]()
	if err != nil {
		return web.Fail(err)
	}
	if column.Choice && !isChoice(column, sent["value"]) {
		var invalid validation.Errors
		invalid.Add(name, fmt.Sprintf("The selected %s is invalid.", strings.ToLower(column.LabelIn(r))))
		return web.Fail(&web.InputError{Fields: invalid})
	}
	written, err := cellRequest(r, name, sent["value"], sent["version"])
	if err != nil {
		return web.Fail(err)
	}
	err = trace.write(written, func(w *web.Request) error {
		return pg.transaction(w, func(w *web.Request) error { return writes.update(w, record) })
	})
	labels := pg.resource.Labels().In(r)
	var toast *Notification
	_, conflict := errors.AsType[*ConflictError](err)
	switch {
	case conflict:
		toast = NewNotification(pg.panel.trans(r, "actions.changed_since_opened", map[string]string{"label": labels.ModelLabel})).Status(schema.StatusDanger)
	case web.StatusOf(err) == http.StatusUnprocessableEntity, web.StatusOf(err) == http.StatusForbidden, web.StatusOf(err) == http.StatusNotFound:
		return web.Fail(err)
	case err != nil:
		return pg.failed(r, err)
	default:
		toast = NewNotification(str.UpperFirst(pg.panel.trans(r, "resources.notifications.saved", map[string]string{"label": labels.ModelLabel}))).Status(schema.StatusSuccess)
		if hooks, ok := pg.resource.(savingHooks); ok {
			title, err := hooks.recordTitle(record)
			if err != nil {
				return web.Fail(err)
			}
			if title != "" {
				toast.Body(title)
			}
		}
	}
	if err := toast.Send(r); err != nil {
		return web.Fail(err)
	}

	return columnRedirect(r, column)
}

// cellRequest returns r as the edit page's save of the column name alone,
// with value and the row's version, unless it sent none.
func cellRequest(r *web.Request, name string, value, version any) (*web.Request, error) {
	input := map[string]any{name: value}
	if version != nil {
		input["version"] = version
	}
	body, err := json.Marshal(input)
	if err != nil {
		return nil, err
	}
	written := r.Clone(context.WithValue(r.Context(), sectionKey{}, true))
	written.Body, written.ContentLength = io.NopCloser(strings.NewReader(string(body))), int64(len(body))
	written.Header.Set("Content-Type", "application/json")

	return builtRequest(written), nil
}

// isChoice reports whether value is one of a select column's options but
// the disabled ones, or null on a column whose choice may be cleared.
func isChoice(column bind.Editable, value any) bool {
	switch value := value.(type) {
	case nil:
		return column.Clears
	case string:
		return column.Relationship != nil || slices.Contains(column.Options, value)
	case float64:
		return column.Relationship != nil || slices.Contains(column.Options, strconv.FormatFloat(value, 'f', -1, 64))
	}

	return false
}
