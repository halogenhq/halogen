package bind

import (
	"context"
	"encoding/json/jsontext"
	"fmt"
	"io"
	"iter"
	"maps"
	"reflect"
	"slices"
	"strings"
	"time"
	"unsafe"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/rate"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/users"
	"halogenhq.dev/halogen/schema"
)

// ActionTarget is what a resource binds its actions over: the probe of its
// model, and the types of its model and its user, which an action that names
// other types is refused for at boot.
type ActionTarget struct {
	Probe *Probe
	Model reflect.Type
	User  reflect.Type
	// Resource is the resource that a panel adds an action of every
	// resource to, nil for a resource's own actions.
	Resource *PanelResource
}

// PanelResource is a resource that a panel adds an action of every resource
// to: its slug, and the segment of a record in its URLs.
type PanelResource struct {
	Slug     string
	RouteKey func(record any) (string, error)
}

// TypeOf returns the type of action, a value or a pointer to one, which an
// entry's SuffixAction[A] names as A.
func TypeOf(action any) reflect.Type {
	t := reflect.TypeOf(action)
	for t.Kind() == reflect.Pointer {
		t = t.Elem()
	}

	return t
}

// ActionItem is an action or a group of actions, one of its fields set.
type ActionItem struct {
	Action *Action
	Group  *ActionGroup
}

// ActionGroup is a group of actions: its trigger, and the actions or groups
// it holds.
type ActionGroup struct {
	Schema schema.ActionGroup
	Items  []ActionItem
	// LabelFunc and TooltipFunc, when set, word the trigger's label and
	// tooltip in the language of the request on ctx.
	LabelFunc   func(ctx context.Context) string
	TooltipFunc func(ctx context.Context) string
}

// Actions returns every action of items, through their groups.
func Actions(items []ActionItem) []*Action {
	var actions []*Action
	for _, item := range items {
		switch {
		case item.Action != nil:
			actions = append(actions, item.Action)
		case item.Group != nil:
			actions = append(actions, Actions(item.Group.Items)...)
		}
	}

	return actions
}

// ActionKind is what an action runs on.
type ActionKind int

// The kinds of actions.
const (
	// ActionRecord runs on one record.
	ActionRecord ActionKind = iota
	// ActionBulk runs on each selected record.
	ActionBulk
	// ActionPage runs on no record, from a page's header.
	ActionPage
	// ActionURL opens a URL, and runs nothing.
	ActionURL
)

// Builtin names the panel's built-in action that an action is, whose
// authorization and run the panel gives it.
type Builtin string

// The built-in actions.
const (
	BuiltinNone        Builtin = ""
	BuiltinView        Builtin = "view"
	BuiltinEdit        Builtin = "edit"
	BuiltinDelete      Builtin = "delete"
	BuiltinRestore     Builtin = "restore"
	BuiltinForceDelete Builtin = "force-delete"
	BuiltinCreate      Builtin = "create"
	BuiltinReplicate   Builtin = "replicate"
	// The built-ins of a relation manager, which link a record to the owner
	// and unlink it.
	BuiltinAttach     Builtin = "attach"
	BuiltinDetach     Builtin = "detach"
	BuiltinAssociate  Builtin = "associate"
	BuiltinDissociate Builtin = "dissociate"
	// The built-ins that open the dialogs of a list's export and import.
	BuiltinExport Builtin = "export"
	BuiltinImport Builtin = "import"
)

