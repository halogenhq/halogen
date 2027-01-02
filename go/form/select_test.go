package form_test

import (
	"context"
	"errors"
	"reflect"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/validation"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// One of input's rules refuses count channels before the others read them.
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
		"a cap of zero":  {func(i *issue) *form.Select { return channels(i).MaxItemsForProcessing(0) }, 1, true},
		"a list column without Multiple": {func(i *issue) *form.Select {
			return form.NewSelect(&i.Channels).MaxItems(2).MaxItemsForProcessing(2).Options(form.Option("email", "Email"))
		}, 3, true},
		"a raised cap": {func(i *issue) *form.Select { return channels(i).MaxItemsForProcessing(600) }, 501, false},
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

func TestARelationshipSelectOffersItsOptionFormsAndItsTable(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewSelect(&s.AuthorID).Relationship(&s.Author, &s.Author.Name).CreateOptionForm().EditOptionForm(),
			form.NewBelongsToManySelect(&s.Editors, func(a *author) *string { return &a.Name }).CreateOptionForm().TableSelect(),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := bound.Inputs[0].Modals; !got.CreateOptionForm || !got.EditOptionForm || got.TableSelect {
		t.Errorf("the author's select offers %+v", got)
	}
	if got := bound.Inputs[1].Modals; !got.CreateOptionForm || got.EditOptionForm || !got.TableSelect {
		t.Errorf("the editors' select offers %+v", got)
	}
	if bound.Inputs[0].Records != nil || bound.Inputs[1].Records == nil {
		t.Error("the select that opens a table alone carries its records")
	}
	// The panel grants them per user, so the declared schema holds none.
	if declared := string(mustJSON(t, bound.Schema.Components)); strings.Contains(declared, "OptionForm") || strings.Contains(declared, "tableSelect") {
		t.Errorf("the schema grants a modal: %s", declared)
	}

	for want, build := range map[string]func(s *story) *form.Form{
		"has an option form, which creates or edits a related record: call Relationship": func(s *story) *form.Form {
			return form.New(form.NewSelect(&s.Status).Options(form.Option("draft", "Draft")).CreateOptionForm())
		},
		"the status select chooses from a table, which lists the related model's records: call Relationship": func(s *story) *form.Form {
			return form.New(form.NewSelect(&s.Status).Options(form.Option("draft", "Draft")).TableSelect())
		},
		"whose EditOptionForm can't tell which to edit": func(s *story) *form.Form {
			return form.New(form.NewBelongsToManySelect(&s.Editors, func(a *author) *string { return &a.Name }).EditOptionForm())
		},
	} {
		if _, err := bindForm(t, build); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the error doesn't say %q: %v", want, err)
		}
	}
}

// The join row of a story's editor: whether the editor leads the story.
type storyEditor struct {
	Lead bool `json:"lead"`
}

func TestABelongsToManySelectWritesItsJoinRowsColumns(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewBelongsToManySelect(&s.Editors, func(a *author) *string { return &a.Name }).PivotData(storyEditor{Lead: true}))
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := bound.Inputs[0].Link.Pivot; !reflect.DeepEqual(got, db.Values{"lead": true}) {
		t.Errorf("the editors' select writes %v in each join row", got)
	}
	bound, err = bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewBelongsToManySelect(&s.Editors, func(a *author) *string { return &a.Name }))
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := bound.Inputs[0].Link.Pivot; got != nil {
		t.Errorf("a select without PivotData writes %v in each join row", got)
	}

	for want, build := range map[string]func(s *story) *form.Form{
		"the status select writes join-row columns with PivotData, which only a NewBelongsToManySelect links: remove PivotData": func(s *story) *form.Form {
			return form.New(form.NewSelect(&s.Status).Options(form.Option("draft", "Draft")).PivotData(storyEditor{}))
		},
		"the editors select: its PivotData takes a bool: take a struct with a field for each column of the join table that it writes": func(s *story) *form.Form {
			return form.New(form.NewBelongsToManySelect(&s.Editors, func(a *author) *string { return &a.Name }).PivotData(true))
		},
	} {
		if _, err := bindForm(t, build); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the error doesn't say %q: %v", want, err)
		}
	}
}

func TestACreateOptionFormWithBindsItsOwnFormOverTheRelatedModel(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewSelect(&s.AuthorID).Relationship(&s.Author, &s.Author.Name).
			CreateOptionFormWith(func(a *author) *form.Form { return form.New(form.NewTextInput(&a.Name).Required()) }))
	})
	if err != nil {
		t.Fatal(err)
	}
	input := bound.Inputs[0]
	if !input.Modals.CreateOptionForm || input.Modals.EditOptionForm {
		t.Errorf("the author's select offers %+v", input.Modals)
	}
	if input.CreateForm == nil || len(input.CreateForm.Inputs) != 1 || input.CreateForm.Inputs[0].Field.Column != "name" {
		t.Fatalf("the author's select creates through %+v", input.CreateForm)
	}

	for want, build := range map[string]func(s *story) *form.Form{
		"the author_id select's CreateOptionFormWith builds a form of form_test.story, but the select chooses records of form_test.author: take a *author": func(s *story) *form.Form {
			return form.New(form.NewSelect(&s.AuthorID).Relationship(&s.Author, &s.Author.Name).
				CreateOptionFormWith(func(other *story) *form.Form { return form.New(form.NewTextInput(&other.Title)) }))
		},
		"the status select has an option form, which creates or edits a related record: call Relationship": func(s *story) *form.Form {
			return form.New(form.NewSelect(&s.Status).Options(form.Option("draft", "Draft")).
				CreateOptionFormWith(func(a *author) *form.Form { return form.New(form.NewTextInput(&a.Name)) }))
		},
	} {
		if _, err := bindForm(t, build); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the error doesn't say %q: %v", want, err)
		}
	}
}

