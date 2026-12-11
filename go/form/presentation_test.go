package form_test

import (
	"testing"

	"halogenhq.dev/halogen/form"
)

func TestACharacterCountAfterALabelIsAProblem(t *testing.T) {
	_, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.Title).AfterLabel(form.NewCharacterCountSlot()))
	})
	if err == nil {
		t.Error("a character count after the label binds")
	}
}
