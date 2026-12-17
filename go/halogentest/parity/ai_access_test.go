package parity

import (
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest/conformance"
)

func init() {
	declarations["v1/ai-access.json"] = aiAccess
}

func aiAccess(t testing.TB) []conformance.Parts {
	return []conformance.Parts{
		{Form: new(formOf(t, func(*post) *form.Form { return form.New(form.NewAIAccess()) }))},
	}
}
