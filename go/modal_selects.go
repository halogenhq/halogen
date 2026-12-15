package halogen

import (
	"context"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/internal/bind"
)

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
