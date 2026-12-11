package halogen

import (
	"errors"
	"net/http"
	"slices"
	"testing"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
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
		inputs["title"].RequiredOn = []Operation{OperationCreate}
		inputs["note"].RequiredOn = []Operation{OperationCreate}
	})
	// The first step holds the title and the published flag, and the
	// second the note, which the user hasn't reached.
	_, err := resource.validate(validating(`{"title":"","note":""}`, "title", "published"), OperationCreate, nil)
	invalid, ok := errors.AsType[*web.InputError](err)
	if !ok || len(invalid.Fields) != 1 || invalid.Fields[0].Field != "title" {
		t.Errorf("the first step answers %v, not the title's error alone", err)
	}
	if _, err := resource.validate(validating(`{"title":"Rust","note":""}`, "title", "published"), OperationCreate, nil); !errors.Is(err, errPrecognitionValid) {
		t.Errorf("a valid first step answers %v", err)
	}
}