// NewBuiltinAction returns the built-in action as Halogen declares it, of
// kind: Edit's pencil, View's eye, and Delete's trash, in danger, once the
// user confirms. Its label is its catalog key's, actions.edit for Edit.
func NewBuiltinAction(builtin Builtin, kind ActionKind) *Action {
	action := &Action{
		Kind:     kind,
		Builtin:  builtin,
		LabelKey: "actions." + string(builtin),
		Schema:   schema.Action{Name: string(builtin)},
	}
	switch builtin {
	case BuiltinEdit:
		action.Schema.Icon = schema.IconPencil
	case BuiltinView:
		action.Schema.Icon = schema.IconEye
	case BuiltinRestore:
		action.Schema.Icon = schema.IconRotateCcw
	case BuiltinDelete, BuiltinForceDelete:
		if builtin == BuiltinForceDelete {
			action.LabelKey = "actions.force_delete"
		}
		action.Schema.Icon, action.Schema.Color, action.Destructive = schema.IconTrash, schema.ColorDanger, true
		action.Schema.RequiresConfirmation, action.Schema.ModalWidth = true, schema.WidthMD
	case BuiltinDetach, BuiltinDissociate:
		action.Schema.Icon, action.Schema.Color, action.Destructive = schema.IconLinkOff, schema.ColorDanger, true
		action.Schema.RequiresConfirmation, action.Schema.ModalWidth = true, schema.WidthMD
	case BuiltinCreate:
		action.Schema.Icon = schema.IconPlus
	case BuiltinReplicate:
		action.Schema.Icon, action.Schema.RequiresConfirmation = schema.IconCopy, true
	case BuiltinAttach, BuiltinAssociate:
		action.Schema.Icon = schema.IconLink
	case BuiltinExport, BuiltinImport:
		action.LabelKey = "table." + string(builtin)
		if kind == ActionBulk {
			action.Schema.Icon = schema.IconDownload
		} else {
			action.Schema.ResourceAction = new(true)
		}
	}
	if kind == ActionBulk {
		action.Schema.DeselectRecordsAfterCompletion = new(true)
	}

	return action
}

