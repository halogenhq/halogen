package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"net/http"

	"go.laravel.com/inertia"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// optionForm is what a relationship select's option forms let one user do,
// with the related model's resource that serves them.
type optionForm struct {
	grant   bind.OptionForms
	related optionFormTarget
}

// optionFormTarget is the related resource of an option form, which finds
// the chosen record by the key that the select holds and labels the records
// that it saves.
type optionFormTarget interface {
	AnyResource
	// findKey returns the record whose key is key within the resource's
	// scope, or a 404.
	findKey(ctx context.Context, key string) (any, error)
	// optionOf returns record's key, as a select holds it, and its title,
	// or "" for a resource without one.
	optionOf(record any) (key, title string, err error)
}

// optionForms returns the option forms that the user on ctx may open, by
// the column of their relationship select: a create form when the related
// model's resource in the panel lets them list and create its records, and
// an edit form when it lets them list them, which then checks the update of
// each record. A select that the user may not change gets neither.
func (r *Resource[M, U]) optionForms(ctx context.Context) (map[string]optionForm, error) {
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return nil, err
	}

	return r.grantedOptionForms(ctx, access)
}

// grantedOptionForms returns the option forms that the user on ctx, whose
// access to the form's fields is access, may open.
func (r *Resource[M, U]) grantedOptionForms(ctx context.Context, access bind.Access) (map[string]optionForm, error) {
	forms := map[string]optionForm{}
	panel, ok := ctx.Value(panelKey{}).(requestPanel)
	if !ok {
		return forms, nil
	}
	for _, input := range r.inputs {
		offered, column := input.OptionForms, input.Field.Column
		if !offered.Create && !offered.Edit || input.Related == nil || access.IsLocked(column) {
			continue
		}
		scoped, ok := panel.resourceOf(input.Related)
		if !ok {
			continue
		}
		related, ok := scoped.(optionFormTarget)
		_, writes := scoped.(ResourceWrites)
		if !ok || !writes {
			continue
		}
		canList, err := isAllowed(related.AuthorizeViewAny(ctx))
		if err != nil {
			return nil, err
		}
		if !canList {
			continue
		}
		grant := bind.OptionForms{Edit: offered.Edit}
		if offered.Create {
			if grant.Create, err = isAllowed(related.AuthorizeCreate(ctx)); err != nil {
				return nil, err
			}
		}
		if grant.Create || grant.Edit {
			forms[column] = optionForm{grant: grant, related: related}
		}
	}

	return forms, nil
}

// grantOptionForms returns form with the option forms that the user on
// ctx, whose access to its fields is access, may open marked on their
// selects.
func (r *Resource[M, U]) grantOptionForms(ctx context.Context, access bind.Access, form schema.Form) (schema.Form, error) {
	forms, err := r.grantedOptionForms(ctx, access)
	if err != nil || len(forms) == 0 {
		return form, err
	}
	grants := make(map[string]bind.OptionForms, len(forms))
	for column, granted := range forms {
		grants[column] = granted.grant
	}

	return bind.GrantOptionForms(form, grants), nil
}

// findKey returns the record whose key is key within the resource's scope,
// or a 404.
func (r *Resource[M, U]) findKey(ctx context.Context, key string) (any, error) {
	record, err := r.scoped(ctx).Find(ctx, key)
	if err != nil {
		return nil, err
	}

	return &record, r.loadLinks(ctx, &record)
}

// optionOf returns record's key, as a select holds it, and its title, or ""
// for a resource without a record title attribute.
func (r *Resource[M, U]) optionOf(record any) (key, title string, err error) {
	value, err := model.RouteKey(record, r.keyColumn)
	if err != nil || r.titleColumn == "" {
		return fmt.Sprint(value), "", err
	}
	named, err := model.RouteKey(record, r.titleColumn)

	return fmt.Sprint(value), fmt.Sprint(named), err
}

