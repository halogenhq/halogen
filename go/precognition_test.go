package halogen

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"net/http"
	"slices"
	"testing"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestAPrecognitiveRequestValidatesTheFieldsOfItsHeaders(t *testing.T) {
	for _, c := range []struct {
		header    http.Header
		validated []string
	}{
		{http.Header{}, []string{"title", "slug", "excerpt"}},
		{http.Header{"Precognition-Validate-Only": {" title , ,note", "slug"}}, []string{"title", "slug"}},
		{http.Header{"Precognition-Validate-Only": {""}}, nil},
	} {
		request := precognitionIn(c.header)
		var validated []string
		for _, field := range []string{"title", "slug", "excerpt"} {
			if request.Validates(field) {
				validated = append(validated, field)
			}
		}
		if !slices.Equal(validated, c.validated) {
			t.Errorf("%v validates %v, not %v", c.header, validated, c.validated)
		}
	}
}

func TestAWizardStepsAfterValidationRunsWhenItsFieldsAloneValidate(t *testing.T) {
	var read map[string]jsontext.Value
	resource := stories(t, func(inputs map[string]*bind.Input) {
		inputs["published"].EditableFor = deny
	})
	resource.lifecycle.stepHooks = []bind.StepHook{{Step: "Draft", Fields: []string{"title"}, Run: func(_ context.Context, _ schema.Operation, values map[string]jsontext.Value) (schema.FormStatePatch, error) {
		read = values
		return schema.FormStatePatch{State: map[string]jsontext.Value{"note": jsontext.Value(`"Keep it short"`), "published": jsontext.Value(`true`)}}, nil
	}}}

	_, err := resource.validate(requestContext(), schema.OperationCreate, nil, asking(`{"title":"Rust 2026","note":""}`, "title"))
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

	_, err = resource.validate(requestContext(), schema.OperationCreate, nil, asking(`{"title":"Rust 2026","note":""}`, "title", "note"))
	if _, ran := errors.AsType[*stepValidated](err); ran || !errors.Is(err, errPrecognitionValid) {
		t.Errorf("a request that validates more than the step answers %v", err)
	}
}
