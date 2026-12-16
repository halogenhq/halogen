package parity

import (
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
)

func init() {
	declarations["v1/ai-access.json"] = aiAccess
}

func aiAccess(t testing.TB) []halogentest.Parts {
	return []halogentest.Parts{
		{Form: new(formOf(t, func(*post) *form.Form { return form.New(form.NewAIAccess()) }))},
	}
}
