package halogen

import (
	"context"
	"sync"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

func chosenIn(ctx context.Context, field bind.Input) (validation.Rule, error) {
	if field.Related == nil || field.Exists == nil {
		return field.Exists, nil
	}
	var related *resource
	if panel, ok := ctx.Value(panelKey{}).(*panel); ok {
		related, _ = panel.resourceOf(field.Related)
	}
	switch {
	case related == nil && field.Holds == nil:
		return field.Exists, nil
	case field.Link != nil:
		return chosenKeysRule{related: related, holds: field.Holds, link: field.Link}, nil
	default:
		return chosenRule{related: related, holds: field.Holds, held: heldByItems(ctx, field)}, nil
	}
}

// offers reports whether the key of a polymorphic relationship is of a
// record that its type offers the user on ctx, in the scope of the type's
// resource, which the user may list.
func (p *panel) offers(ctx context.Context, of bind.MorphType, key string) (bool, error) {
	related, ok := p.resourceOf(of.Related)
	if !ok {
		return false, nil
	}
	keys, err := of.Records.Parse([]string{key})
	if err != nil {
		return false, nil
	}

	return reaches(ctx, related, of.Records.Holds, keys)
}

type heldItemsKey struct{}

// An item keeps the choice that an item of the record being edited holds, as the record's own fields keep theirs.
func (r *resource) withHeldItems(req *web.Request, record any) *web.Request {
	if record == nil {
		return req
	}
	attributes := sync.OnceValues(func() (schema.ResourceRecord, error) { return r.editAttributes(record) })

	return req.WithContext(context.WithValue(req.Context(), heldItemsKey{}, func(path string) ([]string, error) {
		held, err := attributes()
		if err != nil {
			return nil, err
		}

		return itemOptionValues(r.inputs, held, path), nil
	}))
}

func heldByItems(ctx context.Context, field bind.Input) func() ([]string, error) {
	items, ok := ctx.Value(heldItemsKey{}).(func(path string) ([]string, error))
	path := validate.ItemsPath(ctx)
	if !ok || path == "" {
		return nil
	}

	return func() ([]string, error) { return items(path + "." + field.Field.Column) }
}
