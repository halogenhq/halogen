package halogen

import (
	"testing"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/internal/registry"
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

func TestAServersURLBelongsToOnePanel(t *testing.T) {
	panels := &registry.Panels{}
	mounted := func(id, domain, path string, change func(*panel)) *panel {
		p := &panel{id: id, path: path, siblings: panels}
		p.serving.domain = domain
		if change != nil {
			change(p)
		}
		if err := panels.Add(p, domain, path); err != nil {
			t.Fatal(err)
		}

		return p
	}
	under := func(prefix, domain string) func(*panel) {
		return func(p *panel) {
			p.tenancy, p.tenantOptions.prefix, p.tenantOptions.domain = &tenants[struct{}]{}, prefix, domain
		}
	}
	root := mounted("root", "", "/", under("", ""))
	write := mounted("write", "", "/write", under("t", ""))
	press := mounted("press", "Press.example.com", "/write", under("", "{tenant}.press.example.com"))
	// A fixed domain goes before a tenants', whichever registered first.
	first := mounted("first", "", "/print", under("", "{tenant}.example.org"))
	desk := mounted("desk", "desk.example.org", "/", under("", ""))
	sister := mounted("sister", "desk.example.org", "/desk", nil)

	for resource, want := range map[string]*panel{
		"https://example.com/mcp":                     root,
		"https://example.com/forge/api":               root,
		"https://example.com/forge/posts/mcp":         nil,
		"http://staging.example.com:8080/write/mcp":   write,
		"https://example.com/write/t/forge/mcp":       write,
		"https://example.com/write/t/forge/x/mcp":     nil,
		"https://press.example.com/write/api":         press,
		"https://forge.press.example.com/write/mcp":   press,
		"https://press.example.com/write/t/forge/mcp": write,
		"https://press.example.com/forge/mcp":         root,
		"https://desk.example.org/mcp":                desk,
		"https://desk.example.org/forge/api":          desk,
		"https://desk.example.org/write/mcp":          desk,
		"https://desk.example.org/desk/mcp":           sister,
		"https://desk.example.org/print/mcp":          desk,
		"https://forge.example.org/print/mcp":         first,
		"https://example.com/gone/for/good/mcp":       nil,
		"https://example.com/write":                   nil,
	} {
		if got := root.serverOwner(resource); got != want {
			t.Errorf("%s belongs to %+v", resource, got)
		}
		if got := root.isServedElsewhere(resource); got != (want != nil && want != root) {
			t.Errorf("%s is elsewhere: %t", resource, got)
		}
	}
}