// optionFormOf returns the pages of the related model's resource of the
// relationship select that r's path names, when the user's option forms of
// it hold granted, and otherwise a 403.
func (pg *resourcePages[U]) optionFormOf(r *web.Request, granted func(bind.OptionForms) bool) (*resourcePages[U], error) {
	forms, ok := pg.resource.(interface {
		optionForms(ctx context.Context) (map[string]optionForm, error)
	})
	if !ok {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}
	offered, err := forms.optionForms(r)
	if err != nil {
		return nil, err
	}
	form, ok := offered[r.PathValue("field")]
	if !ok || !granted(form.grant) {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return &resourcePages[U]{panel: pg.panel, resource: form.related}, nil
}

// optionFormCreate answers GET {resource}/fields/{field}/option-form with
// the modal of the select's create option form: the create form of the
// related model's resource, as the user may see it.
func (pg *resourcePages[U]) optionFormCreate(r *web.Request) *web.Response {
	related, err := pg.optionFormOf(r, func(grant bind.OptionForms) bool { return grant.Create })
	if err != nil {
		return web.Fail(err)
	}
	declared, err := related.resource.Declared(r)
	if err != nil {
		return web.Fail(err)
	}
	labels := related.resource.Labels().In(r)

	return web.JSON(schema.OptionForm{
		Heading:      upperFirst(pg.panel.trans(r, "resources.pages.create.title", map[string]string{"label": labels.ModelLabel})),
		Resource:     labels.Slug,
		ResourceURL:  pg.resourceBase(r) + "/" + labels.Slug,
		Form:         declared.Form,
		OptionLabels: schema.OptionLabels{},
		FileURLs:     schema.FileURLs{},
	})
}

// optionFormStore answers POST {resource}/fields/{field}/option-form: it
// creates the record through the related model's resource, under its
// policy, validation and hooks, as its own create page would, and goes back
// with the record's option flashed as option, which the select chooses.
func (pg *resourcePages[U]) optionFormStore(r *web.Request) *web.Response {
	related, err := pg.optionFormOf(r, func(grant bind.OptionForms) bool { return grant.Create })
	if err != nil {
		return web.Fail(err)
	}
	writes, err := related.writes(r, nil, "")
	if err != nil {
		return related.failed(r, err)
	}
	var record any
	err = related.transaction(r, func(r *web.Request) error {
		record, err = writes.Store(r)
		return err
	})
	if err != nil {
		return related.failed(r, err)
	}

	return pg.chooseOption(r, related, record)
}

// optionFormEdit answers GET {resource}/fields/{field}/option-form/{key}
// with the modal of the select's edit option form: the edit form of the
// related model's resource for its record whose key is key, as the select
// holds it, with the record as the user may see it, the labels of its
// relationship fields' choices, its files' URLs and its route key. A key
// that no record within the related resource's scope has is a 404.
func (pg *resourcePages[U]) optionFormEdit(r *web.Request) *web.Response {
	related, err := pg.optionFormOf(r, func(grant bind.OptionForms) bool { return grant.Edit })
	if err != nil {
		return web.Fail(err)
	}
	record, err := related.resource.(optionFormTarget).findKey(r, r.PathValue("key"))
	if err != nil {
		return web.Fail(err)
	}
	if _, err := related.writes(r, record, schema.RecordAbilityUpdate); err != nil {
		return web.Fail(err)
	}
	attributes, err := related.resource.Attributes(r, record)
	if err != nil {
		return web.Fail(err)
	}
	canView, err := isAllowed(related.resource.Authorize(r, schema.RecordAbilityView, record))
	if err != nil {
		return web.Fail(err)
	}
	optionLabels, err := related.optionLabels(r, record)
	if err != nil {
		return web.Fail(err)
	}
	fileURLs, err := related.fileURLs(r, attributes, canView)
	if err != nil {
		return web.Fail(err)
	}
	declared, err := related.resource.Declared(r)
	if err != nil {
		return web.Fail(err)
	}
	locked, err := lockedFormOf(r, related.resource, record)
	if err != nil {
		return web.Fail(err)
	}
	if locked != nil {
		declared.Form = *locked
	}
	key, err := related.resource.RouteKey(record)
	if err != nil {
		return web.Fail(err)
	}
	labels := related.resource.Labels().In(r)

	return web.JSON(schema.OptionForm{
		Heading:      upperFirst(pg.panel.trans(r, "resources.pages.edit.title", map[string]string{"title": labels.ModelLabel})),
		Resource:     labels.Slug,
		ResourceURL:  pg.resourceBase(r) + "/" + labels.Slug,
		Form:         declared.Form,
		Record:       schema.NewNullable(map[string]jsontext.Value(attributes)),
		RecordKey:    &key,
		OptionLabels: optionLabels,
		FileURLs:     fileURLs,
	})
}

// optionFormUpdate answers PATCH {resource}/fields/{field}/option-form/{key}:
// it updates the record whose key is key, as the select holds it, through
// the related model's resource, as its own edit page would, and goes back
// with the record's option flashed as option, which the select relabels.
// The modal holds no version, so a save that another save overtook is a
// 409.
func (pg *resourcePages[U]) optionFormUpdate(r *web.Request) *web.Response {
	related, err := pg.optionFormOf(r, func(grant bind.OptionForms) bool { return grant.Edit })
	if err != nil {
		return web.Fail(err)
	}
	record, err := related.resource.(optionFormTarget).findKey(r, r.PathValue("key"))
	if err != nil {
		return web.Fail(err)
	}
	writes, err := related.writes(r, record, schema.RecordAbilityUpdate)
	if err != nil {
		return related.failed(r, err)
	}
	err = related.transaction(r, func(r *web.Request) error { return writes.Update(r, record) })
	if _, ok := errors.AsType[*ConflictError](err); ok {
		return web.Abort(http.StatusConflict)
	}
	if err != nil {
		return related.failed(r, err)
	}

	return pg.chooseOption(r, related, record)
}

// chooseOption goes back with the option of record, which an option form
// of related saved, flashed as option: labelled as the select labels its
// options, or by the record's title when the select's query leaves it out.
func (pg *resourcePages[U]) chooseOption(r *web.Request, related *resourcePages[U], record any) *web.Response {
	key, title, err := related.resource.(optionFormTarget).optionOf(record)
	if err != nil {
		return web.Fail(err)
	}
	option := schema.SelectOption{Value: key, Label: cmp.Or(title, key)}
	if labels, ok := pg.resource.(interface {
		fieldOptionLabels(ctx context.Context, field string, keys []string) ([]schema.SelectOption, error)
	}); ok {
		found, err := labels.fieldOptionLabels(r, r.PathValue("field"), []string{key})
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

// fieldOptionLabels returns the options of keys, records that the select
// field chooses, labelled as the select labels its options, of those that
// its query keeps.
func (r *Resource[M, U]) fieldOptionLabels(ctx context.Context, field string, keys []string) ([]schema.SelectOption, error) {
	for _, input := range r.inputs {
		if input.Field.Column == field && input.OptionLabels != nil {
			return input.OptionLabels(ctx, keys)
		}
	}

	return nil, nil
}

// resourceBase returns the path that the panel's resources are under for
// r: the panel's, and the tenant's segment in a panel with tenants.
func (pg *resourcePages[U]) resourceBase(r *web.Request) string {
	base := pg.panel.path
	if segment := r.PathValue("tenant"); pg.panel.tenancy != nil && segment != "" {
		base += "/" + segment
	}

	return base
}
