package action

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"reflect"
	"strings"
	"time"

	"go.laravel.com/rate"
	"go.laravel.com/str"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/optional"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// Definition is how an action shows and what it collects: its trigger, its
// modal and the form of the input I that its modal fills, over records of
// the model M. An action's Definition method sets it:
//
//	func (Publish) Definition(d *action.Definition[models.Post, PublishInput]) *action.Definition[models.Post, PublishInput] {
//		return d.Icon(schema.IconSend).Color(schema.ColorSuccess).RequiresConfirmation()
//	}
type Definition[M, I any] struct {
	trigger[*Definition[M, I]]
	modal[*Definition[M, I]]

	name                 string
	abilityOwner         string
	past                 string
	pastKey              *i18n.Label
	requiresConfirmation bool
	destructive          bool
	confirmPassword      bool
	schema               func(in *I) []form.Component
	visible              func(record *M) bool
	disabled             func(record *M) bool
	denied               bind.Denied
	deselect             bool
	inModal              bool
	rateLimit            *rate.Limit
	rateLimited          func(wait time.Duration) Notification
	requiresVersion      bool
	downloads            bool
	openable             bool
	reveals              bool
	keyBindings          []KeyBinding
	modalHeading         func(ctx context.Context, record *M) string
	modalDescription     func(ctx context.Context, record *M) string
	fill                 func(ctx context.Context, record *M) (I, error)
	content              func(probe *bind.Probe, p *M) (bind.Infolist, error)
	inputs               []bind.Input
	optimistic           func(p *M) *RowPatch
	optimisticFunc       func(record *M) *RowPatch
	atomic               bool
	withoutTransactions  bool
	selected             func(*I) any
	undoable             bool
	queued               bool
	queue                string
	timeout              time.Duration
	withoutOverlapping   bool
	style                recordStyle[M]
	countBadge           *countBadge
	deniedMessage        string
	successTitle         string
	failureTitle         string
	deniedMessageKey     *i18n.Label
	successTitleKey      *i18n.Label
	failureTitleKey      *i18n.Label
}

func newDefinition[M, I any]() *Definition[M, I] {
	d := &Definition[M, I]{}
	d.trigger.self, d.modal.self = d, d

	return d
}

// Name sets the action's ID in place of the one its type's name gives, a
// kebab-case word such as "publish-now".
func (d *Definition[M, I]) Name(name string) *Definition[M, I] {
	d.name = name

	return d
}

// AbilityOwner names the action's own Authorize for the panel's grants,
// ExportOrders::authorize for "ExportOrders", in place of its type's name. An
// action of a generic type needs one where each instance decides for itself,
// since every instance has the type's name.
func (d *Definition[M, I]) AbilityOwner(owner string) *Definition[M, I] {
	d.abilityOwner = owner

	return d
}

// RequiresConfirmation asks the user to confirm before the action runs.
func (d *Definition[M, I]) RequiresConfirmation() *Definition[M, I] {
	d.requiresConfirmation = true

	return d
}

// Destructive marks the action as one that destroys or unlinks what it runs
// on, as the built-in delete, force delete, detach and dissociate actions
// do, so that a client that runs it without the panel's pages, such as an
// MCP client, asks before it does. The panel's own trigger asks only when
// RequiresConfirmation says so.
func (d *Definition[M, I]) Destructive() *Definition[M, I] {
	d.destructive = true

	return d
}

// RequiresPasswordConfirmation requires a recent identity check before the action runs.
func (d *Definition[M, I]) RequiresPasswordConfirmation() *Definition[M, I] {
	d.confirmPassword = true
	return d
}

// Schema sets the fields of the action's modal, which build returns over
// in, a probe of the input whose members they point to:
//
//	d.Schema(func(in *PublishInput) []form.Component {
//		return []form.Component{form.NewDateTimePicker(&in.PublishedAt)}
//	})
func (d *Definition[M, I]) Schema(build func(in *I) []form.Component) *Definition[M, I] {
	d.schema = build

	return d
}

// VisibleFunc shows the action on the records for which visible holds, and
// hides it on the others.
func (d *Definition[M, I]) VisibleFunc(visible func(record *M) bool) *Definition[M, I] {
	d.visible = visible

	return d
}

// DisabledFunc shows the action disabled on the records for which disabled
// holds.
func (d *Definition[M, I]) DisabledFunc(disabled func(record *M) bool) *Definition[M, I] {
	d.disabled = disabled

	return d
}

// AuthorizationTooltip shows the action disabled on a record that the
// policy denies it, with the denial's message as its tooltip, rather than
// hiding it.
func (d *Definition[M, I]) AuthorizationTooltip() *Definition[M, I] {
	d.denied = bind.DeniedTooltip

	return d
}

