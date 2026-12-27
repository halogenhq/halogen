package halogentest

import (
	"context"
	"encoding/json/v2"
	"slices"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/testhook"
	"halogenhq.dev/halogen/schema"
)

// ScreenFault is a fault of a screen, at the path of what it names, such as
// parts[1].date.
type ScreenFault struct {
	Path, Message string
}

// ScreenResolution is a screen as its viewer sees it, or each fault that
// keeps it from them.
type ScreenResolution struct {
	t testing.TB
	// View is the screen as the viewer sees it, each part with its data's
	// URL.
	View schema.ScreenView
	// Faults are the faults that refuse it, in the parts' order.
	Faults []ScreenFault
}

// ResolveScreen resolves screen, a value that encodes as show-screen's
// input, as the assistant's show-screen does for user, in the panel whose ID
// is panel and under the tenant whose route key is tenant, "" in a panel
// without tenants, with no conversation and no provider. ctx is the
// application's, such as the test client's Context.
//
//	halogentest.ResolveScreen(t, ctx, "admin", "forge", contributor, screen).
//		AssertFault("parts[0].column", "These records have no column `fee` that you may read. The columns are `title`, `views`.")
func ResolveScreen[U auth.Authenticatable](t testing.TB, ctx context.Context, panel, tenant string, user *U, screen any) *ScreenResolution {
	t.Helper()
	encoded, err := json.Marshal(screen)
	if err != nil {
		t.Fatalf("halogentest: the screen doesn't encode: %v", err)
	}
	view, faults, err := testhook.ResolveScreen(ctx, panel, tenant, user, encoded)
	if err != nil {
		t.Fatalf("halogentest: the screen doesn't resolve: %v", err)
	}
	resolution := &ScreenResolution{t: t, View: view}
	for _, fault := range faults {
		resolution.Faults = append(resolution.Faults, ScreenFault(fault))
	}

	return resolution
}

// AssertResolved asserts that the screen has no fault.
func (s *ScreenResolution) AssertResolved() *ScreenResolution {
	s.t.Helper()
	if len(s.Faults) > 0 {
		s.t.Errorf("halogentest: the screen is refused with %+v", s.Faults)
	}

	return s
}

// AssertFault asserts that the screen is refused with message at path.
func (s *ScreenResolution) AssertFault(path, message string) *ScreenResolution {
	s.t.Helper()
	if !slices.Contains(s.Faults, ScreenFault{Path: path, Message: message}) {
		s.t.Errorf("halogentest: the screen has no fault %q at %s, but %+v", message, path, s.Faults)
	}

	return s
}

// AssertScreen asserts that see accepts the parts of the screen as its
// viewer sees them.
func (s *ScreenResolution) AssertScreen(see func(parts []schema.ScreenPartView) bool) *ScreenResolution {
	s.t.Helper()
	if !see(s.View.Parts) {
		s.t.Errorf("halogentest: the screen's parts are %+v", s.View.Parts)
	}

	return s
}