// Action is an action bound to its resource: its schema, and what the panel
// runs of it. A record is a pointer to the resource's model, as an any.
type Action struct {
	// Site is where the host declares the action.
	Site   callsite.Site
	Schema schema.Action
	// Type is the action's own type, which an entry's suffix action names,
	// nil for a built-in.
	Type reflect.Type
	// Adjustments are what the components of the action's modal change for
	// each request, as a form's do.
	Adjustments []Adjustment
	// LabelKey is the catalog key of a built-in's label, which the page
	// words in the request's locale.
	LabelKey string
	// OnPage marks the URL action of a page's header, which reads the page's user.
	OnPage bool
	// OnOwner marks an action in a relation manager's header that runs on the
	// owner record, at its resource's own URLs.
	OnOwner bool
	// LabelReplace is the values of the label's :placeholders.
	LabelReplace map[string]string
	// LabelFunc, when set, returns the label in the language of ctx.
	LabelFunc func(ctx context.Context) string
	// Texts return, by their schema's key, the action's words
	// in the language of ctx: tooltip,
	// pastLabel, modalHeading, modalDescription, modalSubmitActionLabel,
	// deniedMessage, successTitle and failureTitle.
	Texts   map[string]func(ctx context.Context) string
	Builtin Builtin
	Kind    ActionKind
	// Impersonates is whether the action is an accounts.ImpersonateAction.
	Impersonates bool
	// Destructive is whether the action destroys or unlinks what it runs on,
	// which a client without the panel's pages asks the user about first.
	Destructive bool
	// Visible, when set, says whether the action shows on record.
	Visible func(ctx context.Context, record any) bool
	// Disabled, when set, says whether the action shows disabled on record.
	Disabled func(ctx context.Context, record any) bool
	// URL is where a URL action leads on record.
	URL func(ctx context.Context, record any) (string, error)
	// Optimistic, when set, returns the values that record's row shows at
	// once as the action runs on it.
	Optimistic func(ctx context.Context, record any) (map[string]jsontext.Value, error)
	// Atomic is whether a bulk run runs on every selected record or on
	// none, in one transaction.
	Atomic bool
	// Queue is the queue that a queued run's jobs go on, "" for the
	// connection's default.
	Queue string
	// Timeout is how long each job of a queued run may take, 0 for the
	// queue's minute.
	Timeout time.Duration
	// WithoutOverlapping is whether a queued run waits for no other run of
	// the action in its panel and tenant, which refuses one meanwhile.
	WithoutOverlapping bool
	// WithoutTransactions is whether a run leaves the transaction that the
	// panel's or the resource's writes run in.
	WithoutTransactions bool
	Undoable            bool
	Selection           *Field
	HandleCollection    func(context.Context, []any, any) (*Result, error)
	// Authorize says whether the user on ctx may run the action on record,
	// or for a URL action whether they see it. It is nil for a built-in,
	// which the resource's policy authorizes.
	Authorize func(ctx context.Context, record any) error
	// Check is what Authorize asks as the panel lists it, which its grants
	// answer first: an action's own Authorize, such as Publish::authorize,
	// or a URL action's VisibleFor, nil for a built-in.
	Check *users.Named
	// AbilityOwner names the action's own Authorize in place of its type, ""
	// for the type's name.
	AbilityOwner string
	// Ability is the ability of the resource's policy that an action that
	// the panel adds to every resource needs, which the panel checks before
	// its Authorize, "" for a resource's own action.
	Ability string
	// Inputs are the fields of the action's modal, which the panel validates
	// and whose files a run stores.
	Inputs []Input
	// StepHooks are the AfterValidation of the modal's wizard's steps.
	StepHooks []StepHook
	// NewInput returns a pointer to a new value of the type of the modal's
	// input, whose probe Inputs bind, for the panel to fill with the values
	// that pass their rules. It is nil for an action that takes no input,
	// such as a built-in.
	NewInput func() any
	// Handle runs the action on record, nil for an action that runs on none,
	// with the input that NewInput's value holds, nil without one.
	Handle func(ctx context.Context, record any, input any) (*Result, error)
	// Modal, when set, returns what the action's modal shows of record for
	// the user on ctx, which the modal reads as it opens.
	Modal func(ctx context.Context, record any) (schema.ActionModal, error)
	// Content is the infolist that the action's modal shows of its record,
	// above its fields, nil for none.
	Content *Infolist
	// Footers are the actions beside the modal's submit button, which run
	// at the action's endpoint as {action}.{footer}.
	Footers []*Action
	// Parent is the action whose modal offers this one as a footer action,
	// nil for another action.
	Parent *Action
	// FooterModal returns what a footer action's modal shows of record for
	// the user on ctx, filled from parent, its parent's validated input.
	FooterModal func(ctx context.Context, record any, parent any) (schema.ActionModal, error)
	// RateLimit is how often one user may run the action, nil for always.
	RateLimit *RateLimit
	// Downloads is an action whose run answers with a file, which a
	// one-time link runs once the request has checked the input, unless the
	// panel keeps the file.
	Downloads bool
	// Openable is an action whose file opens over the page.
	Openable bool
	// Reveals is an action whose run answers with values that the page shows
	// once.
	Reveals bool
	// Denied is what the action shows of a denial.
	Denied Denied
	// DeniedMessage is what a tooltip or a toast of a denial shows for a
	// denial without a message of its own, "" for none.
	DeniedMessage string
	// Style, when set, returns the trigger's label, icon, color and badge
	// on record, which the page shows in place of the action's.
	Style func(ctx context.Context, record any) schema.RecordActionState
	// CountBadge, when set, returns the badge on the trigger of an action
	// on no record for the user on ctx, which the page loads after it shows.
	CountBadge func(ctx context.Context) (*schema.NavigationBadge, error)
	// SuccessTitle and FailureTitle head a bulk run's toast in place of the
	// panel's count, when it ran on every record or skipped some.
	SuccessTitle, FailureTitle string
	// Save is the built-in Edit's write in place of the model's update, nil
	// for the update.
	Save func(ctx context.Context, record any, values db.Values) error
	// Delete is the built-in Delete's write in place of the model's delete,
	// nil for the delete.
	Delete func(ctx context.Context, record any) error
	// The host's function value behind Delete: two that are equal delete alike.
	DeleteWrite unsafe.Pointer
	// Excluded are the columns and the belongs-to-many relationships that the
	// built-in Replicate leaves out of the copy, ExcludedRelatedValues the
	// fields of the related values that the copy goes without, CopiedItems
	// the relationships whose repeaters' items the copy takes too, and Mutate
	// what changes the values of copied, the copy of record, nil for nothing.
	Excluded              []string
	ExcludedRelatedValues []string
	CopiedItems           []string
	Mutate                func(copied any, values *FormValues, record any)
	// Create is a relation manager's Create's write in place of the insert,
	// nil for the insert.
	Create func(ctx context.Context, record any) (any, error)
	// Picker is what a relation manager's Attach or Associate picks its
	// records from.
	Picker *Picker
}

// Replicates reports whether the built-in Replicate copies the value that
// input holds. The related records and the join rows that a repeater edits
// stay the record's own unless CopiedItems names them, and a plugin's value
// copies itself through its Replicate, if it has one.
func (a *Action) Replicates(input Input) bool {
	switch column := input.Field.Column; {
	case input.JoinRows != nil || input.Children != nil:
		return slices.Contains(a.CopiedItems, column)
	case input.RelatedValue != nil || input.JoinRow || input.Field.Extra || input.Password:
		return false
	default:
		return input.Writes(schema.OperationCreate) && !slices.Contains(a.Excluded, column)
	}
}

