package icons_test

import (
	"encoding/json/v2"
	"io/fs"
	"maps"
	"slices"
	"testing"

	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

func names(nodes schema.IconNodes) []schema.Icon {
	return slices.Sorted(maps.Keys(nodes))
}

func TestEveryIconOfTheContractHasADrawing(t *testing.T) {
	var contract struct {
		Defs struct {
			LucideIcon struct {
				Enum []schema.Icon `json:"enum"`
			} `json:"LucideIcon"`
		} `json:"$defs"`
	}
	file, err := fs.ReadFile(schema.Contract(), "icons.schema.json")
	if err != nil {
		t.Fatal(err)
	}
	if err := json.Unmarshal(file, &contract); err != nil {
		t.Fatal(err)
	}
	drawn := icons.Named(contract.Defs.LucideIcon.Enum...)
	for _, icon := range contract.Defs.LucideIcon.Enum {
		if len(icons.Elements(drawn[icon])) == 0 {
			t.Errorf("%s has no drawing: npm run copies writes Lucide's", icon)
		}
	}
}

func TestADrawingIsLucidesElementsInOrder(t *testing.T) {
	encoded, err := json.Marshal(icons.Named(schema.IconChevronDown))
	if err != nil {
		t.Fatal(err)
	}
	if want := `{"chevron-down":[["path",{"d":"m6 9 6 6 6-6"}]]}`; string(encoded) != want {
		t.Errorf("got %s, want %s", encoded, want)
	}
}

func TestOfFindsEachPropertyThatNamesAnIconOnce(t *testing.T) {
	var value any
	if err := json.Unmarshal([]byte(`{
		"icon": "users",
		"table": {"emptyStateIcon": "inbox", "columns": [{"icons": [{"value": 1, "icon": "check"}]}]},
		"actions": [{"icon": "users"}, {"modalIcon": "trash"}],
		"icons": {"draft": "pencil"},
		"label": "star",
		"iconColor": "danger"
	}`), &value); err != nil {
		t.Fatal(err)
	}
	want := []schema.Icon{"check", "inbox", "pencil", "trash", "users"}
	if got := names(icons.Of(value)); !slices.Equal(got, want) {
		t.Errorf("got %v, want %v", got, want)
	}
}

func TestAnAnswerDrawsTheIconsThatItNames(t *testing.T) {
	var answer any
	if err := json.Unmarshal([]byte(`{
		"table": {"resource": {"icon": "users", "iconNodes": {"users": []}}, "recordIconNodes": {"pin": []}},
		"cells": [{"icon": "pin"}, {"icon": "scan-eye"}],
		"optionLabels": {"icon": {"mic": []}, "author": "Mia"},
		"record": {"icon": "mic", "nextIcon": "a word"},
		"icons": {"draft": "pencil"}
	}`), &answer); err != nil {
		t.Fatal(err)
	}
	if got, want := icons.Undrawn(answer), []schema.Icon{"pencil", "scan-eye"}; !slices.Equal(got, want) {
		t.Errorf("got %v, want %v", got, want)
	}
}

func TestAnIconThatTheHostRegistersHasNoDrawing(t *testing.T) {
	if nodes := icons.Named(schema.CustomIcon("forge-anvil"), "no-such-icon", ""); nodes != nil {
		t.Errorf("got %v", names(nodes))
	}
	if nodes := icons.Of(map[string]any{"icon": schema.CustomIcon("forge-anvil")}); nodes != nil {
		t.Errorf("got %v", names(nodes))
	}
}
