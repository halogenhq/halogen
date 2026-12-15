package halogentest

import (
	"context"
	"testing"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/testhook"
	"halogenhq.dev/halogen/schema"
)

// AssertPanelBoots asserts that panel boots, with the checks that its
// Register runs: its resources' and pages' slugs, what each resource's
// declarations get wrong, such as a form field that isn't a column, its
// render hooks, its Content Security Policy, its plugins and its renderer's
// bundle. It fails t with the report of every problem, as the application's
// start fails with. halogen:install writes a test that runs it on the
// application's panel:
//
//	func TestThePanelBoots(t *testing.T) {
//		halogentest.AssertPanelBoots(t, admin.Panel())
//	}
func AssertPanelBoots[U auth.Authenticatable](t testing.TB, panel *halogen.Panel[U]) {
	t.Helper()
	if err := panel.Check(); err != nil {
		t.Errorf("the panel doesn't boot:\n%v", err)
	}
}

// AssertResourceBoots asserts that resource boots on its own, as a panel
// boots each of its resources: its form and table resolve over its model,
// and its policy, pages and actions agree. It fails t with every problem.
// A panel's own checks, such as a field that relates to a model the panel
// has no resource of, are AssertPanelBoots's.
//
//	halogentest.AssertResourceBoots(t, admin.Products())
func AssertResourceBoots[U auth.Authenticatable](t testing.TB, resource halogen.PanelResource[U]) {
	t.Helper()
	if err := hooked(t, resource).Boot(); err != nil {
		t.Errorf("the %s resource doesn't boot:\n%v", resource.Labels().Slug, err)
	}
}

// ResourceSchema returns the schema of resource that its pages draw for
// the user on ctx, such as a test's context with no user, who sees every
// field, once it boots. It fails t when the resource doesn't boot.
func ResourceSchema[U auth.Authenticatable](t testing.TB, ctx context.Context, resource halogen.PanelResource[U]) schema.Resource {
	t.Helper()
	hook := hooked(t, resource)
	if err := hook.Boot(); err != nil {
		t.Fatalf("the %s resource doesn't boot:\n%v", resource.Labels().Slug, err)
	}
	declared, err := hook.Declared(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return declared
}

// hooked returns what the test kit reads of resource, a value that
// halogen.NewResource or halogen.NewStoreResource returned.
func hooked(t testing.TB, resource any) testhook.Resource {
	t.Helper()
	hook, ok := testhook.ResourceOf(resource)
	if !ok {
		t.Fatalf("%T isn't a resource that halogen.NewResource or halogen.NewStoreResource returned", resource)
	}

	return hook
}
