package action

import "halogenhq.dev/halogen/internal/bind"

// ExportAction is the built-in action that opens the dialog of the list's
// export, which runs on the records that the list matches. The policy's
// ViewAny, then its Export, allows it.
type ExportAction struct {
	builtin[*ExportAction]
}

// NewExportAction returns the built-in Export, for ToolbarActions or a
// page's header actions.
func NewExportAction() *ExportAction {
	a := &ExportAction{builtin[*ExportAction]{kind: bind.BuiltinExport}}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindAction binds the action over its resource.
func (a *ExportAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: recordLessBuiltin(a.bind(bind.ActionPage))}, nil
}

// ImportAction is the built-in action that opens the dialog of the
// resource's import. The policy's Import allows it, or else its Create.
type ImportAction struct {
	builtin[*ImportAction]
}

// NewImportAction returns the built-in Import, for ToolbarActions or a
// page's header actions.
func NewImportAction() *ImportAction {
	a := &ImportAction{builtin[*ImportAction]{kind: bind.BuiltinImport}}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindAction binds the action over its resource.
func (a *ImportAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: recordLessBuiltin(a.bind(bind.ActionPage))}, nil
}

// ExportBulkAction is the built-in bulk action that opens the dialog of the
// list's export for the selected records.
type ExportBulkAction struct {
	builtin[*ExportBulkAction]
}

// NewExportBulkAction returns the built-in bulk Export.
func NewExportBulkAction() *ExportBulkAction {
	a := &ExportBulkAction{builtin[*ExportBulkAction]{kind: bind.BuiltinExport}}
	a.trigger.self, a.modal.self = a, a

	return a
}

// BindAction binds the action over its resource.
func (a *ExportBulkAction) BindAction(bind.ActionTarget) (bind.ActionItem, error) {
	return bind.ActionItem{Action: a.bind(bind.ActionBulk)}, nil
}

// recordLessBuiltin marks action as one that runs on no record.
func recordLessBuiltin(action *bind.Action) *bind.Action {
	action.Schema.IsResourceAction = new(true)

	return action
}
