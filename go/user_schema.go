package halogen

import (
	"context"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// ExposedSchema is what [UserRecords] takes and offers for one user, with the
// words of the request's locale. Every JSON Schema is 2020-12, inline.
type ExposedSchema struct {
	// Fields are the form's fields that the user sees.
	Fields []ExposedField
	// Filters is the JSON Schema of the list's filters, by name.
	Filters map[string]any
	// Sorts are the columns that the list sorts by.
	Sorts []string
	// Groups are what the list groups its records by.
	Groups []schema.TableGroup
	// IsSearchable is whether the list searches its records, and SearchColumns
	// are the columns that it looks in.
	IsSearchable  bool
	SearchColumns []string
	// PageSizes are the sizes that the list's pages have, the default first.
	PageSizes []int
	// Create is the JSON Schema of what a create takes.
	Create map[string]any
	// CreateRequires are the fields that a create requires and only the
	// panel's pages fill, such as an upload. While there is any, Create
	// refuses.
	CreateRequires []string
	// Update is the JSON Schema of what an update takes, every field optional.
	Update map[string]any
	// Actions are what Run runs: every action that the panel places for the
	// resource but those that open a page, and a record's own Delete, which is
	// [UserRecords.Delete]. Whether the user may run one on a record is the
	// answer of [UserRecords.CheckRun].
	Actions []ExposedAction
}

// ExposedField is a field of an [ExposedSchema].
type ExposedField struct {
	// Name is the field's column.
	Name string
	// Label is the field's label.
	Label string
	// Schema is the JSON Schema of its value, with its options as titled
	// constants.
	Schema map[string]any
}

// ExposedAction is an action of an [ExposedSchema].
type ExposedAction struct {
	// Name is the action's name.
	Name string
	// Label is the action's label.
	Label string
	// RunsOn is "record" for one record, "records" for a selection and
	// "resource" for none, as the [RunTarget] of its run says.
	RunsOn string
	// IsDestructive is whether it destroys or unlinks what it runs on.
	IsDestructive bool
	// IsUndoable is whether a run offers to put back the fields that it
	// changed.
	IsUndoable bool
	// RequiresConfirmation is whether the panel asks the user before it runs.
	RequiresConfirmation bool
	// RequiresPasswordConfirmation is whether the panel asks for the user's
	// password before it runs, so that only its pages run it.
	RequiresPasswordConfirmation bool
	// RequiresVersion is whether the panel's pages run it at the version of
	// each record that they show.
	RequiresVersion bool
	// IsQueued is whether it runs on the queue.
	IsQueued bool
	// IsDownload is whether it answers with a file, which only the panel's
	// pages download, so that only they run it.
	IsDownload bool
	// Reveals is whether it answers with values that only the panel's pages
	// show, and once, so that only they run it.
	Reveals bool
	// Input is the JSON Schema of its modal's values.
	Input map[string]any
}

// Schema describes the fields, the filters, the sorts and the actions that the
// calls take, with the JSON Schema of each value.
func (u *UserRecords) Schema(ctx context.Context) (*ExposedSchema, error) {
	r, err := u.request(ctx)
	if err != nil {
		return nil, err
	}
	list, err := u.of.describedList(r)
	if err != nil {
		return nil, err
	}
	seen, err := u.of.resource.tableFor(r)
	if err != nil {
		return nil, err
	}
	shown, err := u.of.resource.declaredFor(r)
	if err != nil {
		return nil, err
	}
	described := &ExposedSchema{
		Filters: list.Filters, Sorts: list.Sorts, Groups: shown.Table.Groups, PageSizes: seen.list.PageSizes,
		IsSearchable: list.Search.Searchable, SearchColumns: list.Search.Columns,
	}
	if described.Fields, err = u.fields(r, shown); err != nil {
		return nil, err
	}
	creates, requires, err := u.of.writeSchema(r, schema.OperationCreate)
	if err != nil {
		return nil, err
	}
	updates, _, err := u.of.writeSchema(r, schema.OperationEdit)
	if err != nil {
		return nil, err
	}
	described.Create, described.CreateRequires, described.Update = creates.document(), requires, updates.document()
	described.Actions, err = u.actions(r)

	return described, err
}

func (u *UserRecords) fields(r *web.Request, shown schema.Resource) ([]ExposedField, error) {
	access, err := u.of.resource.fieldAccess(r)
	if err != nil {
		return nil, err
	}
	props := fieldProps(shown.Form.Components)
	var fields []ExposedField
	for _, input := range u.of.resource.resolved.inputs {
		column := input.Field.Column
		if access.IsHidden(column) || input.CurrentPassword {
			continue
		}
		described := fieldSchema(input, props[column], access)
		label, _ := described["title"].(string)
		fields = append(fields, ExposedField{Name: column, Label: label, Schema: described})
	}

	return fields, nil
}

func (u *UserRecords) actions(r *web.Request) ([]ExposedAction, error) {
	pg := u.of.pages()
	var exposed []ExposedAction
	for _, target := range []runTarget{runsOnRecord, runsOnResource, runsOnRecords} {
		for _, place := range []actionPlace{placeRecord, placeEditHeader, placeViewHeader, placeIndexHeader, placeCreateHeader, placeToolbar} {
			for _, placed := range bind.Actions(pg.placed(place)) {
				name := placed.Schema.Name
				action, err := u.of.action(name, target)
				if err != nil || slices.ContainsFunc(exposed, func(one ExposedAction) bool { return one.Name == name && one.RunsOn == target.String() }) {
					continue
				}
				one, err := u.described(r, action, target)
				if err != nil {
					return nil, err
				}
				exposed = append(exposed, one)
			}
		}
	}

	return exposed, nil
}

func (u *UserRecords) described(r *web.Request, action *bind.Action, target runTarget) (ExposedAction, error) {
	label, input, err := describedRun(r, action)
	if err != nil {
		return ExposedAction{}, err
	}
	confirms := action.Schema.RequiresPasswordConfirmation

	return ExposedAction{
		Name: action.Schema.Name, Label: label, RunsOn: target.String(),
		IsDestructive: action.Destructive, IsUndoable: action.Undoable,
		RequiresConfirmation: action.Schema.RequiresConfirmation, RequiresPasswordConfirmation: confirms != nil && *confirms,
		RequiresVersion: u.of.requiresVersions(action), IsQueued: isQueued(action), IsDownload: action.Downloads && !isQueued(action), Reveals: action.Reveals, Input: input,
	}, nil
}
