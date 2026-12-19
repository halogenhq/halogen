package tenancy_test

import (
	"context"
	"testing"

	"halogenhq.dev/halogen/internal/tenant"
	"halogenhq.dev/halogen/tenancy"
)

func TestIDNamesTheTenantWhateverItsModel(t *testing.T) {
	ctx := tenant.With(context.Background(), tenant.Current{Model: "models.Publication", Key: int64(3)}, tenant.Routing{Panel: "admin", Path: "/admin"})
	if id, ok := tenancy.ID(ctx); !ok || id != "Publication:3" {
		t.Errorf("tenancy.ID = %q, %v", id, ok)
	}
	if id, ok := tenancy.ID(context.Background()); ok {
		t.Errorf("tenancy.ID outside a tenant = %q", id)
	}
	// Inertia shares a tenant's page's props under the tenant that its path names, before the route finds its record.
	unfound := tenant.With(context.Background(), tenant.Current{Segment: "forge"}, tenant.Routing{Panel: "admin", Path: "/admin"})
	if id, ok := tenancy.ID(unfound); ok {
		t.Errorf("tenancy.ID under a tenant not found yet = %q", id)
	}
}
