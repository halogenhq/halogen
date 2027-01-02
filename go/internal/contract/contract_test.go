package contract

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"
	"testing"
)

func TestTheContractDescribesAPageByItsComponent(t *testing.T) {
	definition, err := PageDefinition("Halogen/Resources/Index")
	if err != nil {
		t.Fatal(err)
	}
	if definition != "pages.schema.json#/$defs/ResourcesIndexProps" {
		t.Errorf("got %s for the list", definition)
	}
	if definition, _ := PageDefinition("Reports/Show"); definition != DefinitionHostPageProps {
		t.Errorf("got %s for a host's page", definition)
	}
	if err := Validate(DefinitionValidationErrors, []byte(`{"title": "The title is required."}`)); err != nil {
		t.Error(err)
	}
	if err := Validate(DefinitionValidationErrors, []byte(`{"title": 1}`)); err == nil {
		t.Error("a number passes as a message")
	}
	if err := ValidatePartialPage("Halogen/Resources/Index", []byte(`{"canCreate": true}`)); err != nil {
		t.Error(err)
	}
	if err := ValidatePartialPage("Halogen/Resources/Index", []byte(`{"unknown": true}`)); err == nil {
		t.Error("a partial reload passes with a prop that the page doesn't have")
	}
}

func TestAPageIsCheckedWithoutTheFrameworksProps(t *testing.T) {
	reload := func(props string) *Page {
		var decoded map[string]jsontext.Value
		if err := json.Unmarshal([]byte(props), &decoded); err != nil {
			t.Fatal(err)
		}
		return &Page{Component: "Halogen/Resources/Index", Props: decoded}
	}
	if problems := CheckPage(reload(`{"canCreate": true, "errors": {"name": "The name field is required."}, "head": []}`), true); len(problems) > 0 {
		t.Errorf("got %q, want the errors and the head left to the framework", problems)
	}
	if problems := CheckPage(reload(`{"canCreate": true, "unknown": true}`), true); len(problems) == 0 {
		t.Error("a prop that the page doesn't have passes")
	}
	if problems := CheckPage(reload(`{"canCreate": true, "errors": {"name": 1}}`), true); len(problems) == 0 {
		t.Error("the errors pass with a number as a message")
	}
}

func TestAPropThatTheHostSharesPasses(t *testing.T) {
	sharing := func(shared []string, props string) *Page {
		var decoded map[string]jsontext.Value
		if err := json.Unmarshal([]byte(props), &decoded); err != nil {
			t.Fatal(err)
		}
		return &Page{Component: "Halogen/Resources/Index", Props: decoded, SharedProps: shared}
	}
	page := sharing([]string{"auth", "errors", "organization"}, `{"auth": {"user": null}, "canCreate": true, "organization": {"name": "Acme"}}`)
	if problems := CheckPage(page, true); len(problems) > 0 {
		t.Errorf("got %q, want the host's prop left to it", problems)
	}
	if names, err := HostProps(page); err != nil || !slices.Equal(names, []string{"organization"}) {
		t.Errorf("got the host's props %q and %v", names, err)
	}
	if problems := CheckPage(sharing([]string{"organization"}, `{"organization": {}, "canCraete": true}`), true); len(problems) == 0 {
		t.Error("a misspelled prop of the page passes beside a shared one")
	}
	if problems := CheckPage(sharing([]string{"auth"}, `{"auth": {"user": null, "can": {}}}`), true); len(problems) == 0 {
		t.Error("a shared prop passes unchecked under a name of the contract's")
	}
}
