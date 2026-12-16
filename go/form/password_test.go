package form_test

import (
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

type account struct {
	ID       int64  `json:"id"`
	Password string `json:"-"`
	Token    string `json:"-"`
}

func TestAPasswordTakesAColumnThatTheRecordsJSONLeavesOut(t *testing.T) {
	probe, m := bind.NewProbe[account]()
	bound, err := form.New(form.NewTextInput(&m.Password).Password()).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	if column := bound.Inputs[0].Field.Column; column != "password" {
		t.Errorf("the password writes the %s column", column)
	}

	// Any other field shows the stored value, which the JSON leaves out.
	probe, m = bind.NewProbe[account]()
	_, err = form.New(form.NewTextInput(&m.Token)).BindForm(probe)
	if want := `account's token column is "" in JSON: tag it json:"token"`; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the error doesn't say %q: %v", want, err)
	}
}