// AuthorizationNotification shows the action on a record that the policy
// denies it, and the denial's message as a toast when the user clicks it.
func (d *Definition[M, I]) AuthorizationNotification() *Definition[M, I] {
	d.denied = bind.DeniedNotification

	return d
}

// DeselectRecordsAfterCompletion clears the table's selection once a bulk
// action has run.
func (d *Definition[M, I]) DeselectRecordsAfterCompletion() *Definition[M, I] {
	d.deselect = true

	return d
}

// InModal opens the page that the action leads to in a modal over the
// list, rather than going to it.
func (d *Definition[M, I]) InModal() *Definition[M, I] {
	d.inModal = true

	return d
}

// RateLimit lets one user run the action as often as limit allows, and
// answers a run over it with a toast that tells when to try again.
func (d *Definition[M, I]) RateLimit(limit rate.Limit) *Definition[M, I] {
	d.rateLimit = &limit

	return d
}

// RateLimitedNotificationFunc answers a run over the action's RateLimit with
// the toast that notification returns, from how long the user waits before
// the next run, in place of the panel's "Too many attempts":
//
//	d.RateLimit(rate.PerDay(3)).RateLimitedNotificationFunc(func(wait time.Duration) action.Notification {
//		return halogen.NewNotification("Three test emails a day").
//			Body(fmt.Sprintf("Send the next one in %d hours.", int(math.Ceil(wait.Hours())))).
//			Status(schema.StatusWarning)
//	})
func (d *Definition[M, I]) RateLimitedNotificationFunc(notification func(wait time.Duration) Notification) *Definition[M, I] {
	d.rateLimited = notification

	return d
}

// Downloads lets the action's Handle answer with a file through Download,
// such as a statement that it writes as it streams. The run's request
// checks and validates the input as any run does, then sends the browser to
// a one-time link for the user, where the action runs and streams its file
// while the page stays. A record action, a resource's, a page's and a
// [NewBulkCollectionAction] download.
//
// The panel keeps the file instead, and the action runs once, when it is
// Openable, runs in a relation manager or is Queued, whose user's notification
// then offers the file. The file stays on the panel's FilesDisk for its
// ExportsRetention.
func (d *Definition[M, I]) Downloads() *Definition[M, I] {
	d.downloads = true

	return d
}

// Openable lets the action's Handle answer with a file, as Downloads does,
// which opens over the page: an image, a PDF, audio or video, which the server
// tells by the file's first bytes. Any other file downloads. The panel keeps
// the file, so that the user may read it and then download it.
func (d *Definition[M, I]) Openable() *Definition[M, I] {
	d.downloads, d.openable = true, true

	return d
}

// Reveals lets the action's Handle answer with values that the page shows
// once, through Reveal, such as the key that it just made. A record action, a
// resource's, a page's, the user menu's and a [NewBulkCollectionAction] reveal
// values.
//
// Only the panel's pages run it: the HTTP API, the MCP server and the assistant
// answer that it runs there, before it does anything. The panel refuses to boot
// when the action is also Queued, whose page is gone by the time it ends, or
// Downloads.
func (d *Definition[M, I]) Reveals() *Definition[M, I] {
	d.reveals = true

	return d
}

// RequiresVersion runs the action on the record as the page showed it: a
// record that changed since is refused with a toast that says so.
func (d *Definition[M, I]) RequiresVersion() *Definition[M, I] {
	d.requiresVersion = true

	return d
}

// KeyBindings runs the action when one of bindings is pressed on a page that
// shows it, as its trigger would: in a page's header, or on the table row
// that has the focus. The page's shortcut sheet lists them, and the command
// palette offers the header's:
//
//	d.KeyBindings(action.NewKeyBinding(action.KeyP).Alt().Shift())
//
// The resource fails to boot when two actions of one page share a binding,
// or one takes the panel's mod+k or ?, or the form's mod+s.
func (d *Definition[M, I]) KeyBindings(bindings ...KeyBinding) *Definition[M, I] {
	d.keyBindings = bindings

	return d
}

// ModalHeadingFunc sets the modal's heading to the one that heading gives the
// record that the modal opens on, which the page loads as it opens.
func (d *Definition[M, I]) ModalHeadingFunc[L i18n.Words](heading func(ctx context.Context, record *M) L) *Definition[M, I] {
	d.modalHeading = func(ctx context.Context, record *M) string { return i18n.LabelOf(heading(ctx, record)).Message(ctx) }

	return d
}

