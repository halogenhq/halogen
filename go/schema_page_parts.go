package halogen

import (
	"context"
	"fmt"
	"net/http"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// HeaderActions sets the actions in the page's header, page actions that
// run on no record, at POST {panel}/{slug}/actions/{action}, under the
// page's ability and each action's own.
func (pg *Page[D, U]) HeaderActions(items ...action.Item) *Page[D, U] {
	pg.engine.headerActions = items

	return pg
}

// HeadingFunc sets the page's heading for the user and the data that its
// mount gave them, nil without one, in place of its title.
func (pg *Page[D, U]) HeadingFunc(heading func(user *U, data *D) string) *Page[D, U] {
	pg.engine.heading = textOver(heading)

	return pg
}

// SubheadingFunc sets the line under the page's heading for the user and
// the data that its mount gave them, nil without one, or none for "".
func (pg *Page[D, U]) SubheadingFunc(subheading func(user *U, data *D) string) *Page[D, U] {
	pg.engine.subheadingFunc = textOver(subheading)

	return pg
}

// SubmitLabelFunc sets the label of the form's submit button for the user
// and the data that its mount gave them, nil without one, or the page's
// SubmitLabel for "".
func (pg *Page[D, U]) SubmitLabelFunc(label func(user *U, data *D) string) *Page[D, U] {
	pg.engine.submitLabelFunc = textOver(label)

	return pg
}

// HeaderWidgets places widgets above the page's form, each under its own
// VisibleFor.
func (pg *Page[D, U]) HeaderWidgets(widgets ...WidgetItem) *Page[D, U] {
	pg.engine.widgets[0] = widgets

	return pg
}

// FooterWidgets places widgets below the page's form, as HeaderWidgets
// places them above.
func (pg *Page[D, U]) FooterWidgets(widgets ...WidgetItem) *Page[D, U] {
	pg.engine.widgets[1] = widgets

	return pg
}

// A host's function over the request's user and a page's data, as the engine holds it, and nil without one.

func textOver[D, U any](text func(user *U, data *D) string) func(ctx context.Context, data any) string {
	if text == nil {
		return nil
	}

	return func(ctx context.Context, data any) string { return text(auth.User[U](ctx), rows.As[D](data)) }
}

func submittedOver[D, U, V any](submitted func(ctx context.Context, user *U, data D) (V, error)) func(ctx context.Context, data any) (V, error) {
	if submitted == nil {
		return nil
	}

	return func(ctx context.Context, data any) (V, error) {
		return submitted(ctx, auth.User[U](ctx), *rows.As[D](data))
	}
}

func (pg *schemaPage) bootParts(form bind.Form) []error {
	var problems []error
	bound, actionProblems := bindHeaderActions(pg.headerActions, pg.user)
	pg.boundHeader, problems = bound, append(problems, actionProblems...)
	pg.formActions = form.Actions
	names := map[string]bool{}
	for _, action := range form.Actions {
		if !action.IsServer() {
			continue
		}
		if names[action.Schema.Name] {
			problems = append(problems, fmt.Errorf("its form has the %s form action twice: show it once", action.Schema.Name))
		}
		names[action.Schema.Name] = true
		if action.User != nil && action.User != pg.user {
			problems = append(problems, fmt.Errorf("its form's %s action takes the user type %s, but the panel's is %s", action.Schema.Name, action.User, pg.user))
		}
	}
	for _, input := range form.Inputs {
		if input.Unique {
			problems = append(problems, fmt.Errorf("its form can't have the unique rule of %s, which needs a table: name the column that it checks, as in UniqueIn(func(p *models.Product) *string { return &p.SKU }), or with UniqueInWhere in place of UniqueWhere", input.Field.Column))
		}
	}
	problems = append(problems, narrowingProblems(form.Inputs, pg.user)...)
	// A read-only form and a record page's have no route that takes their state.
	if pg.submit == nil || pg.record != nil {
		owner := "its read-only form"
		if pg.submit != nil {
			owner = "its form"
		}
		if problem := bind.FormActionsProblem(form.Actions, owner); problem != nil {
			problems = append(problems, problem)
		}
		for path, input := range fieldsOf(form.Inputs, "") {
			if input.StateUpdated != nil {
				problems = append(problems, fmt.Errorf("%s can't run the AfterStateUpdated of %s: only the forms of a resource and of a schema page that submits send their state", owner, path))
			}
		}
	}
	target := bind.WidgetTarget{User: pg.user, Filters: reflect.TypeFor[struct{}]()}
	for i, place := range []string{"header widget", "footer widget"} {
		widgets, widgetProblems := bindWidgets(pg.widgets[i], target, place)
		pg.boundWidgets[i], problems = widgets, append(problems, widgetProblems...)
		for _, widget := range widgets {
			if len(widget.Pages) > 0 {
				problems = append(problems, fmt.Errorf("its %s %s is placed on a resource's page with On, but a page shows each of its widgets: leave On to a resource's header and footer widgets", place, widget.Name))
			}
		}
	}
	for _, above := range pg.boundWidgets[0] {
		if slices.ContainsFunc(pg.boundWidgets[1], func(below bind.Widget) bool { return below.Name == above.Name }) {
			problems = append(problems, fmt.Errorf("it shows the %s widget in both its header and its footer, whose data one prop would hold", above.Name))
		}
	}
	for i, problem := range problems {
		problems[i] = fmt.Errorf("%s: %w", pg.place(pg.slug), problem)
	}

	return problems
}

func (pg *schemaPage) partRoutes(p *panel, route *routing.Router) {
	path, name := "/"+pg.path(), dotted(pg.path())
	precognitive(route).Post(path+"/actions/{action}", func(r *web.Request) *web.Response {
		if err := pg.allows(r); err != nil {
			return web.Fail(err)
		}
		return runHeaderAction(p, r, pg.boundHeader, pg.path())
	}).Name(name + ".actions")
	if pg.submit == nil {
		return
	}
	route.Post(path+"/form-actions/{action}", func(r *web.Request) *web.Response { return pg.formAction(p, r) }).Name(name + ".form-actions")
	reading(route).Post(path+"/form-state", pg.formState).Name(name + ".form-state").Middleware(precognitionThrottle)
	reading(route).Get(path+"/fields/{field}/options", func(r *web.Request) *web.Response { return pg.options(p, r) }).Name(name + ".fields.options")
}

func (pg *schemaPage) submitter(ctx context.Context) (schema.Operation, error) {
	if err := pg.allows(ctx); err != nil {
		return "", err
	}
	if err := pg.maySubmit(ctx); err != nil {
		return "", err
	}
	data, err := pg.mounted(ctx)
	if err != nil {
		return "", err
	}

	return pg.operation(data != nil, true), nil
}

func (pg *schemaPage) formAction(p *panel, r *web.Request) *web.Response {
	operation, err := pg.submitter(r)
	if err != nil {
		return web.Fail(err)
	}
	var run formActionRun
	if err := r.ValidateInto(&run); err != nil {
		return web.Fail(err)
	}
	name := r.PathValue("action")
	at := slices.IndexFunc(pg.formActions, func(action bind.FormAction) bool {
		return action.IsServer() && action.Schema.Name == name
	})
	if at < 0 {
		return web.Abort(http.StatusNotFound)
	}
	action := pg.formActions[at]
	reach, err := pg.reach(r, operation)
	if err != nil {
		return web.Fail(err)
	}
	if action.Field != "" && !reach.isShown(action.Field) {
		return web.Abort(http.StatusNotFound)
	}
	if action.Authorize != nil {
		if err := action.Authorize(r, nil); err != nil {
			return web.Fail(err)
		}
	}
	pages := &resourcePages{panel: p}
	if err := pages.throttle(r, action.RateLimit, "form:page:"+pg.path()+"|"+name); err != nil {
		return web.Fail(err)
	}
	state, err := stateOf(run.State)
	if err != nil {
		return web.Fail(err)
	}
	result, err := p.runFormAction(r, action, reach, state)
	if err != nil {
		// The browser reads the answer itself, and shows a failure's
		// message as a toast.
		return web.Fail(err)
	}

	return web.JSON(result)
}

// The route shares Precognition's throttle.
func (pg *schemaPage) formState(r *web.Request) *web.Response {
	operation, err := pg.submitter(r)
	if err != nil {
		return web.Fail(err)
	}
	var update formStateUpdate
	if err := r.ValidateInto(&update, rule.Field(&update.Field, rule.Required)); err != nil {
		return web.Fail(err)
	}
	state, err := stateOf(update.State)
	if err != nil {
		return web.Fail(err)
	}
	patch, err := updateState(r, pg.inputs, operation, update.Field, state)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(patch)
}

// A read-only select shows its choice from the page's option labels and never searches.
func (pg *schemaPage) options(p *panel, r *web.Request) *web.Response {
	operation, err := pg.submitter(r)
	if err != nil {
		return web.Fail(err)
	}
	reach, err := pg.reach(r, operation)
	if err != nil {
		return web.Fail(err)
	}
	field := r.PathValue("field")
	owner, _, _ := strings.Cut(field, ".")
	for path, input := range optionFields(pg.inputs) {
		if path != field {
			continue
		}
		if operation == schema.OperationView || !reach.isShown(owner) || !reach.isWritable(owner) {
			return web.Abort(http.StatusForbidden)
		}
		query := optionsQueryOf(r)
		if input.Related != nil {
			pages := &resourcePages{panel: p}
			if query.Related, err = pages.related(r, input.Related); err != nil {
				return web.Fail(err)
			}
		}
		options, err := input.Options(r, boundQuery(r, query))
		if err != nil {
			return web.Fail(err)
		}
		return web.JSON(nonNil(options))
	}

	return web.Abort(http.StatusNotFound)
}

func (pg *schemaPage) optionLabels(ctx context.Context, p *panel, record schema.ResourceRecord) (schema.OptionLabels, error) {
	labels, err := itemOptionLabels(ctx, pg.inputs, func() (schema.ResourceRecord, error) { return record, nil })
	if err != nil {
		return nil, err
	}
	for _, input := range pg.inputs {
		if input.OptionLabels == nil || input.Related == nil && !input.SearchResults {
			continue
		}
		if input.Related != nil {
			related, ok := p.resourceOf(input.Related)
			if !ok {
				continue
			}
			allowed, err := isAllowed(related.authorizeViewAny(ctx))
			if err != nil {
				return nil, err
			}
			if !allowed {
				continue
			}
		}
		label, ok, err := chosenLabel(ctx, input, record[input.Field.Column])
		if err != nil {
			return nil, err
		}
		if ok {
			labels[input.Field.Column] = label
		}
	}

	return labels, nil
}

func (pg *schemaPage) reach(ctx context.Context, operation schema.Operation) (reach, error) {
	access, err := bind.ResolveAccess(ctx, pg.inputs)
	if err != nil {
		return reach{}, err
	}

	return reach{inputs: pg.inputs, access: access, operation: operation}, nil
}

func (pg *schemaPage) formActionStates(r *web.Request, operation schema.Operation) (map[string]schema.RecordActionState, error) {
	states := map[string]schema.RecordActionState{}
	if operation == schema.OperationView {
		return states, nil
	}
	reach, err := pg.reach(r, operation)
	if err != nil {
		return nil, err
	}
	for _, action := range pg.formActions {
		if !action.IsServer() || (action.Field != "" && !reach.isShown(action.Field)) {
			continue
		}
		state := schema.RecordActionState{}
		if action.Authorize != nil {
			denial, err := denialOf(action.Authorize(r, nil))
			if err != nil {
				return nil, err
			}
			if denial != nil {
				message, ok := denialMessage(denial)
				switch {
				case ok && action.Denied == bind.DeniedTooltip:
					state = schema.RecordActionState{Disabled: new(true), Tooltip: &message}
				case ok && action.Denied == bind.DeniedNotification:
					state = schema.RecordActionState{AuthorizationNotification: &message}
				default:
					continue
				}
			}
		}
		states[action.Schema.Name] = state
	}

	return states, nil
}

func (pg *schemaPage) showParts(p *panel, r *web.Request, data any, operation schema.Operation, props *pages.PagesShow) (inertia.Props, error) {
	page := &props.Page
	if pg.heading != nil {
		page.Title = pg.heading(r, data)
	}
	if pg.subheadingFunc != nil {
		if subheading := pg.subheadingFunc(r, data); subheading != "" {
			page.Subheading = &subheading
		}
	}
	if pg.submitLabelFunc != nil {
		if label := pg.submitLabelFunc(r, data); label != "" {
			page.SubmitLabel = &label
		}
	}
	header, err := actionSchema(r, pg.boundHeader)
	if err != nil {
		return nil, err
	}
	page.HeaderActions = header
	if props.ActionStates, err = headerActionStates(p, r, pg.boundHeader); err != nil {
		return nil, err
	}
	props.ActionBadges = actionBadges(pg.boundHeader, props.ActionStates)
	if props.FormActions, err = pg.formActionStates(r, operation); err != nil {
		return nil, err
	}
	extra := inertia.Props{}
	if props.HeaderWidgets, err = p.widgetProps(r, pg.boundWidgets[0], bind.WidgetRun{}, extra); err != nil {
		return nil, err
	}
	if props.FooterWidgets, err = p.widgetProps(r, pg.boundWidgets[1], bind.WidgetRun{}, extra); err != nil {
		return nil, err
	}

	return extra, nil
}
