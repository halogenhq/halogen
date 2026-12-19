package tenant

import (
	"context"
	"testing"

	"go.laravel.com/log"
)

func TestATenantDomainIsAHostWithOneTenantLabel(t *testing.T) {
	for _, domain := range []string{"{tenant}.example.com", "{tenant}.example", "admin.{tenant}.example.com"} {
		if problem := DomainProblem(domain); problem != "" {
			t.Errorf("DomainProblem(%q) = %q", domain, problem)
		}
	}
	for _, domain := range []string{
		"example.com",
		"{tenant}",
		"{tenant}.{tenant}.com",
		"https://{tenant}.example.com",
		"{tenant}.example.com:8080",
		"{tenant}.example.com/admin",
		"{account}.example.com",
		"{tenant:slug}.example.com",
	} {
		if DomainProblem(domain) == "" {
			t.Errorf("DomainProblem(%q) finds nothing", domain)
		}
	}
}

func TestAHostLabelIsLettersDigitsAndDashes(t *testing.T) {
	for label, want := range map[string]bool{"forge": true, "the-anvil": true, "a_b": true, "": false, "the anvil": false, "a.b": false} {
		if got := IsHostLabel(label); got != want {
			t.Errorf("IsHostLabel(%q) = %v", label, got)
		}
	}
}

func TestTheSwitcherKeepsThePageUpToItsRecord(t *testing.T) {
	for _, tc := range []struct {
		uri, path, panel string
		domain           bool
		want             string
	}{
		{"/admin/{tenant}/posts", "/admin/forge/posts", "", false, "/posts"},
		{"/admin/{tenant}/posts/{record}/edit", "/admin/forge/posts/12/edit", "", false, "/posts"},
		{"/admin/{tenant}/settings", "/admin/forge/settings", "", false, "/settings"},
		{"/admin/publication/{tenant:slug}/website/redirects", "/admin/publication/forge/website/redirects", "", false, "/website/redirects"},
		{"/admin/{tenant}", "/admin/forge", "", false, ""},
		{"/admin/posts", "/admin/posts", "", false, ""},
		{"/admin/{tenant}/meetups/{parent}/agenda-items/{record}/edit", "/admin/forge/meetups/12/agenda-items/3/edit", "", false, "/meetups"},
		{"/admin/posts/{record}/edit", "/admin/posts/12/edit", "/admin", true, "/posts"},
		{"/posts", "/posts", "", true, "/posts"},
		{"/admin", "/admin", "/admin", true, ""},
	} {
		if got := SwitchPath(tc.uri, tc.path, tc.panel, tc.domain); got != tc.want {
			t.Errorf("SwitchPath(%q, %q, %q, %v) = %q, want %q", tc.uri, tc.path, tc.panel, tc.domain, got, tc.want)
		}
	}
}

func TestARequestsTenantReachesItsJobsAsJSON(t *testing.T) {
	current := Current{Key: int64(2), Segment: "anvil", Model: "models.Publication", Name: "The Anvil", Record: &struct{}{}}
	routing := Routing{Panel: "admin", Path: "/admin", Domain: "{tenant}.example.com"}
	ctx := With(context.Background(), current, routing)

	if got, ok := Of(ctx); !ok || got.Segment != "anvil" || got.Record == nil {
		t.Errorf("Of = %+v, %v", got, ok)
	}
	if key, ok := Key[int64](ctx); !ok || key != 2 {
		t.Errorf("Key[int64] = %v, %v", key, ok)
	}
	if key, ok := Key[int](ctx); !ok || key != 2 {
		t.Errorf("Key[int] reads %v, %v through JSON", key, ok)
	}

	// A job's context holds the hidden values as the JSON of its payload.
	job := context.Background()
	for _, value := range []struct {
		key   string
		value any
	}{{keyValue, 2}, {currentValue, map[string]any{"key": 2, "segment": "anvil", "model": "models.Publication", "name": "The Anvil"}}, {routingValue, routing}} {
		job = log.WithHidden(job, value.key, value.value)
	}
	got, ok := Of(job)
	if !ok || got.Segment != "anvil" || got.Name != "The Anvil" || got.Record != nil {
		t.Errorf("a job's Of = %+v, %v", got, ok)
	}
	if key, ok := Key[int64](job); !ok || key != 2 {
		t.Errorf("a job's Key[int64] = %v, %v", key, ok)
	}
	if got, ok := RoutingOf(job); !ok || got != routing {
		t.Errorf("a job's RoutingOf = %+v, %v", got, ok)
	}

	left := Without(ctx)
	if _, ok := Of(left); ok {
		t.Error("Without keeps the tenant")
	}
	if _, ok := Key[int64](left); ok {
		t.Error("Without keeps the tenant's key")
	}
}

// Inertia shares the props of a tenant's page under the tenant that its path
// names, before the route finds its record.
func TestATenantThatTheRequestHasntFoundHasNoKey(t *testing.T) {
	ctx := With(context.Background(), Current{Segment: "forge"}, Routing{Panel: "admin", Path: "/admin"})

	if key, ok := Key[any](ctx); ok {
		t.Errorf("Key[any] = %v under a tenant not found yet", key)
	}
	if key, ok := Key[int64](ctx); ok {
		t.Errorf("Key[int64] = %v under a tenant not found yet", key)
	}
}

func TestATenantsIDNamesItsModelAndItsWholeKey(t *testing.T) {
	request := With(context.Background(), Current{Key: int64(1000000), Model: "models.Publication"}, Routing{})
	if got, ok := Of(request); !ok || got.ID() != "Publication:1000000" {
		t.Errorf("a request's tenant is %q, %v", got.ID(), ok)
	}
	// A job's payload carries the key as JSON, which reads back as a float.
	if got := ID("models.Publication", float64(1000000)); got != "Publication:1000000" {
		t.Errorf("a job's tenant is %q", got)
	}
}

func TestAPanelsRoutingNeedsNoTenant(t *testing.T) {
	routing := Routing{Panel: "admin", Path: "/admin", Prefix: "publication"}
	ctx := WithRouting(context.Background(), routing)

	if got, ok := RoutingOf(ctx); !ok || got != routing {
		t.Errorf("RoutingOf = %+v, %v", got, ok)
	}
	if got, ok := Of(ctx); ok {
		t.Errorf("Of = %+v under no tenant", got)
	}
	if _, ok := Key[int64](ctx); ok {
		t.Error("Key reads a tenant under none")
	}
	if _, ok := RoutingOf(Without(ctx)); ok {
		t.Error("Without keeps the routing")
	}
}
