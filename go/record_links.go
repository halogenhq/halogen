package halogen

import (
	"context"
	"fmt"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// RecordLink is a record of another resource as the panel names it to its
// user, which [RecordLinks] gives.
type RecordLink struct {
	// Title is the record's title, or its route key without one.
	Title string
	// ModelLabel is the name of one record of its resource, as in "blog
	// post", in the request's locale.
	ModelLabel string
	// URL is that of its View page, or else of its edit page, or "" when the
	// user may open neither.
	URL string
}

// RecordLinks returns, by their keys, the records of the model whose morph
// name is morph as the resource of the panel of ctx's request names them to
// its user. A plugin shows the record that its own row belongs to with it,
// such as the owner of a file:
//
//	owners, err := halogen.RecordLinks(ctx, "meetup", []string{"7"})
//
// It leaves out a record that the user may not view, or that is outside
// their scope, and every one of a model that the panel has no resource of,
// or only one nested under a parent record. One query reads them.
func RecordLinks(ctx context.Context, morph string, keys []string) (map[string]RecordLink, error) {
	serving, err := servingPanel(ctx)
	if err != nil || serving == nil {
		return nil, err
	}
	for _, resource := range serving.resources {
		if !resource.isNested() && !resource.isStored() && bind.MorphName(resource.modelType()) == morph {
			return resource.linksOf(ctx, keys)
		}
	}

	return nil, nil
}

func (r *resource) linksOf(ctx context.Context, keys []string) (map[string]RecordLink, error) {
	typed := r.typedKeys(keys)
	if len(typed) == 0 {
		return nil, nil
	}
	records, err := r.includingTrash(ctx).WhereIn(r.resolved.keyColumn, typed).Get(ctx)
	if err != nil {
		return nil, err
	}
	links := map[string]RecordLink{}
	for _, record := range records {
		if ok, err := isAllowed(r.authorize(ctx, schema.RecordAbilityView, record)); err != nil {
			return nil, err
		} else if !ok {
			continue
		}
		key, err := r.recordKeyOf(record)
		if err != nil {
			return nil, err
		}
		link := RecordLink{ModelLabel: r.Labels().In(ctx).ModelLabel}
		if link.Title, err = r.recordTitle(ctx, record); err != nil {
			return nil, err
		}
		if link.Title == "" {
			if link.Title, err = r.routeKeyOf(record); err != nil {
				return nil, err
			}
		}
		if link.URL, err = r.openURL(ctx, record); err != nil {
			return nil, err
		}
		links[fmt.Sprint(key)] = link
	}

	return links, nil
}

// typedKeys are keys, a URL's or a text column's, in the type of the model's key. One that the type can't hold stays out.
func (r *resource) typedKeys(keys []string) []any {
	var typed []any
	for _, field := range db.Fields(r.modelType()) {
		if field.Column != r.resolved.keyColumn {
			continue
		}
		for _, key := range keys {
			if value, err := bind.ParseKey(key, r.modelType().FieldByIndex(field.Index).Type); err == nil {
				typed = append(typed, value)
			}
		}
	}

	return typed
}
