package tenancy_test

import (
	"context"
	"testing"

	"halogenhq.dev/halogen/tenancy"
)

func TestATenantMayNotTakeAPathOfThePanel(t *testing.T) {
	for slug, want := range map[string]bool{"new": true, "Logout": true, "global-search": true, "manifest.webmanifest": true, "activity": true, "api": true, "forge": false} {
		if got := tenancy.IsReservedSlug(slug); got != want {
			t.Errorf("IsReservedSlug(%q) = %v", slug, got)
		}
	}
}

func TestOutsideATenantThereIsNoKeyAndNoURL(t *testing.T) {
	if _, ok := tenancy.Key[int64](context.Background()); ok {
		t.Error("Key reads a tenant outside any request")
	}
	if _, err := tenancy.URL(context.Background(), struct{}{}); err == nil {
		t.Error("URL builds a tenant's URL outside a panel's request")
	}
}
