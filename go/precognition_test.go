package halogen

import (
	"net/http"
	"slices"
	"testing"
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
