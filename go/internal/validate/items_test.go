package validate_test

import (
	"errors"
	"net/http"
	"testing"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/validate"
)

func TestAListOverTheItemsItProcessesIsA413(t *testing.T) {
	inputs := []bind.Input{
		{Field: bind.Field{Column: "title"}},
		{Field: bind.Field{Column: "speakers"}, Items: &bind.Items{MaxItemsForProcessing: 2}},
		{Field: bind.Field{Column: "agenda"}, Items: &bind.Items{}},
	}
	two := []any{map[string]any{}, map[string]any{}}
	if err := validate.ItemsForProcessing(inputs, map[string]any{"speakers": two, "agenda": append(two, two...)}); err != nil {
		t.Errorf("a list at its cap and one without a cap fail with %v", err)
	}

	err := validate.ItemsForProcessing(inputs, map[string]any{"speakers": append(two, "third")})
	failure, ok := errors.AsType[*web.Error](err)
	if !ok || failure.Status != http.StatusRequestEntityTooLarge || failure.Message != "The `speakers` field processes at most 2 items." {
		t.Errorf("a list past its cap fails with %#v", err)
	}
}
