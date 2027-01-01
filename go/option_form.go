package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"net/http"
	"slices"
	"strings"

	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/str"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

// What a relationship select opens for the user: the option forms and the table of its related resource.
type selectModals struct {
	grant   bind.SelectModals
	related *resource
	// creates is the related resource as a create option form saves
	// through it, with the select's own form when it has one.
	creates *resource
	// records are those that the select offers.
	records *bind.Records
}

func (p *panel) createFormProblems(booted map[*resource]bool) []error {
	var problems []error
	p.createForms = map[*bind.Form]*resource{}
	for _, part := range p.partsOf(booted) {
		problems = append(problems, p.createFormsOf(booted, part.owner+": its", part.inputs)...)
		problems = append(problems, p.modalCreateForms(booted, part.owner, bind.Actions(part.actions))...)
	}

	return problems
}

func (p *panel) modalCreateForms(booted map[*resource]bool, owner string, actions []*bind.Action) []error {
	var problems []error
	for _, action := range actions {
		problems = append(problems, p.createFormsOf(booted, fmt.Sprintf("%s: the %s action's", owner, action.Schema.Name), action.Inputs)...)
		problems = append(problems, p.modalCreateForms(booted, owner, action.Footers)...)
	}

	return problems
}

func (p *panel) createFormsOf(booted map[*resource]bool, owner string, inputs []bind.Input) []error {
	var problems []error
	for path, input := range bind.FieldsOf(inputs, "") {
		if input.CreateForm == nil {
			continue
		}
		related, ok := p.resourceOf(input.Related)
		if !ok || !booted[related] {
			continue
		}
		creates, unsaved := related.creatingWith(*input.CreateForm)
		for _, problem := range unsaved {
			problems = append(problems, callsite.Within(fmt.Sprintf("halogen: %s %s select creates a record through a form that the %s resource can't save", owner, path, related.Labels().Slug), problem))
		}
		if creates != nil {
			p.createForms[input.CreateForm] = creates
		}
	}

	return problems
}

// creatingWith returns the resource as its create saves form in place of its
// own, under its policy, hooks and events.
func (r *resource) creatingWith(form bind.Form) (*resource, []error) {
	var problems []error
	for _, input := range form.Inputs {
		if !slices.ContainsFunc(r.resolved.inputs, func(own bind.Input) bool { return own.Field.Column == input.Field.Column }) {
			problems = append(problems, fmt.Errorf("the resource's own form has no field %s, which it could save", input.Field.Column))
		}
	}
	if r.lifecycle.createRecord == nil && !r.isStored() {
		required := requiredColumns(r.model.Type(), r.resolved.keyColumn)
		var missing []string
		for _, own := range r.resolved.inputs {
			column := own.Field.Column
			if slices.Contains(required, column) && own.Writes(schema.OperationCreate) && !slices.Contains(missing, column) &&
				!slices.ContainsFunc(form.Inputs, func(input bind.Input) bool { return input.Field.Column == column }) {
				missing = append(missing, column)
			}
		}
		if len(missing) > 0 {
			problems = append(problems, fmt.Errorf("it leaves out %s, whose column the model requires and the resource's own form fills on a create: add the field", strings.Join(missing, ", ")))
		}
		if fields := leftOut(form.Inputs, required); len(fields) > 0 {
			problems = append(problems, fmt.Errorf("a create could leave out %s, whose column the model requires: make the field Required, or give it a Default", strings.Join(fields, ", ")))
		}
	}
	problems = append(problems, narrowingProblems(form.Inputs, r.users.Type())...)
	if len(problems) > 0 {
		return nil, problems
	}
	creates := *r
	creates.resolved.inputs, creates.resolved.adjustments, creates.resolved.disabledWhen, creates.resolved.stepHooks = form.Inputs, form.Adjustments, nil, form.StepHooks
	creates.resolved.saveButtons = nil
	creates.resolved.actions.form = form.Actions
	creates.resolved.declared.Form = form.Schema
	revision, err := creates.declaration().revision()
	if err != nil {
		return nil, []error{fmt.Errorf("its schema doesn't encode as JSON: %w", err)}
	}
	creates.resolved.revision = revision

	return &creates, nil
}

