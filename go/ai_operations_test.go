package halogen

import (
	"testing"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/bind"
)

func TestEachOperationNeedsItsScope(t *testing.T) {
	want := []ai.Scope{
		ai.ScopeRead, ai.ScopeRead, ai.ScopeRead, ai.ScopeRead, ai.ScopeWrite, ai.ScopeWrite, ai.ScopeDelete, ai.ScopeActions, ai.ScopeActions,
	}
	for kind, scope := range want {
		if got := scopeOf(bind.OperationKind(kind)); got != scope {
			t.Errorf("operation %d needs %s, not %s", kind, got, scope)
		}
	}
}
