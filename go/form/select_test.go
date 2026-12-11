package form_test

import (
	"context"
	"errors"
	"testing"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

// capped reports whether one of input's rules refuses count channels before
// the others read them.
func capped(input bind.Input, count int) bool {
	channels := make([]string, count)
	for _, rule := range input.Rules {
		var failure *validation.Failure
		err := rule.Validate(context.Background(), validation.Field{Value: channels, Present: true})
		if errors.As(err, &failure) && failure.Rule == "max_items_for_processing" {
			return true
		}
	}

	return false
}

func TestAMultipleSelectRefusesMoreItemsThanItProcesses(t *testing.T) {
	channels := func(i *issue) *form.Select {
		return form.NewSelect(&i.Channels).Multiple().Options(form.Option("email", "Email"), form.Option("sms", "SMS"), form.Option("push", "Push"))
	}
	for name, test := range map[string]struct {
		build func(i *issue) *form.Select
		count int
		want  bool
	}{
		"500 by default": {channels, 500, false},
		"over 500":       {channels, 501, true},
		"a cap of two":   {func(i *issue) *form.Select { return channels(i).MaxItemsForProcessing(2) }, 3, true},
		"no cap":         {func(i *issue) *form.Select { return channels(i).WithoutMaxItemsForProcessing() }, 501, false},
		"a single choice": {func(i *issue) *form.Select {
			return form.NewSelect(&i.Status).MaxItemsForProcessing(2).Options(form.Option("sent", "Sent"))
		}, 3, false},
	} {
		bound := mustBindIssue(t, func(i *issue) *form.Form { return form.New(test.build(i)) })
		if got := capped(bound.Inputs[0], test.count); got != test.want {
			t.Errorf("%s: %d channels are refused %v, not %v", name, test.count, got, test.want)
		}
	}
}