// ModalDescriptionFunc sets the text under the modal's heading to the one that
// description gives the record that the modal opens on, such as the headline
// that readers will see.
//
//	d.ModalDescriptionFunc(func(_ context.Context, post *models.Post) string {
//		return "Readers see “" + post.Title + "” on the website."
//	})
func (d *Definition[M, I]) ModalDescriptionFunc[L i18n.Words](description func(ctx context.Context, record *M) L) *Definition[M, I] {
	d.modalDescription = func(ctx context.Context, record *M) string {
		return i18n.LabelOf(description(ctx, record)).Message(ctx)
	}

	return d
}

// FillFunc starts the modal's fields from the input that fill gives the
// record that the modal opens on, for the user on ctx, in place of their
// defaults. A field that the user may not see starts from nothing.
func (d *Definition[M, I]) FillFunc(fill func(ctx context.Context, record *M) (I, error)) *Definition[M, I] {
	d.fill = fill

	return d
}

// A form action runs on the form's state, and its modal works in the browser alone.
func (d *Definition[M, I]) formActionProblem() string {
	switch {
	case d.undoable:
		return "cannot be undone because it runs on form state"
	case d.fill != nil || d.requiresVersion || d.slideOver:
		return "runs on the form's state: its modal is a dialog that starts from its fields' defaults, so remove its FillFunc, RequiresVersion and SlideOver"
	case len(d.keyBindings) > 0:
		return "has no key bindings: only a page's and a table's actions have"
	case d.withoutTransactions:
		return "runs in no transaction already: remove its WithoutDatabaseTransactions"
	case d.downloads:
		return "downloads no file: it runs on the form's state, so make it an action of the page"
	case d.reveals:
		return "reveals no value: it runs on the form's state, so make it an action of the page"
	case d.optimistic != nil || d.optimisticFunc != nil:
		return "patches no row: it runs on the form's state, which its Handle changes, so drop its Optimistic"
	case d.style.isSet() || d.countBadge != nil:
		return "reads no record and no badge for each request: give it a Label, an Icon, a Color or a CountBadge"
	case d.visible != nil || d.disabled != nil || d.modalHeading != nil || d.modalDescription != nil || d.content != nil:
		return "reads no record: its VisibleFunc, DisabledFunc, ModalHeadingFunc, ModalDescriptionFunc and Content are a record action's, so show it by its Authorize, and word its confirmation with ModalHeading and ModalDescription"
	}

	return ""
}

// Nil for a modal that shows the same on every record.
func (d *Definition[M, I]) recordModal(inputs []bind.Input) func(ctx context.Context, record any) (schema.ActionModal, error) {
	if d.modalHeading == nil && d.modalDescription == nil && d.fill == nil {
		return nil
	}
	heading, description, fill := d.modalHeading, d.modalDescription, d.fill

	return func(ctx context.Context, record any) (schema.ActionModal, error) {
		var modal schema.ActionModal
		of := rows.As[M](record)
		if heading != nil {
			modal.Heading = new(heading(ctx, of))
		}
		if description != nil {
			modal.Description = new(description(ctx, of))
		}
		if fill == nil {
			return modal, nil
		}
		input, err := fill(ctx, of)
		if err != nil {
			return modal, err
		}
		modal.Fill, err = shownFill(ctx, inputs, input)

		return modal, err
	}
}

func shownFill(ctx context.Context, inputs []bind.Input, input any) (map[string]jsontext.Value, error) {
	access, err := bind.ResolveAccess(ctx, inputs)
	if err != nil {
		return nil, err
	}
	encoded, err := json.Marshal(input)
	if err != nil {
		return nil, err
	}
	var values map[string]jsontext.Value
	if err := json.Unmarshal(encoded, &values); err != nil {
		return nil, err
	}
	shown := map[string]jsontext.Value{}
	for _, field := range inputs {
		if value, ok := values[field.Field.Column]; ok && !field.Password && !access.IsHidden(field.Field.Column) {
			shown[field.Field.Column] = value
		}
	}
	access.HideItems(shown)

	return shown, nil
}