// Picker is what the modal of a relation manager's Attach or Associate
// offers: the related records that the owner has none of yet, as Narrowed
// keeps them, searched by Search's columns or else the manager's title column.
type Picker struct {
	Preload     bool
	TableSelect bool
	Search      RelatedColumns
	// Narrowed is what the picker keeps of the related records.
	Narrowed Narrowed
}

// Denied is what an action that the policy denies shows on a record.
type Denied int

// The ways an action shows a denial.
const (
	// DeniedHidden hides the action.
	DeniedHidden Denied = iota
	// DeniedTooltip shows the action disabled, with the denial's message as
	// its tooltip.
	DeniedTooltip
	// DeniedNotification shows the action, which shows the denial's message
	// as a toast when clicked.
	DeniedNotification
)

// File is the file that a run answers with, which Write writes as it is sent
// or kept.
type File struct {
	Name  string
	Write func(w io.Writer) error
	// IsOpenable is whether the file opens over the page.
	IsOpenable bool
}

// Result is what a run leads to: its toast, which the panel sends on the
// request, and where it goes, as Leads says.
type Result struct {
	// Undo is the record action that reverses this run.
	Undo         reflect.Type
	Notification *schema.Notification
	Redirect     string
	Leads        Leads
	// Data is the run's application data as JSON, which no page shows, or
	// DataErr why it doesn't encode.
	Data    jsontext.Value
	DataErr error
	// Download is the file that a download action's run answers with.
	Download *File
	// Revealed is the values that the page shows once.
	Revealed *Revealed
	// Partial is the steps of a run that did part of its work.
	Partial *Partial
}

// Revealed is the values that a run shows once, in the locale of its request.
type Revealed struct {
	Title, Description string
	Values             []RevealedValue
}

// RevealedValue is a value of Revealed.
type RevealedValue struct {
	Label i18n.Label
	Value string
}

// Leads is how a run goes to its Redirect.
type Leads int

// The ways a run goes to its Redirect.
const (
	// LeadsVisit visits the page, as an Inertia visit.
	LeadsVisit Leads = iota
	// LeadsExternal loads the page whole, as another site's page needs.
	LeadsExternal
	// LeadsNewTab opens the page in a new tab, while the run's page stays.
	LeadsNewTab
)

// Partial is the steps of a run that finished and those that didn't.
type Partial struct {
	Completed, Incomplete []Step
}

// Step is a step of a run, with why it didn't finish when it says.
type Step struct {
	Label, Reason i18n.Label
}

// Skip is the error of a bulk action's run on one record that it skips,
// with its reason: the record's writes roll back, and its outcome is
// rejected.
type Skip struct {
	Reason string
}

func (s *Skip) Error() string {
	return s.Reason
}

// Fail is the error of a bulk action's run on one record that failed, with
// its reason, which the toast tells.
type Fail struct {
	Reason string
}

func (f *Fail) Error() string {
	return f.Reason
}

// FormAction is an action of a form, beside a field, in a section or a
// callout, or in a row among its components: its schema, and for one that
// runs on the server, what the panel runs of it.
type FormAction struct {
	Schema schema.FormAction
	// Field is the column of the field that the action sits beside, if any.
	Field string
	// Model is the model whose form the action runs on, nil for any.
	Model reflect.Type
	// User is the user that the action takes, nil for any.
	User reflect.Type
	// Authorize says whether the user on ctx may run the action on record,
	// nil on the create page.
	Authorize func(ctx context.Context, record any) error
	// Check is Authorize as the panel lists it.
	Check *users.Named
	// Handle runs the action on the form's state with the input that its
	// modal collected, and returns what it changed of it and its result.
	Handle func(ctx context.Context, state FormState, input any) (schema.FormStatePatch, *Result, error)
	// Modal is the action as its definition binds it, whose Inputs validate
	// what the modal collects and whose Adjustments word it.
	Modal *Action
	// RateLimit is how often one user may run the action, nil for always.
	RateLimit *RateLimit
	// Denied is how the page shows the action to a user whom its Authorize
	// denies.
	Denied Denied
	// DeniedMessage returns what a tooltip or a toast of a denial shows for a
	// policy that denies without a message, in the locale of ctx, or "".
	DeniedMessage func(ctx context.Context) string
	// Section is the built-in that the action is in a section's footer, the
	// one that saves the section alone.
	Section schema.SectionAction
	// Words, when set, words the texts of the action's schema in
	// the language of ctx.
	Words func(ctx context.Context, action *schema.Action)
}

