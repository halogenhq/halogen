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

// modalsKey is the key of the modals of the select field that r names, or
// of the type that its parent names for a polymorphic relationship's record
// select.
func modalsKey(r *web.Request) string {
	field := r.PathValue("field")
	if kind := strings.TrimSpace(r.URL.Query().Get("parent")); kind != "" {
		return bind.TypeModalsKey(field, kind)
	}

	return field
}

func (p *panel) createFormProblems(booted map[*resource]bool) []error {
	var problems []error
	for _, r := range p.resources {
		if !booted[r] {
			continue
		}
		for _, input := range r.resolved.inputs {
			if input.CreateForm == nil {
				continue
			}
			related, ok := p.resourceOf(input.Related)
			if !ok || !booted[related] {
				continue
			}
			creates, unsaved := related.creatingWith(*input.CreateForm)
			for _, problem := range unsaved {
				problems = append(problems, callsite.Within(fmt.Sprintf("halogen: the %s panel's %s resource: its %s select creates a record through a form that the %s resource can't save", p.id, r.Labels().Slug, input.Field.Column, related.Labels().Slug), problem))
			}
			if creates == nil {
				continue
			}
			if r.resolved.createForms == nil {
				r.resolved.createForms = map[*bind.Form]*resource{}
			}
			r.resolved.createForms[input.CreateForm] = creates
		}
		for _, list := range r.resolved.lensLists {
			list.resolved.createForms = r.resolved.createForms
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
	creates.resolved.actions.form = form.Actions
	creates.resolved.declared.Form = form.Schema
	revision, err := creates.declaration().revision()
	if err != nil {
		return nil, []error{fmt.Errorf("its schema doesn't encode as JSON: %w", err)}
	}
	creates.resolved.revision = revision

	return &creates, nil
}

func (r *resource) selectModals(ctx context.Context) (map[string]selectModals, error) {
	return r.selectModalsOf(ctx, r.resolved.inputs)
}

// selectAsked returns the relationship select that q names, on the page that it names.
func (r *resource) selectAsked(q *web.Request) (bind.Input, bool) {
	chooses := func(input bind.Input) bool { return input.Related != nil || input.Morph != nil }

	return bind.InputAt(r.resolved.inputs, q.PathValue("field"), chooses, bind.ShownOn(operationOf(q)))
}

// selectModalsAsked returns the modals of the select that q names, on the page that it names.
func (r *resource) selectModalsAsked(q *web.Request) (selectModals, error) {
	input, ok := r.selectAsked(q)
	if !ok {
		return selectModals{}, nil
	}
	offered, err := r.selectModalsOf(q, []bind.Input{input})

	return offered[modalsKey(q)], err
}

func (r *resource) selectModalsOf(ctx context.Context, inputs []bind.Input) (map[string]selectModals, error) {
	access, err := r.fieldAccess(ctx)
	if err != nil {
		return nil, err
	}
	modals := map[string]selectModals{}
	panel, ok := ctx.Value(panelKey{}).(*panel)
	if !ok {
		return modals, nil
	}
	for _, field := range inputs {
		if access.IsLocked(field.Field.Column) {
			continue
		}
		for _, input := range field.Selects() {
			if err := r.grantSelectModals(ctx, panel, field, input, modals); err != nil {
				return nil, err
			}
		}
	}

	return modals, nil
}

// grantSelectModals grants the modals of input, a relationship select or a
// type of field's polymorphic one, as its related resource allows them.
func (r *resource) grantSelectModals(ctx context.Context, panel *panel, field, input bind.Input, modals map[string]selectModals) error {
	offered, column := input.Modals, input.Field.Column
	if !offered.Any() || input.Related == nil {
		return nil
	}
	if field.Morph != nil {
		for _, of := range field.Morph.Types {
			if of.Related == input.Related {
				column = bind.TypeModalsKey(column, of.Name)
			}
		}
	}
	related, ok := panel.resourceOf(input.Related)
	if !ok {
		return nil
	}
	canList, err := isAllowed(related.authorizeViewAny(ctx))
	if err != nil || !canList {
		return err
	}
	grant := offered
	if offered.CreateOptionForm {
		if grant.CreateOptionForm, err = isAllowed(related.authorizeCreate(ctx)); err != nil {
			return err
		}
	}
	if grant.Any() {
		modals[column] = selectModals{grant: grant, related: related, creates: cmp.Or(r.resolved.createForms[input.CreateForm], related), records: input.Records}
	}

	return nil
}

func (r *resource) findKey(ctx context.Context, key string) (any, error) {
	record, err := r.scoped(ctx).FromRouteBy(ctx, key, r.resolved.keyColumn)
	if err != nil {
		return nil, err
	}

	return record, r.loadRelated(ctx, record)
}

func (r *resource) optionOf(record any) (key, title string, err error) {
	value, err := model.RouteKey(record, r.resolved.keyColumn)
	if err != nil || r.resolved.titleColumn == "" {
		return fmt.Sprint(value), "", err
	}
	named, err := model.RouteKey(record, r.resolved.titleColumn)

	return fmt.Sprint(value), fmt.Sprint(named), err
}

func (pg *resourcePages) optionFormOf(r *web.Request, creating bool) (*resourcePages, error) {
	form, err := pg.resource.selectModalsAsked(r)
	if err != nil {
		return nil, err
	}
	related, granted := form.related, form.grant.EditOptionForm
	if creating {
		related, granted = form.creates, form.grant.CreateOptionForm
	}
	if !granted {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	// The related resource is the panel's, of its users.
	return &resourcePages{panel: pg.panel, resource: related}, nil
}

func (pg *resourcePages) optionFormCreate(r *web.Request) *web.Response {
	related, err := pg.optionFormOf(r, true)
	if err != nil {
		return web.Fail(err)
	}
	declared, err := related.resource.declaredFor(r)
	if err != nil {
		return web.Fail(err)
	}
	if declared.Form, err = related.resource.formOn(r, nil, declared.Form); err != nil {
		return web.Fail(err)
	}
	labels := related.resource.Labels().In(r)

	return web.JSON(schema.OptionForm{
		Heading:      str.UpperFirst(pg.panel.trans(r, "resources.pages.create.title", map[string]string{"label": labels.ModelLabel})),
		Resource:     labels.Slug,
		ResourceURL:  pg.panel.base(r) + "/" + labels.Slug,
		Form:         declared.Form,
		IconNodes:    icons.Of(declared.Form),
		OptionLabels: schema.OptionLabels{},
		FileURLs:     schema.FileURLs{},
		DownloadURLs: schema.FileURLs{},
	})
}

func (pg *resourcePages) optionFormStore(r *web.Request) *web.Response {
	related, err := pg.optionFormOf(r, true)
	if err != nil {
		return web.Fail(err)
	}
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

	return pg.chooseOption(r, related, record)
}

func (pg *resourcePages) optionFormEdit(r *web.Request) *web.Response {
	related, err := pg.optionFormOf(r, false)
	if err != nil {
		return web.Fail(err)
	}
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
	canView, err := isAllowed(related.resource.authorize(r, schema.RecordAbilityView, record))
	if err != nil {
		return web.Fail(err)
	}
	optionLabels, err := related.optionLabels(r, record)
	if err != nil {
		return web.Fail(err)
	}
	fileURLs, err := upload.FileURLs(r, related.resource.formInputs(), attributes, canView)
	if err != nil {
		return web.Fail(err)
	}
	downloadURLs, err := upload.DownloadURLs(r, related.resource.formInputs(), attributes, canView)
	if err != nil {
		return web.Fail(err)
	}
	fileDetails, err := upload.FileDetails(r, related.resource.formInputs(), attributes, canView)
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
		Heading:      str.UpperFirst(pg.panel.trans(r, "resources.pages.edit.title", map[string]string{"title": labels.ModelLabel})),
		Resource:     labels.Slug,
		ResourceURL:  pg.panel.base(r) + "/" + labels.Slug,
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

// The modal holds no version, so a save that another save overtook is a 409.
func (pg *resourcePages) optionFormUpdate(r *web.Request) *web.Response {
	related, err := pg.optionFormOf(r, false)
	if err != nil {
		return web.Fail(err)
	}
	record, err := related.resource.findKey(r, r.PathValue("key"))
	if err != nil {
		return web.Fail(err)
	}
	writes, err := related.writes(r, record, schema.RecordAbilityUpdate)
	if err != nil {
		return related.failed(r, err)
	}
	sent, err := sentWrite(r, writeForm)
	if err != nil {
		return web.Fail(err)
	}
	err = related.transaction(r, func(r *web.Request) error { return writes.update(r, record, sent) })
	if _, ok := errors.AsType[*conflictError](err); ok {
		return web.Abort(http.StatusConflict)
	}
	if err != nil {
		return related.failed(r, err)
	}

	return pg.chooseOption(r, related, record)
}

func (pg *resourcePages) chooseOption(r *web.Request, related *resourcePages, record any) *web.Response {
	key, title, err := related.resource.optionOf(record)
	if err != nil {
		return web.Fail(err)
	}
	option := schema.SelectOption{Value: key, Label: cmp.Or(title, key)}
	if input, ok := pg.resource.selectAsked(r); ok {
		found, err := optionsOf(r, input.OfMorph(r.URL.Query().Get("parent")), []string{key})
		if err != nil {
			return web.Fail(err)
		}
		if len(found) > 0 {
			option = found[0]
		}
	}
	inertia.Flash(r, "option", option)

	return web.Back()
}