// selectAsked returns the relationship select among inputs that r names, on the page that it names, which the user of
// access may change. An option form and a table are the select's own to offer, so any other field is a 403.
func selectAsked(r *web.Request, inputs []bind.Input, access bind.Access) (bind.Input, error) {
	chooses := func(input bind.Input) bool { return input.Related != nil || input.Morph != nil }
	offers := func(input bind.Input) bool { return chooses(input) || input.Items != nil }
	path := r.PathValue("field")
	_, input, ok := bind.Find(inputs, path, offers, bind.ShownOn(operationOf(r)))
	if _, locked := access.At(path); !ok || locked || !chooses(input) {
		return bind.Input{}, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return input, nil
}

// selectModalsOf returns the modals of the select among inputs that r names.
func (p *panel) selectModalsOf(r *web.Request, inputs []bind.Input, access bind.Access) (selectModals, bind.Input, error) {
	input, err := selectAsked(r, inputs, access)
	if err != nil {
		return selectModals{}, input, err
	}
	offered, err := p.selectModals(r, input)

	return offered[strings.TrimSpace(r.URL.Query().Get("parent"))], input, err
}

// selectModals returns the modals that field, a relationship select, opens for the user on ctx as its related resource
// allows them: its own under "", and those of a polymorphic relationship's record select under each type's name.
func (p *panel) selectModals(ctx context.Context, field bind.Input) (map[string]selectModals, error) {
	modals := map[string]selectModals{}
	for i, input := range field.Selects() {
		if !input.Modals.Any() || input.Related == nil {
			continue
		}
		related, ok := p.resourceOf(input.Related)
		if !ok {
			continue
		}
		canList, err := isAllowed(related.authorizeViewAny(ctx))
		if err != nil {
			return nil, err
		}
		if !canList {
			continue
		}
		grant := input.Modals
		if grant.CreateOptionForm {
			if grant.CreateOptionForm, err = isAllowed(related.authorizeCreate(ctx)); err != nil {
				return nil, err
			}
		}
		if !grant.Any() {
			continue
		}
		var kind string
		if field.Morph != nil {
			kind = field.Morph.Types[i].Name
		}
		modals[kind] = selectModals{grant: grant, related: related, creates: cmp.Or(p.createForms[input.CreateForm], related), records: input.Records}
	}

	return modals, nil
}

// grantingModals returns ctx for a page of a resource, whose selects open the modals that its user is allowed.
func grantingModals(ctx context.Context) context.Context {
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok || ctx.Value(declaredKey{}) != nil {
		return ctx
	}

	return bind.GrantingModals(ctx, func(ctx context.Context, field bind.Input) (map[string]bind.SelectModals, error) {
		modals, err := panel.selectModals(ctx, field)
		granted := make(map[string]bind.SelectModals, len(modals))
		for kind, of := range modals {
			if err := panel.refusesReached(ctx, of.related); web.StatusOf(err) == http.StatusPaymentRequired {
				continue
			} else if err != nil {
				return nil, err
			}
			granted[kind] = of.grant
		}
		return granted, err
	})
}

func (r *resource) findKey(ctx context.Context, key string) (any, error) {
	record, err := r.scoped(ctx).FromRouteBy(ctx, key, r.resolved.keyColumn)
	if err != nil {
		return nil, err
	}

	return record, r.loadRelated(ctx, record)
}

func (r *resource) optionOf(ctx context.Context, record any) (key, title string, err error) {
	value, err := model.RouteKey(record, r.resolved.keyColumn)
	if err != nil || r.resolved.titleColumn == "" {
		return fmt.Sprint(value), "", err
	}
	if driver, locale := r.titleTranslations(ctx); driver != nil {
		title, err = r.translatedTitle(ctx, driver, record, locale)
		return fmt.Sprint(value), title, err
	}
	named, err := model.RouteKey(record, r.resolved.titleColumn)

	return fmt.Sprint(value), fmt.Sprint(named), err
}

// An optionForm is the option form of a select that the user may open: chosen is the select, and resource the related
// one, whose create or edit it shows and saves.
type optionForm struct {
	*resourcePages
	chosen bind.Input
}

// formOptionForm answers for a select of the resource's own form, or of a relation manager's.
func (pg *resourcePages) formOptionForm(r *web.Request) *web.Response {
	access, err := pg.resource.fieldAccess(r)
	if err != nil {
		return web.Fail(err)
	}

	return pg.optionForm(r, pg.resource.resolved.inputs, access)
}

func (pg *resourcePages) relationOptionForm(r *web.Request) *web.Response {
	mp, err := pg.bindForms(r)
	if err != nil {
		return web.Fail(err)
	}

	return mp.formOptionForm(r)
}

// modalOptionForm answers for a select of an action's modal.
func (pg *resourcePages) modalOptionForm(r *web.Request, inputs []bind.Input) *web.Response {
	access, err := bind.ResolveAccess(r, inputs)
	if err != nil {
		return web.Fail(err)
	}

	return pg.optionForm(r, inputs, access)
}

// optionForm shows or saves the option form of the select among inputs that r names: the record's that its key names,
// or a create's without one.
func (pg *resourcePages) optionForm(r *web.Request, inputs []bind.Input, access bind.Access) *web.Response {
	// A refused save goes back with its toast, as every form's does.
	refused := web.Fail
	if r.Method != http.MethodGet {
		refused = func(err error) *web.Response { return pg.failed(r, err) }
	}
	modals, chosen, err := pg.panel.selectModalsOf(r, inputs, access)
	if err != nil {
		return refused(err)
	}
	creating := r.PathValue("key") == ""
	related, granted := modals.related, modals.grant.EditOptionForm
	if creating {
		related, granted = modals.creates, modals.grant.CreateOptionForm
	}
	if !granted {
		return refused(web.Errorf(http.StatusForbidden, "Forbidden"))
	}
	if err := pg.panel.refusesReached(r, related); err != nil {
		return refused(err)
	}
	// The related resource is the panel's, of its users.
	form := optionForm{&resourcePages{panel: pg.panel, resource: related}, chosen}
	switch {
	case creating && r.Method == http.MethodPost:
		return form.store(r)
	case creating:
		return form.create(r)
	case r.Method == http.MethodPatch:
		return form.update(r)
	}

	return form.edit(r)
}

func (related optionForm) create(r *web.Request) *web.Response {
	declared, err := related.resource.declaredFor(r)
	if err != nil {
		return web.Fail(err)
	}
	if declared.Form, err = related.resource.formOn(r, nil, declared.Form); err != nil {
		return web.Fail(err)
	}
	optionLabels, err := related.resource.defaultLabels(r, nil)
	if err != nil {
		return web.Fail(err)
	}
	labels := related.resource.Labels().In(r)

	return web.JSON(schema.OptionForm{
		Heading:      str.UpperFirst(related.panel.trans(r, "resources.pages.create.title", map[string]string{"label": labels.ModelLabel})),
		Resource:     labels.Slug,
		ResourceURL:  related.panel.base(r) + "/" + labels.Slug,
		Form:         declared.Form,
		IconNodes:    icons.Of(declared.Form),
		OptionLabels: optionLabels,
		FileURLs:     schema.FileURLs{},
		DownloadURLs: schema.FileURLs{},
	})
}

func (related optionForm) store(r *web.Request) *web.Response {
	writes, err := related.writes(r, nil, "")
	if err != nil {
		return related.failed(r, err)
	}
	sent, err := sentWrite(r, writeForm)
	if err != nil {
		return web.Fail(err)
	}
	var record any
	err = related.transaction(r, func(r *web.Request) error {
		record, err = writes.store(r, sent)
		return err
	})
	if err != nil {
		return related.failed(r, err)
	}

	return related.choose(r, record)
}

func (related optionForm) edit(r *web.Request) *web.Response {
	record, err := related.resource.findKey(r, r.PathValue("key"))
	if err != nil {
		return web.Fail(err)
	}
	if _, err := related.writes(r, record, schema.RecordAbilityUpdate); err != nil {
		return web.Fail(err)
	}
	attributes, err := related.resource.attributes(r, pageReader, record)
	if err != nil {
		return web.Fail(err)
	}
	// The modal has no place for the entries' links.
	if err := related.formEntries(r, record, schema.OperationEdit, attributes, map[string]string{}); err != nil {
		return web.Fail(err)
	}
	viewer := related.resource.filesFor(r, record, func() (bool, error) {
		return isAllowed(related.resource.authorize(r, schema.RecordAbilityView, record))
	})
	optionLabels, err := related.resource.optionLabels(r, schema.OperationEdit, record)
	if err != nil {
		return web.Fail(err)
	}
	fileURLs, err := upload.FileURLs(r, related.resource.formInputs(), attributes, viewer)
	if err != nil {
		return web.Fail(err)
	}
	downloadURLs, err := upload.DownloadURLs(r, related.resource.formInputs(), attributes, viewer)
	if err != nil {
		return web.Fail(err)
	}
	fileDetails, err := upload.FileDetails(r, related.resource.formInputs(), attributes, viewer)
	if err != nil {
		return web.Fail(err)
	}
	declared, err := related.resource.declaredFor(r)
	if err != nil {
		return web.Fail(err)
	}
	locked, err := related.resource.lockedForm(r, record)
	if err != nil {
		return web.Fail(err)
	}
	if locked != nil {
		declared.Form = *locked
	} else if declared.Form, err = related.resource.formOn(r, record, declared.Form); err != nil {
		return web.Fail(err)
	}
	key, err := related.resource.routeKeyOf(record)
	if err != nil {
		return web.Fail(err)
	}
	labels := related.resource.Labels().In(r)

	return web.JSON(schema.OptionForm{
		Heading:      str.UpperFirst(related.panel.trans(r, "resources.pages.edit.title", map[string]string{"title": labels.ModelLabel})),
		Resource:     labels.Slug,
		ResourceURL:  related.panel.base(r) + "/" + labels.Slug,
		Form:         declared.Form,
		IconNodes:    icons.Of(declared.Form),
		Record:       schema.NewNullable(map[string]jsontext.Value(attributes)),
		RecordKey:    &key,
		OptionLabels: optionLabels,
		FileURLs:     fileURLs,
		DownloadURLs: downloadURLs,
		FileDetails:  fileDetails,
	})
}

// A save that another save overtook goes back with the conflict flash, as the edit page's does.
func (related optionForm) update(r *web.Request) *web.Response {
	record, err := related.resource.findKey(r, r.PathValue("key"))
	if err != nil {
		return related.failed(r, err)
	}
	writes, err := related.writes(r, record, schema.RecordAbilityUpdate)
	if err != nil {
		return related.failed(r, err)
	}
	sent, err := sentWrite(r, writeForm)
	if err != nil {
		return web.Fail(err)
	}
	if sent.check != nil {
		return precognitionResponse(writes.update(r, record, sent))
	}
	if sent, err = writes.atVersion(r, record, sent); err != nil {
		return related.failed(r, err)
	}
	err = related.transaction(r, func(r *web.Request) error { return writes.update(r, record, sent) })
	if conflict, ok := errors.AsType[*conflictError](err); ok {
		conflict.flash(r)
		return web.Back()
	}
	if err != nil {
		return related.failed(r, err)
	}

	return related.choose(r, record)
}

func (related optionForm) choose(r *web.Request, record any) *web.Response {
	key, title, err := related.resource.optionOf(r, record)
	if err != nil {
		return web.Fail(err)
	}
	option := schema.SelectOption{Value: key, Label: cmp.Or(title, key)}
	found, err := optionsOf(r, related.chosen.OfMorph(r.URL.Query().Get("parent")), []string{key})
	if err != nil {
		return web.Fail(err)
	}
	if len(found) > 0 {
		option = found[0]
	}
	inertia.Flash(r, "option", option)

	return web.Back()
}
