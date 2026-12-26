package form_test

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"strings"
	"testing"
	"time"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func bindSaved(t *testing.T, build func(s *story) *form.Form) (bind.Form, error) {
	t.Helper()
	probe, s := bind.NewProbe[story]()
	probe.AllowSaveButtons()

	return build(s).BindForm(probe)
}

func TestASaveButtonHoldsWhatItSetsAsTheFieldsSubmitIt(t *testing.T) {
	bound, err := bindSaved(t, func(s *story) *form.Form {
		return form.New(
			form.NewSelect(&s.Status).Options(form.Option("draft", "Draft"), form.Option("ready", "Ready")),
			form.NewToggle(&s.Published),
			form.NewDateTimePicker(&s.PublishedAt),
		).SaveButtons(
			form.NewSaveButton("mark-ready").
				Set(&s.Status, "ready").
				Set(&s.PublishedAt, new(time.Date(2026, 5, 1, 9, 0, 0, 0, time.UTC))).
				HiddenOn(schema.OperationCreate).
				VisibleWhen(form.Field(&s.Published).IsTrue().Not()),
			form.NewSaveButton("unpublish").Label("Take down").Set(&s.Published, false).Set(&s.PublishedAt, nil),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	var buttons []schema.SaveButton
	for _, button := range bound.SaveButtons {
		buttons = append(buttons, button.Schema)
	}
	data, err := json.Marshal(buttons)
	if err != nil {
		t.Fatal(err)
	}
	want := `[
		{"name":"mark-ready","label":"Mark Ready","hiddenOn":["create"],"visibleWhen":{"op":"not","expr":{"op":"isTrue","field":"published"}},"values":{"status":"ready","published_at":"2026-05-01T09:00:00Z"}},
		{"name":"unpublish","label":"Take down","values":{"published":false,"published_at":null}}
	]`
	if !equalJSON(t, jsontext.Value(data), want) {
		t.Errorf("the buttons are\n%s\nnot\n%s", data, want)
	}
}

func TestASaveButtonThatCantSaveKeepsThePanelFromBooting(t *testing.T) {
	for want, buttons := range map[string]func(s *story) []*form.SaveButton{
		"sets nothing": func(*story) []*form.SaveButton { return []*form.SaveButton{form.NewSaveButton("publish")} },
		"has no name": func(s *story) []*form.SaveButton {
			return []*form.SaveButton{form.NewSaveButton("").Set(&s.Published, true)}
		},
		"two save buttons are named publish": func(s *story) []*form.SaveButton {
			return []*form.SaveButton{form.NewSaveButton("publish").Set(&s.Published, true), form.NewSaveButton("publish").Set(&s.Published, false)}
		},
		"sets the words column, which the form has no field for": func(s *story) []*form.SaveButton {
			return []*form.SaveButton{form.NewSaveButton("publish").Set(&s.Words, 5)}
		},
		"sets the title field, which no page of the form writes": func(s *story) []*form.SaveButton {
			return []*form.SaveButton{form.NewSaveButton("publish").Set(&s.Title, "Out")}
		},
		"it sets the status field: it sets no password": func(s *story) []*form.SaveButton {
			return []*form.SaveButton{form.NewSaveButton("publish").Set(&s.Status, "secret")}
		},
	} {
		build := func(s *story) *form.Form {
			return form.New(form.NewToggle(&s.Published), form.NewTextInput(&s.Title).Disabled(), form.NewTextInput(&s.Status).Password()).SaveButtons(buttons(s)...)
		}
		if _, err := bindSaved(t, build); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the form binds with %v, not a problem that says %q", err, want)
		}
	}
	_, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewToggle(&s.Published)).SaveButtons(form.NewSaveButton("publish").Set(&s.Published, true))
	})
	if err == nil || !strings.Contains(err.Error(), "only the form of a resource or of a relation manager") {
		t.Errorf("a form that saves no record binds its button with %v", err)
	}
}