func (d *Definition[M, I]) bind(name string) (*bind.Action, error) {
	if d.name != "" {
		name = d.name
	}
	if !names.IsKebab(name) {
		return nil, fmt.Errorf("the action's name %q isn't in kebab case: set one with Name, such as %q", name, names.Kebab(name))
	}
	action := &bind.Action{
		Schema: schema.Action{
			Name:                           name,
			RequiresConfirmation:           d.requiresConfirmation,
			RequiresPasswordConfirmation:   optional.Of(d.confirmPassword),
			DeselectRecordsAfterCompletion: optional.Of(d.deselect),
			InModal:                        optional.Of(d.inModal),
			RequiresVersion:                optional.Of(d.requiresVersion),
		},
		Denied:              d.denied,
		Destructive:         d.destructive,
		Downloads:           d.downloads,
		Openable:            d.openable,
		Reveals:             d.reveals,
		Atomic:              d.atomic,
		WithoutTransactions: d.withoutTransactions,
		Undoable:            d.undoable,
		AbilityOwner:        d.abilityOwner,
	}
	var problems []error
	if d.reveals && (d.queued || d.downloads) {
		problems = append(problems, fmt.Errorf("the %s action Reveals values, which only the page that ran it shows: remove its Reveals, or its Queued, Downloads and Openable", name))
	}
	if d.abilityOwner != "" {
		if _, err := names.Ability(d.abilityOwner, "authorize"); err != nil {
			problems = append(problems, fmt.Errorf("the %s action's AbilityOwner %q names nothing: %w: give it an ASCII letter, then ASCII letters, digits and underscores", name, d.abilityOwner, err))
		}
	}
	if d.atomic && d.withoutTransactions {
		problems = append(problems, fmt.Errorf("the %s action is Atomic, so it runs in a transaction: remove its WithoutDatabaseTransactions", name))
	}
	if d.rateLimit != nil {
		action.RateLimit = &bind.RateLimit{Limit: *d.rateLimit}
		if notification := d.rateLimited; notification != nil {
			action.RateLimit.Notification = func(ctx context.Context, wait time.Duration) schema.Notification {
				return notification(wait).Toast(ctx)
			}
		}
	} else if d.rateLimited != nil {
		problems = append(problems, fmt.Errorf("the %s action has a RateLimitedNotificationFunc but no rate limit to go over: set its RateLimit", name))
	}
	var inputs []bind.Input
	if d.schema != nil {
		probe, in := bind.NewProbe[I]()
		probe.AllowStepHooks()
		probe.AllowUploads()
		bound, err := bind.Declared(func() (bind.Form, error) { return form.New(d.schema(in)...).BindForm(probe) })
		if err != nil {
			problems = append(problems, callsite.Within("the "+name+" action's modal", err))
		}
		if problem := bind.FormActionsProblem(bound.Actions, fmt.Sprintf("the %s action's modal", name)); problem != nil {
			problems = append(problems, problem)
		}
		for _, problem := range bind.UniqueProblems(bound.Inputs) {
			problems = append(problems, callsite.Within("the "+name+" action's modal", problem))
		}
		problems = append(problems, bind.TableSelectProblems(bound.Inputs, fmt.Sprintf("the %s action's modal", name))...)
		if problem := bind.MarkupProblem(bound.Entries, fmt.Sprintf("the %s action's modal", name)); problem != nil {
			problems = append(problems, problem)
		}
		action.Schema.Schema, action.Adjustments, action.StepHooks, inputs = bound.Schema.Components, bound.Adjustments, bound.StepHooks, bound.Inputs
	}
	action.Inputs = inputs
	problems = append(problems, d.bindSelection(action))
	if err := d.bindOptimistic(action); err != nil {
		problems = append(problems, err)
	}
	if err := d.bindQueued(action); err != nil {
		problems = append(problems, err)
	}
	if err := d.bindContent(action); err != nil {
		problems = append(problems, err)
	}
	d.trigger.apply(&action.Schema, str.UpperFirst(strings.ReplaceAll(name, "-", " ")))
	d.bindLabel(action)
	d.bindStyle(action)
	d.modal.apply(action)
	if len(d.keyBindings) > 0 {
		action.Schema.KeyBindings = new(written(d.keyBindings))
	}
	if action.Modal = d.recordModal(inputs); action.Modal != nil {
		action.Schema.RecordModal = new(true)
	}
	if d.visible != nil {
		visible := d.visible
		action.Visible = func(_ context.Context, record any) bool { return visible(rows.As[M](record)) }
	}
	if d.disabled != nil {
		disabled := d.disabled
		action.Disabled = func(_ context.Context, record any) bool { return disabled(rows.As[M](record)) }
	}
	action.NewInput = func() any { return new(I) }
	d.inputs = inputs

	return action, errors.Join(problems...)
}

func nameOf(action any) string {
	return names.Kebab(bind.TypeName(bind.TypeOf(action)))
}

func checkTarget[M, U any](target bind.ActionTarget, name string) error {
	model, user := reflect.TypeFor[M](), reflect.TypeFor[U]()
	if target.Model != nil && target.Model != model {
		return fmt.Errorf("the %s action runs on the records of %s, not the resource's %s", name, model, target.Model)
	}
	if target.User != nil && target.User != user {
		return fmt.Errorf("the %s action takes the user type %s, not the panel's, %s", name, user, target.User)
	}

	return nil
}

// Undoable offers to put back the form fields changed by the run.
func (d *Definition[M, I]) Undoable() *Definition[M, I] {
	d.undoable = true
	return d
}
