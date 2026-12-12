package form_test

import (
	"context"
	"errors"
	"strings"
	"testing"

	"go.laravel.com/validation"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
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

func TestARelationshipSelectOffersItsOptionForms(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewSelect(&s.AuthorID).Relationship(&s.Author, "name").CreateOptionForm().EditOptionForm(),
			form.NewBelongsToManySelect(&s.Editors, "name").CreateOptionForm(),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := bound.Inputs[0].OptionForms; !got.Create || !got.Edit {
		t.Errorf("the author's select offers %+v", got)
	}
	if got := bound.Inputs[1].OptionForms; !got.Create || got.Edit {
		t.Errorf("the editors' select offers %+v", got)
	}
	// The panel grants them per user, so the declared schema holds neither.
	if strings.Contains(string(mustJSON(t, bound.Schema.Components)), "OptionForm") {
		t.Errorf("the schema grants an option form: %s", mustJSON(t, bound.Schema.Components))
	}

	for want, build := range map[string]func(s *story) *form.Form{
		"has an option form, which creates or edits a related record: call Relationship": func(s *story) *form.Form {
			return form.New(form.NewSelect(&s.Status).Options(form.Option("draft", "Draft")).CreateOptionForm())
		},
		"whose EditOptionForm can't tell which to edit": func(s *story) *form.Form {
			return form.New(form.NewBelongsToManySelect(&s.Editors, "name").EditOptionForm())
		},
	} {
		if _, err := bindForm(t, build); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the error doesn't say %q: %v", want, err)
		}
	}
}

func TestAListOfChoicesTakesNoChoice(t *testing.T) {
	options := []schema.SelectOption{form.Option("email", "Email"), form.Option("sms", "SMS")}
	for name, build := range map[string]func(i *issue) form.Component{
		"a multiple select": func(i *issue) form.Component { return form.NewSelect(&i.Channels).Multiple().Options(options...) },
		"a checkbox list":   func(i *issue) form.Component { return form.NewCheckboxList(&i.Channels).Options(options...) },
		"multiple toggle buttons": func(i *issue) form.Component {
			return form.NewToggleButtons(&i.Channels).Multiple().Options(options...)
		},
	} {
		bound := mustBindIssue(t, func(i *issue) *form.Form { return form.New(build(i)) })
		for value, want := range map[string]bool{"[]": true, "[sms]": true, "[fax]": false} {
			channels := []string{}
			if value != "[]" {
				channels = append(channels, strings.Trim(value, "[]"))
			}
			passes := true
			for _, rule := range bound.Inputs[0].Rules {
				if rule.Validate(context.Background(), validation.Field{Value: channels, Present: true}) != nil {
					passes = false
				}
			}
			if passes != want {
				t.Errorf("%s takes %s: %v", name, value, passes)
			}
		}
	}
}
