package halogen

import (
	"testing"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/tenant"
)

func TestATokensServerIsThePathThatItsURLEndsWith(t *testing.T) {
	for resource, want := range map[string]tokenServer{
		"https://forge.test/admin/mcp":        tokenServerMCP,
		"https://forge.test/admin/forge/mcp":  tokenServerMCP,
		"https://forge.example.com/admin/api": tokenServerAPI,
	} {
		if got, ok := tokenServerOf(resource); !ok || got != want {
			t.Errorf("%s is %v, %v", resource, got, ok)
		}
	}
	if got, ok := tokenServerOf("https://forge.test/admin/oauth/token"); ok {
		t.Errorf("the token endpoint is the server %v", got)
	}
}

func TestAServerIsNamedByTheCatalogAtThePanelsURLOrUnderATenant(t *testing.T) {
	for want, got := range map[string]string{
		"oauth.consent.servers.mcp":        tokenServerMCP.label(false),
		"oauth.consent.servers.api":        tokenServerAPI.label(false),
		"oauth.consent.servers.tenant_mcp": tokenServerMCP.label(true),
		"oauth.consent.servers.tenant_api": tokenServerAPI.label(true),
	} {
		if got != want {
			t.Errorf("the key is %s, not %s", got, want)
		}
	}
}

func TestACodeForATenantsURLWorksInThatTenantAlone(t *testing.T) {
	forge := &tenant.Current{Model: "models.Publication", Key: int64(1), Name: "The Forge"}
	anvil := tenant.ID("models.Publication", int64(2))
	everywhere := ai.NewGrant(ai.ScopeRead)
	inTheAnvil := everywhere.OnlyTenantIDs(anvil)

	at := door{url: "https://forge.test/admin/forge/mcp", server: tokenServerMCP, tenant: forge}
	if ids, limited := at.narrow(everywhere).Tenants(); !limited || len(ids) != 1 || ids[0] != forge.ID() {
		t.Errorf("a code at The Forge's URL works in %v, %v", ids, limited)
	}
	if !at.narrow(inTheAnvil).IsEmpty() {
		t.Error("a consent for The Anvil alone gives a code at The Forge's URL")
	}
	if !at.reachedBy(everywhere) || at.reachedBy(inTheAnvil) {
		t.Error("a consent that leaves The Forge out answers at its URL, or one that reaches it doesn't")
	}

	root := door{url: "https://forge.test/admin/mcp", server: tokenServerMCP}
	if !root.reachedBy(inTheAnvil) || root.narrow(everywhere).String() != everywhere.String() {
		t.Error("the panel's URL narrows a consent to a tenant")
	}
}