// IsServer reports whether the action runs on the server, rather than in
// the browser alone.
func (a *FormAction) IsServer() bool {
	return a.Handle != nil
}

// FormActionsProblem says why nothing runs the form actions among actions
// that the server runs, owner's, such as "the publish action's modal":
// only a resource's create and edit forms and the form of a schema page
// that submits run them. It is nil when there are none.
func FormActionsProblem(actions []FormAction, owner string) error {
	var names []string
	for _, action := range actions {
		if action.IsServer() {
			names = append(names, action.Schema.Name)
		}
	}
	if len(names) == 0 {
		return nil
	}

	return fmt.Errorf("%s can't run the form actions %s: only a resource's create and edit forms and the form of a schema page that submits run them", owner, strings.Join(names, ", "))
}

// StateProblems says why nothing runs what of form sends its state to the
// server, its form actions and its fields' AfterStateUpdated. The form is
// owner's, such as "its read-only form".
func StateProblems(form Form, owner string) []error {
	var problems []error
	if problem := FormActionsProblem(form.Actions, owner); problem != nil {
		problems = append(problems, problem)
	}
	for path, input := range FieldsOf(form.Inputs, "") {
		if input.StateUpdated != nil {
			problems = append(problems, input.Site.At(fmt.Errorf("%s can't run the AfterStateUpdated of %s: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, send their state, so remove it", owner, path)))
		}
	}

	return problems
}

// BrowserProblems says which fields among inputs, those of owner and of its
// lists' items, ask the server or a policy for something while the user
// fills them in, which a form action's modal has no routes for.
func BrowserProblems(inputs []Input, owner string) []error {
	var problems []error
	for path, input := range FieldsOf(inputs, "") {
		_, uploads := input.UploadRules()
		asks := input.StateUpdated != nil || input.Options != nil || input.OptionsPage != nil || input.Related != nil || input.Icons != nil
		asksPolicy := input.VisibleFor != nil || input.EditableFor != nil || input.Tags != nil && input.Tags.NewFor != nil
		if asks || asksPolicy || uploads {
			problems = append(problems, input.Site.At(fmt.Errorf("%s can't have the field %s: its fields work in the browser alone, so none searches its options, uploads files, as an editor with attachments does, has an AfterStateUpdated or asks a policy. Ask for it on the form itself", owner, path)))
		}
	}

	return problems
}

// UniqueProblems says which fields among inputs, those of a form without a
// model, have a unique rule that names no column.
func UniqueProblems(inputs []Input) []error {
	var problems []error
	for _, input := range inputs {
		if input.Unique {
			problems = append(problems, input.Site.At(fmt.Errorf("its form can't have the unique rule of %s, which needs a table: name the column that it checks, as in UniqueIn(func(p *models.Product) *string { return &p.SKU }), or with UniqueInWhere in place of UniqueWhere", input.Field.Column)))
		}
	}

	return problems
}

// ModalProblems says which relationship selects among inputs, those of owner
// and of its lists' items, open a modal, which only the forms of a resource
// and of a relation manager and their actions' modals do.
func ModalProblems(inputs []Input, owner string) []error {
	return selectProblems(FieldsOf(inputs, ""), SelectModals.Any, func(path string) error {
		return fmt.Errorf("%s can't open a modal from the %s select, which only the form of a resource or of a relation manager does: drop CreateOptionForm, CreateOptionFormWith, EditOptionForm and TableSelect", owner, path)
	})
}

// OptionFormProblems says which relationship selects among inputs, those of
// owner, the modal of an action outside a resource, open an option form.
func OptionFormProblems(inputs []Input, owner string) []error {
	return selectProblems(FieldsOf(inputs, ""), SelectModals.optionForm, func(path string) error {
		return fmt.Errorf("%s can't open an option form from the %s select, which only the actions of a resource and of a relation manager do: drop CreateOptionForm, CreateOptionFormWith and EditOptionForm", owner, path)
	})
}

// TableSelectProblems says which relationship selects among inputs, those of
// owner, choose from a table, which only a form's own fields do.
func TableSelectProblems(inputs []Input, owner string) []error {
	return selectProblems(FieldsOf(inputs, ""), func(modals SelectModals) bool { return modals.TableSelect }, func(path string) error {
		return fmt.Errorf("%s can't open a table from the %s select, which only a form's own fields do: drop TableSelect", owner, path)
	})
}

