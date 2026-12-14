package halogen

import (
	"context"
	"fmt"
	"net/http"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/inertia"
	"go.laravel.com/routing"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// HeaderActions sets the actions in the page's header, page actions that
// run on no record, at POST {panel}/{slug}/actions/{action}, under the
// page's ability and each action's own.
func (pg *Page[D, U]) HeaderActions(items ...action.Item) *Page[D, U] {
	pg.headerActions = items

	return pg
}

// HeadingFunc sets the page's heading for the user and the data that its
// mount gave them, nil without one, in place of its title.
func (pg *Page[D, U]) HeadingFunc(heading func(user *U, data *D) string) *Page[D, U] {
	pg.heading = func(_ context.Context, user *U, data *D) string { return heading(user, data) }

	return pg
}

// SubheadingFunc sets the line under the page's heading for the user and
// the data that its mount gave them, nil without one, or none for "".
func (pg *Page[D, U]) SubheadingFunc(subheading func(user *U, data *D) string) *Page[D, U] {
	pg.subheadingFunc = subheading

	return pg
}

// SubmitLabelFunc sets the label of the form's submit button for the user
// and the data that its mount gave them, nil without one, or the page's
// SubmitLabel for "".
func (pg *Page[D, U]) SubmitLabelFunc(label func(user *U, data *D) string) *Page[D, U] {
	pg.submitLabelFunc = label

	return pg
}

// HeaderWidgets places widgets above the page's form, each under its own
// VisibleFor.
func (pg *Page[D, U]) HeaderWidgets(widgets ...WidgetItem) *Page[D, U] {
	pg.widgets[0] = widgets

	return pg
}

// FooterWidgets places widgets below the page's form, as HeaderWidgets
// places them above.
func (pg *Page[D, U]) FooterWidgets(widgets ...WidgetItem) *Page[D, U] {
	pg.widgets[1] = widgets

	return pg
}

// bootParts binds the page's header actions, its form's actions and its
// widgets, and returns their problems.
func (pg *Page[D, U]) bootParts(form bind.Form) []error {
	user := reflect.TypeFor[U]()
	var problems []error
	bound, actionProblems := bindHeaderActions(pg.headerActions, user)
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
		if action.User != nil && action.User != user {
			problems = append(problems, fmt.Errorf("its form's %s action takes the user type %s, but the panel's is %s", action.Schema.Name, action.User, user))
		}
	}
	// A page without a submit shows its form read-only, which sends no
	// state to the server.
	if pg.submit == nil {
		if problem := bind.FormActionsProblem(form.Actions, "its read-only form"); problem != nil {
			problems = append(problems, problem)
		}
		for _, input := range form.Inputs {
			if input.StateUpdated != nil {
				problems = append(problems, fmt.Errorf("its read-only form can't run the AfterStateUpdated of %s: only the forms of a resource and of a schema page that submits send their state", input.Field.Column))
			}
		}
	}
	target := bind.WidgetTarget{User: user, Filters: reflect.TypeFor[struct{}]()}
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
		problems[i] = fmt.Errorf("halogen: the %s page: %w", pg.slug, problem)
	}

	return problems
}

// partRoutes registers the routes of the page's header actions, and with a
// submit, of its form's actions and its live fields' changes.
func (pg *Page[D, U]) partRoutes(p *Panel[U], route *routing.Router) {
	path, name := "/"+pg.path(), dotted(pg.path())
	route.Post(path+"/actions/{action}", func(r *web.Request) *web.Response {
		if err := pg.allows(r); err != nil {
			return web.Fail(err)
		}
		return runHeaderAction(p, r, pg.boundHeader, pg.path())
	}).Name(name + ".actions").Middleware(web.MiddlewareFunc(handlePrecognitiveRequests))
	if pg.submit == nil {
		return
	}
	route.Post(path+"/form-actions/{action}", func(r *web.Request) *web.Response { return pg.formAction(p, r) }).Name(name + ".form-actions")
	route.Post(path+"/form-state", pg.formState).Name(name + ".form-state").Middleware(precognitionThrottle)
}

// submitter returns the operation of the form for the user on ctx, who may
// open the page and submit it: a 403 with the denial's message for one who
// may not.
func (pg *Page[D, U]) submitter(ctx context.Context) (schema.Operation, error) {
	if err := pg.allows(ctx); err != nil {
		return "", err
	}
	if err := authorizeWith(ctx, pg.submitAccess); err != nil {
		return "", err
	}
	data, err := pg.mounted(ctx)
	if err != nil {
		return "", err
	}

	return pg.operation(data != nil, true), nil
}

// formAction runs a form action of the page's form on the server, POST
// {panel}/{slug}/form-actions/{action}, over the form's state, and answers
// what it changed, a FormActionResult, as a resource's form does. It runs
// under the page's ability and the submit's, then the action's own
// Authorize, and writes nothing of the form. An action that the page
// doesn't show the user, such as one beside a field hidden from them, is a
// 404.
func (pg *Page[D, U]) formAction(p *Panel[U], r *web.Request) *web.Response {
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
	pages := &resourcePages[U]{panel: p}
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

// formState answers POST {panel}/{slug}/form-state, a live field's change,
// with what its AfterStateUpdated changed in the form, a FormStatePatch,
// under the page's ability and the submit's. A field without the hook is a
// 404. The route shares Precognition's throttle.
func (pg *Page[D, U]) formState(r *web.Request) *web.Response {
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

// reach returns what the user on ctx may read and change of the page's form
// on operation's page.
func (pg *Page[D, U]) reach(ctx context.Context, operation schema.Operation) (reach, error) {
	access, err := bind.ResolveAccess(ctx, pg.inputs)
	if err != nil {
		return reach{}, err
	}

	return reach{inputs: pg.inputs, access: access, operation: operation}, nil
}

// formActionStates returns what each of the form's actions that run on the
// server is for the user on operation's page, by name, as a resource's
// form's are.
func (pg *Page[D, U]) formActionStates(r *web.Request, operation schema.Operation) (map[string]schema.RecordActionState, error) {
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

// showParts gives page and props what the page shows the user beside its
// form: its heading, subheading and submit label for them, its header
// actions and their states, its form's actions' states, and its widgets
// with the props of their data.
func (pg *Page[D, U]) showParts(p *Panel[U], r *web.Request, data *D, operation schema.Operation, props *pages.PagesShow) (inertia.Props, error) {
	user, page := auth.User[U](r), &props.Page
	if pg.heading != nil {
		page.Title = pg.heading(r, user, data)
	}
	if pg.subheadingFunc != nil {
		if subheading := pg.subheadingFunc(user, data); subheading != "" {
			page.Subheading = &subheading
		}
	}
	if pg.submitLabelFunc != nil {
		if label := pg.submitLabelFunc(user, data); label != "" {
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
