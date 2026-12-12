package halogen

import (
	"context"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/internal/bind"
)

// chosenIn returns the rule of a relationship select's value in a form that
// writes no record of a resource, such as an action's modal or a schema
// page's form, or the field's Exists rule for another field: one of the
// records that the related model's resource in the panel on ctx lets the
// user reach, as the select's options are, or else, in a panel without that
// resource, a record of the related model.
func chosenIn(ctx context.Context, field bind.Input) (validation.Rule, error) {
	if field.Related == nil || field.Exists == nil {
		return field.Exists, nil
	}
	var related scopedResource
	if panel, ok := ctx.Value(panelKey{}).(requestPanel); ok {
		related, _ = panel.resourceOf(field.Related)
	}
	switch {
	case related == nil && field.Holds == nil:
		return field.Exists, nil
	case field.Link != nil:
		return chosenKeysRule{related: related, holds: field.Holds, link: field.Link}, nil
	default:
		return chosenRule{related: related, holds: field.Holds}, nil
	}
}
