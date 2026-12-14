package halogen

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"net/http"
	"slices"
	"testing"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestAPrecognitiveRequestValidatesTheFieldsOfItsHeaders(t *testing.T) {
	for _, c := range []struct {
		header       http.Header
		precognitive bool
		validated    []string
	}{
		{http.Header{}, false, nil},
		{http.Header{"Precognition": {"false"}}, false, nil},
		{http.Header{"Precognition": {"true"}}, true, []string{"title", "slug", "excerpt"}},
		{http.Header{"Precognition": {"true"}, "Precognition-Validate-Only": {" title , ,note", "slug"}}, true, []string{"title", "slug"}},
		{http.Header{"Precognition": {"true"}, "Precognition-Validate-Only": {""}}, true, nil},
	} {
		request, ok := precognitionIn(c.header)
		if ok != c.precognitive {
			t.Errorf("%v is precognitive %v", c.header, ok)
			continue
		}
		var validated []string
		for _, field := range []string{"title", "slug", "excerpt"} {
			if request.validates(field) {
				validated = append(validated, field)
			}
		}
		if ok && !slices.Equal(validated, c.validated) {
			t.Errorf("%v validates %v, not %v", c.header, validated, c.validated)
		}
	}
}

func TestAWizardsStepIsValidatedAloneByTheFieldsThatItNames(t *testing.T) {
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["title"].RequiredOn = []schema.Operation{schema.OperationCreate}
		inputs["note"].RequiredOn = []schema.Operation{schema.OperationCreate}
	})
	// The first step holds the title and the published flag, and the
	// second the note, which the user hasn't reached.
	_, err := resource.validate(validating(`{"title":"","note":""}`, "title", "published"), schema.OperationCreate, nil)
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || len(invalid.Fields) != 1 || invalid.Fields[0].Field != "title" {
		t.Errorf("the first step answers %v, not the title's error alone", err)
	}
	if _, err := resource.validate(validating(`{"title":"Rust","note":""}`, "title", "published"), schema.OperationCreate, nil); !errors.Is(err, errPrecognitionValid) {
		t.Errorf("a valid first step answers %v", err)
	}
}

func TestAWizardStepsAfterValidationRunsWhenItsFieldsAloneValidate(t *testing.T) {
	var read map[string]jsontext.Value
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["published"].EditableFor = deny
	})
	resource.stepHooks = []bind.StepHook{{Step: "Draft", Fields: []string{"title"}, Run: func(_ context.Context, _ schema.Operation, values map[string]jsontext.Value) (schema.FormStatePatch, error) {
		read = values
		return schema.FormStatePatch{State: map[string]jsontext.Value{"note": jsontext.Value(`"Keep it short"`), "published": jsontext.Value(`true`)}}, nil
	}}}

	_, err := resource.validate(validating(`{"title":"Rust 2026","note":""}`, "title"), schema.OperationCreate, nil)
	step, ok := errors.AsType[*stepValidated](err)
	if !ok || !errors.Is(err, errPrecognitionValid) {
		t.Fatalf("the step's validation answers %v", err)
	}
	if string(read["title"]) != `"Rust 2026"` {
		t.Errorf("the hook read %v", read)
	}
	header, err := step.header()
	if err != nil {
		t.Fatal(err)
	}
	if want := "%7B%22state%22%3A%7B%22note%22%3A%22Keep%20it%20short%22%7D%7D"; header != want {
		t.Errorf("the header is %s, not %s", header, want)
	}

	_, err = resource.validate(validating(`{"title":"Rust 2026","note":""}`, "title", "note"), schema.OperationCreate, nil)
	if _, ran := errors.AsType[*stepValidated](err); ran || !errors.Is(err, errPrecognitionValid) {
		t.Errorf("a request that validates more than the step answers %v", err)
	}
}
