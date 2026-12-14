package parity

import (
	"testing"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func init() {
	declarations["forms/one-time-code-input"] = oneTimeCodeInput
}

func oneTimeCodeInput(t testing.TB) []any {
	return []any{formCase("a six-digit code that submits once full, and a four-digit one", schema.OperationCreate,
		formOf(t, func(p *post) *form.Form {
			return form.New(
				form.NewOneTimeCodeInput(&p.Slug).Required().SubmitOnCompletion(),
				form.NewOneTimeCodeInput(&p.Keywords).Length(4),
			)
		}), none, role("textbox", "Slug"), role("textbox", "Keywords"),
	)}
}

func TestOneTimeCodeInputValidatesDigitsAndPreservesLeadingZeros(t *testing.T) {
	probe, p := bind.NewProbe[post]()
	bound, err := form.New(form.NewOneTimeCodeInput(&p.Slug).Length(4).Required()).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	for _, value := range []string{"0012", "12", "12345", "12ab", "１２３４"} {
		target := struct {
			Code string `json:"code"`
		}{value}
		invalid, err := validation.Validate(t.Context(), &target, rule.Field(&target.Code, bound.Inputs[0].Rules...))
		if err != nil {
			t.Fatal(err)
		}
		if valid := len(invalid.Messages("code")) == 0; valid != (value == "0012") {
			t.Errorf("code %q valid = %t", value, valid)
		}
	}
}