func selectProblems(fields iter.Seq2[string, Input], refused func(SelectModals) bool, problem func(path string) error) []error {
	var problems []error
	for path, input := range fields {
		if slices.ContainsFunc(input.Selects(), func(of Input) bool { return refused(of.Modals) }) {
			problems = append(problems, input.Site.At(problem(path)))
		}
	}

	return problems
}

// AddFormAction keeps action, a form action of a component that the probe
// binds, for the form that binds it.
func (p *Probe) AddFormAction(action FormAction) {
	p.formActions = append(p.formActions, action)
}

// TakeFormActions returns the form actions that the probe has bound since
// the last take.
func (p *Probe) TakeFormActions() []FormAction {
	actions := p.formActions
	p.formActions = nil

	return actions
}

// RateLimit is how often one user may run an action, and the toast of a run
// over it.
type RateLimit struct {
	Limit rate.Limit
	// Notification, when set, returns the toast of a run over the limit,
	// from the request on ctx and how long the user waits, in place of the
	// panel's.
	Notification func(ctx context.Context, wait time.Duration) schema.Notification
}

// Text returns the action's words of key in the language of ctx, or words
// when it has none.
func (a *Action) Text(ctx context.Context, key, words string) string {
	if text, ok := a.Texts[key]; ok {
		return text(ctx)
	}

	return words
}

// Wording returns what words the texts of the action's schema in
// the language of ctx: its label, tooltip and modal's. It is nil when it has
// none.
func (a *Action) Wording() func(ctx context.Context, action *schema.Action) {
	label, texts := a.LabelFunc, maps.Clone(a.Texts)
	if label == nil && len(texts) == 0 {
		return nil
	}

	return func(ctx context.Context, action *schema.Action) {
		if label != nil {
			action.Label = label(ctx)
		}
		for key, field := range map[string]**string{
			"tooltip":                &action.Tooltip,
			"pastLabel":              &action.PastLabel,
			"modalHeading":           &action.ModalHeading,
			"modalDescription":       &action.ModalDescription,
			"modalSubmitActionLabel": &action.ModalSubmitActionLabel,
		} {
			if text, ok := texts[key]; ok {
				*field = new(text(ctx))
			}
		}
	}
}

// SetText makes the action read its words of key from label in each
// request's locale, or, when label is nil, read the words that its schema
// holds, the same in every locale.
func (a *Action) SetText(key string, label func(ctx context.Context) string) {
	if label == nil {
		delete(a.Texts, key)
		return
	}
	if a.Texts == nil {
		a.Texts = map[string]func(ctx context.Context) string{}
	}
	a.Texts[key] = label
}

// Authorizes sets the action's Authorize to authorize, its type's own, which
// the panel asks after its grants, as AsksGrants says. takesRecord is
// whether it decides for a record.
func (a *Action) Authorizes[U any](takesRecord bool, authorize func(ctx context.Context, user *U, record any) error) {
	a.Authorize = func(ctx context.Context, record any) error { return authorize(ctx, auth.User[U](ctx), record) }
	a.AsksGrants(takesRecord, func(ctx context.Context) auth.Authenticatable { return users.Held(auth.User[U](ctx)) })
}

// AsksGrants has the action's Authorize ask the panel's grants about the
// user that user gives first, under the name of its AbilityOwner's or its
// type's method, such as Publish::authorize, which the panel lists.
func (a *Action) AsksGrants(takesRecord bool, user func(ctx context.Context) auth.Authenticatable) {
	own, name := a.Authorize, AuthorizeName(a.Type)
	if a.AbilityOwner != "" {
		name, _ = names.Ability(a.AbilityOwner, "authorize")
	}
	a.Authorize = func(ctx context.Context, record any) error {
		return users.Granted(ctx, user(ctx), name, takesRecord, func() error { return own(ctx, record) })
	}
	a.Check = users.NamedRecord(name, nil)
	if !takesRecord {
		a.Check = users.NamedCheck(name, func(ctx context.Context) error { return a.Authorize(ctx, nil) })
	}
}

// AuthorizeName returns the name of the Authorize of the type t, an
// action's or a page's, such as Publish::authorize: its declared name, as
// reflect gives it without the type arguments of an instance of a generic
// type, in upper camel case. It is "" for a name that isn't one, such as one
// with letters outside ASCII.
func AuthorizeName(t reflect.Type) string {
	name, _ := names.Ability(names.UpperCamel(TypeName(t)), "authorize")

	return name
}