func TestAListOfChoicesTakesNoChoice(t *testing.T) {
	options := []form.SelectOption{form.Option("email", "Email"), form.Option("sms", "SMS")}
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

var zones = []schema.SelectOption{{Value: "Asia/Ho_Chi_Minh", Label: "Ho Chi Minh City"}, {Value: "Europe/Berlin", Label: "Berlin"}}

func searchZones(_ context.Context, search string) ([]schema.SelectOption, error) {
	var found []schema.SelectOption
	for _, zone := range zones {
		if strings.Contains(zone.Label, search) {
			found = append(found, zone)
		}
	}
	return found, nil
}

func labelZones(_ context.Context, values []string) ([]schema.SelectOption, error) {
	var labelled []schema.SelectOption
	for _, zone := range zones {
		for _, value := range values {
			if zone.Value == value {
				labelled = append(labelled, zone)
			}
		}
	}
	return labelled, nil
}

func TestASelectFindsItsOptionsAsTheUserTypesAndLabelsItsValues(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewSelect(&s.Status).SearchResultsFunc(searchZones).OptionLabelsFunc(labelZones))
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := string(mustJSON(t, bound.Schema.Components)); !strings.Contains(got, `"searchable":true`) || !strings.Contains(got, `"searchResults":true`) {
		t.Errorf("the select doesn't search the server: %s", got)
	}
	input := bound.Inputs[0]
	found, err := input.Options(t.Context(), bind.OptionsQuery{Search: "Berlin"})
	if err != nil || len(found) != 1 || found[0].Value != "Europe/Berlin" {
		t.Errorf("a search for Berlin finds %v, %v", found, err)
	}
	if !input.SearchResults || input.Related != nil {
		t.Errorf("the select's input is %+v", input)
	}

	for want, build := range map[string]func(s *story) *form.Form{
		"finds its options with SearchResultsFunc and labels none of its values: add OptionLabelsFunc": func(s *story) *form.Form {
			return form.New(form.NewSelect(&s.Status).SearchResultsFunc(searchZones))
		},
		"labels values with OptionLabelsFunc, which only the options of SearchResultsFunc need": func(s *story) *form.Form {
			return form.New(form.NewSelect(&s.Status).Options(form.Option("draft", "Draft")).OptionLabelsFunc(labelZones))
		},
		"disables options, which SearchResultsFunc finds as the user types": func(s *story) *form.Form {
			return form.New(form.NewSelect(&s.Status).SearchResultsFunc(searchZones).OptionLabelsFunc(labelZones).DisabledOptions("Europe/Berlin"))
		},
		"needs one source of options": func(s *story) *form.Form {
			return form.New(form.NewSelect(&s.Status).Options(form.Option("draft", "Draft")).SearchResultsFunc(searchZones).OptionLabelsFunc(labelZones))
		},
	} {
		if _, err := bindForm(t, build); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the error doesn't say %q: %v", want, err)
		}
	}
}

func TestAChoiceOfAnotherFieldsOptionsOffersNothingWhileThatHasNoValue(t *testing.T) {
	called := false
	draft := func(context.Context, []string) ([]schema.SelectOption, error) {
		called = true
		return []schema.SelectOption{{Value: "draft", Label: "Draft"}}, nil
	}
	for name, field := range map[string]func(s *story) form.Component{
		"a select":       func(s *story) form.Component { return form.NewSelect(&s.Status).OptionsFunc(draft, &s.Title) },
		"a radio":        func(s *story) form.Component { return form.NewRadio(&s.Status).OptionsFunc(draft, &s.Title) },
		"toggle buttons": func(s *story) form.Component { return form.NewToggleButtons(&s.Status).OptionsFunc(draft, &s.Title) },
	} {
		bound, err := bindForm(t, func(s *story) *form.Form { return form.New(form.NewTextInput(&s.Title), field(s)) })
		if err != nil {
			t.Fatal(err)
		}
		input := bound.Inputs[1]
		called = false
		for _, parents := range [][]string{nil, {""}} {
			found, err := input.Options(t.Context(), bind.OptionsQuery{Parents: parents})
			if err != nil || len(found) > 0 || called {
				t.Errorf("a parent of %q offers %s %v, %v, and calls the function: %v", parents, name, found, err, called)
			}
		}
		if found, _ := input.Options(t.Context(), bind.OptionsQuery{Parents: []string{"Rust"}}); len(found) != 1 {
			t.Errorf("a parent with a value offers %s %v", name, found)
		}
	}
}
