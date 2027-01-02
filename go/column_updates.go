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
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

func (r *resource) editableColumn(ctx context.Context, name string) (bind.Editable, bool, error) {
	table, err := r.tableFor(ctx)
	if err != nil {
		return bind.Editable{}, false, err
	}
	column, ok := table.list.Editable[name]
	// A card's move writes the board's column whether or not a cell shows it.
	if board := table.list.Board; !ok && board != nil && board.Column == name {
		column, ok = board.Editable, true
	}
	for _, span := range table.list.Spans() {
		moved, moves := span.Editable[name]
		if moves && !ok {
			column, ok = moved, true
		}
		if moves && name == span.Start && column.End == "" {
			column.End = span.End
		}
	}
	if planner := table.list.Planner; planner != nil && name == planner.Start && len(planner.Editable) > 0 {
		column.Row = planner.Rows.Column
	}
	column.InfiniteScroll = optional.Value(table.settings.InfiniteScroll)

	return column, ok, nil
}

func (r *resource) editableProblems() []error {
	var problems []error
	for _, name := range slices.Sorted(maps.Keys(r.resolved.list.Editable)) {
		if !slices.ContainsFunc(r.resolved.inputs, func(input bind.Input) bool {
			return input.Field.Column == name && input.Writes(schema.OperationEdit) && writesChoice(r.resolved.list.Editable[name], input)
		}) {
			problems = append(problems, fmt.Errorf("its table's %s column writes through the form's field of the same column, which the form must have and its edit page write: add the field, or show the column with a column that doesn't edit", name))
		}
	}

	if board := r.resolved.list.Board; board != nil && !slices.ContainsFunc(r.resolved.inputs, func(input bind.Input) bool {
		return input.Field.Column == board.Column && input.Writes(schema.OperationEdit) && writesChoice(board.Editable, input)
	}) {
		problems = append(problems, fmt.Errorf("its table's Board writes %s through the form's field of the same column, which the form must have and its edit page write: add the field, or remove the Board", board.Column))
	}
	if calendar := r.resolved.list.Calendar; calendar != nil {
		problems = append(problems, r.moveProblems("Calendar", calendar.Editable)...)
	}
	if planner := r.resolved.list.Planner; planner != nil && len(planner.Editable) > 0 {
		written := maps.Clone(planner.Editable)
		written[planner.Rows.Column] = planner.Rows.Editable
		problems = append(problems, r.moveProblems("Planner", written)...)
	}

	return problems
}

func (r *resource) moveProblems(layout string, written map[string]bind.Editable) []error {
	var problems []error
	for _, name := range slices.Sorted(maps.Keys(written)) {
		if !slices.ContainsFunc(r.resolved.inputs, func(input bind.Input) bool {
			return input.Field.Column == name && input.Writes(schema.OperationEdit) && writesChoice(written[name], input)
		}) {
			problems = append(problems, fmt.Errorf("its table's %s writes %s through the form's field of the same column, which the form must have and its edit page write: add the field, or keep the records in place with WithoutMoves", layout, name))
		}
	}

	return problems
}

// A cell's write is the edit page's save of that field alone, with its policy, rules, conditions, hooks and version.
func (pg *resourcePages) updateColumn(r *web.Request) *web.Response {
	name := r.PathValue("column")
	column, ok, err := pg.resource.editableColumn(r, name)
	if err != nil {
		return web.Fail(err)
	}
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	access, err := bind.ResolveAccess(r, pg.resource.formInputs())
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
	var writes *resource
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
	cell, err := validate.Values(r)
	if err != nil {
		return web.Fail(err)
	}
	value := cell["value"]
	if len(value) == 0 {
		value = jsontext.Value("null")
	}
	sent := write{kind: writeCell, values: map[string]jsontext.Value{name: value}}
	// A record that moves on the calendar or the planner takes its end along.
	if end, ok := cell["end"]; ok && column.End != "" {
		if access.IsLocked(column.End) {
			return web.Abort(http.StatusForbidden)
		}
		sent.values[column.End] = end
	}
	// One that moves to another row of the planner takes the row's key, which the form's field checks.
	if row, ok := cell["row"]; ok && column.Row != "" {
		if access.IsLocked(column.Row) {
			return web.Abort(http.StatusForbidden)
		}
		sent.values[column.Row] = row
	}
	offered := !column.Choice || isChoice(r, column, value)
	// The board's rule answers before the version does.
	authorizeMove := func(r *web.Request, record any) error {
		board := pg.resource.resolved.list.Board
		if !offered || board == nil || board.CanMove == nil {
			return nil
		}
		to, moves := sent.values[board.Column]
		if !moves {
			return nil
		}
		return board.CanMove(r, record, to)
	}
	if err := authorizeMove(r, record); err != nil {
		return web.Fail(err)
	}
	if sent, err = writes.atVersion(r, record, sent); err != nil {
		return web.Fail(err)
	}
	checkCell := func(r *web.Request, record any) error {
		if !offered {
			var invalid validation.Errors
			invalid.Add(name, messages.Attribute(messages.Message(r, "validation.in"), strings.ToLower(column.LabelIn(r))))
			return &web.InputError{Fields: invalid}
		}
		return pg.resource.checkSpan(r, record, name, sent.values)
	}
	// The record stays locked from the cell's check to its save, so that a
	// save that came first and disabled the cell stops this one.
	save := func(r *web.Request) error {
		current, err := writes.lockRecord(r, record)
		if err != nil {
			return err
		}
		if column.Disabled != nil && column.Disabled(current) {
			return web.Errorf(http.StatusForbidden, "Forbidden")
		}
		if err := authorizeMove(r, current); err != nil {
			return err
		}
		if invalid := checkCell(r, current); invalid != nil {
			if sent.version == "" {
				return invalid
			}
			if _, same, err := writes.sameVersion(r, current, sent); err != nil || same {
				return cmp.Or(err, invalid)
			}
			return &conflictError{}
		}
		return writes.update(r, current, sent)
	}
	if writes.isStored() {
		err = pg.transaction(r, save)
	} else {
		err = db.Transaction(r, func(ctx context.Context) error { return save(r.WithContext(ctx)) })
	}
	labels := pg.resource.Labels().In(r)
	var toast *Notification
	_, conflict := errors.AsType[*conflictError](err)
	switch {
	case conflict:
		toast = NewNotification(pg.panel.trans(r, "actions.changed_since_opened", map[string]string{"label": labels.ModelLabel})).Status(schema.StatusDanger)
	case web.StatusOf(err) == http.StatusUnprocessableEntity, web.StatusOf(err) == http.StatusForbidden, web.StatusOf(err) == http.StatusNotFound:
		return web.Fail(err)
	case err != nil:
		return pg.failed(r, err)
	default:
		if toast, err = pg.recordToast(r, "resources.notifications.saved", record); err != nil {
			return web.Fail(err)
		}
	}
	if err := toast.Send(r); err != nil {
		return web.Fail(err)
	}

	return columnRedirect(r, column)
}

func isChoice(ctx context.Context, column bind.Editable, encoded jsontext.Value) bool {
	offers := func(value string) bool {
		return column.Relationship != nil || slices.Contains(column.Options, value) &&
			(column.DisabledOptions == nil || !slices.Contains(column.DisabledOptions(ctx), value))
	}
	var value any
	if json.Unmarshal(encoded, &value) != nil {
		return false
	}
	switch value := value.(type) {
	case nil:
		return column.Clears
	case string:
		return offers(value)
	case float64:
		return offers(strconv.FormatFloat(value, 'f', -1, 64))
	}

	return false
}
