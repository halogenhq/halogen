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
	"go.laravel.com/str"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

type optionForm struct {
	grant   bind.OptionForms
	related optionFormTarget
}

type optionFormTarget interface {
	anyResource
	findKey(ctx context.Context, key string) (any, error)
	optionOf(record any) (key, title string, err error)
}

func (r *Resource[M, U]) optionForms(ctx context.Context) (map[string]optionForm, error) {
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return nil, err
	}

	return r.grantedOptionForms(ctx, access)
}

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
		grant := bind.OptionForms{Edit: offered.Edit}
		if offered.Create {
			if grant.Create, err = isAllowed(related.authorizeCreate(ctx)); err != nil {
				return nil, err
			}
		}
		if grant.Create || grant.Edit {
			forms[column] = optionForm{grant: grant, related: related}
		}
	}

	return forms, nil
}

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

func (r *Resource[M, U]) findKey(ctx context.Context, key string) (any, error) {
	record, err := r.scoped(ctx).Find(ctx, key)
	if err != nil {
		return nil, err
	}

	return &record, r.loadLinks(ctx, &record)
}

func (r *Resource[M, U]) optionOf(record any) (key, title string, err error) {
	value, err := model.RouteKey(record, r.keyColumn)
	if err != nil || r.titleColumn == "" {
		return fmt.Sprint(value), "", err
	}
	named, err := model.RouteKey(record, r.titleColumn)

	return fmt.Sprint(value), fmt.Sprint(named), err
}

func (pg *resourcePages[U]) optionFormOf(r *web.Request, granted func(bind.OptionForms) bool) (*resourcePages[U], error) {
	offered, err := pg.resource.optionForms(r)
	if err != nil {
		return nil, err
	}
	form, ok := offered[r.PathValue("field")]
	if !ok || !granted(form.grant) {
		return nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	// The related resource is the panel's, of its users.
	return &resourcePages[U]{panel: pg.panel, resource: form.related.(resourceFor[U])}, nil
}

func (pg *resourcePages[U]) optionFormCreate(r *web.Request) *web.Response {
	related, err := pg.optionFormOf(r, func(grant bind.OptionForms) bool { return grant.Create })
	if err != nil {
		return web.Fail(err)
	}
	declared, err := related.resource.declaredFor(r)
	if err != nil {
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
		record, err = writes.store(r)
		return err
	})
	if err != nil {
		return related.failed(r, err)
	}

	return pg.chooseOption(r, related, record)
}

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
	attributes, err := related.resource.attributes(r, record)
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
	})
}

// The modal holds no version, so a save that another save overtook is a 409.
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
	err = related.transaction(r, func(r *web.Request) error { return writes.update(r, record) })
	if _, ok := errors.AsType[*ConflictError](err); ok {
		return web.Abort(http.StatusConflict)
	}
	if err != nil {
		return related.failed(r, err)
	}

	return pg.chooseOption(r, related, record)
}

func (pg *resourcePages[U]) chooseOption(r *web.Request, related *resourcePages[U], record any) *web.Response {
	key, title, err := related.resource.(optionFormTarget).optionOf(record)
	if err != nil {
		return web.Fail(err)
	}
	option := schema.SelectOption{Value: key, Label: cmp.Or(title, key)}
	found, err := pg.resource.fieldOptionLabels(r, r.PathValue("field"), []string{key})
	if err != nil {
		return web.Fail(err)
	}
	if len(found) > 0 {
		option = found[0]
	}
	inertia.Flash(r, "option", option)

	return web.Back()
}

func (r *Resource[M, U]) fieldOptionLabels(ctx context.Context, field string, keys []string) ([]schema.SelectOption, error) {
	for _, input := range r.inputs {
		if input.Field.Column == field && input.OptionLabels != nil {
			return input.OptionLabels(ctx, keys)
		}
	}

	return nil, nil
}
