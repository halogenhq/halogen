package samples

import (
	"fmt"
	"strings"
	"testing"

	"halogenhq.dev/halogen/halogentest"

	svelte "shop/docs/extending/renderer-integration/svelte"
)

// recorder keeps the failure that a conformance assertion reports.
type recorder struct {
	testing.TB
	failure string
}

func (r *recorder) Helper() {}

func (r *recorder) Fatalf(format string, args ...any) { r.failure = fmt.Sprintf(format, args...) }

func TestABundleWithoutPagesFailsByName(t *testing.T) {
	rec := &recorder{TB: t}
	halogentest.AssertRendererConforms(rec, svelte.New())
	want := "- its manifest has no entry src/pages/Resources/Index.svelte, of the page Halogen/Resources/Index"
	if !strings.HasPrefix(rec.failure, "the renderer svelte doesn't conform:\n") || !strings.Contains(rec.failure, want) {
		t.Errorf("the failure is %q", rec.failure)
	}
	t.Log(rec.failure)
}
