package permissions_test

import (
	"testing"

	spatie "github.com/spatie/laravel-permission-go"
	laravel "go.laravel.com"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

func TestASuperAdminHoldsEveryAbilityAndThePolicyStillDecides(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	unpublished, published := post{Title: "Draft", UserID: cam.ID}, post{Title: "Out", UserID: cam.ID, Published: true}
	for _, held := range []*post{&unpublished, &published} {
		if err := model.Create(ctx, held); err != nil {
			t.Fatal(err)
		}
	}

	// No role holds PostPolicy::delete, which Ada holds, and the policy keeps a published post from everyone.
	halogentest.ReadList(t, client.ActingAs(&ada).Get("/admin/posts").AssertOK()).
		AssertRecordAllowed(schema.RecordAbilityDelete, unpublished.ID).
		AssertRecordForbidden(schema.RecordAbilityDelete, published.ID)
	halogentest.ReadList(t, client.ActingAs(&cam).Get("/admin/posts").AssertOK()).
		AssertRecordForbidden(schema.RecordAbilityDelete, unpublished.ID)
	client.ActingAs(&ada).Get("/admin/roles").AssertOK()
	client.ActingAs(&ada).Get("/admin/users").AssertOK()
}

func TestAnAbilityThatNoRoleHoldsIsDenied(t *testing.T) {
	client := newApp(t, panel())
	seed(t, client.Context(), "admin")

	client.ActingAs(&dan).Get("/admin/posts").AssertForbidden()
	client.ActingAs(&cam).Get("/admin/roles").AssertForbidden()
	client.ActingAs(&cam).Get("/admin/users").AssertForbidden()
	client.ActingAs(&cam).Get("/admin/posts").AssertOK()
}

func TestAGrantedAbilityStillMeetsThePolicy(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	seed(t, ctx, "admin")
	own, others := post{Title: "Cam's", UserID: cam.ID}, post{Title: "Bao's", UserID: bao.ID}
	for _, held := range []*post{&own, &others} {
		if err := model.Create(ctx, held); err != nil {
			t.Fatal(err)
		}
	}

	// Cam's role grants PostPolicy::update, and the policy lets authors alone edit.
	client.ActingAs(&cam).Get("/admin/posts/" + key(own.ID) + "/edit").AssertOK()
	client.ActingAs(&cam).Get("/admin/posts/" + key(others.ID) + "/edit").AssertForbidden()
	client.ActingAs(&cam).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/posts/"+key(others.ID), map[string]any{"title": "Mine now"})
	if kept, err := model.Find[post](ctx, others.ID); err != nil || kept.Title != "Bao's" {
		t.Errorf("Bao's post is %+v: %v", kept, err)
	}
}

func TestTheGrantsAreReadOncePerRequest(t *testing.T) {
	read := &queries{}
	client := newAppWith(t, laravel.Options{QueryListener: read.listen}, panel())
	seed(t, client.Context(), "admin")

	// A writer's roles, then what they hold.
	read.take()
	client.ActingAs(&cam).Get("/admin/posts").AssertOK()
	if reads := read.take(); len(reads) != 2 {
		t.Errorf("a list's checks read the grants in %d queries: %q", len(reads), reads)
	}
	// A super admin's roles alone, since they hold every ability.
	client.ActingAs(&ada).Get("/admin/posts").AssertOK()
	if reads := read.take(); len(reads) != 1 {
		t.Errorf("a super admin's checks read the grants in %d queries: %q", len(reads), reads)
	}
}

func TestACheckOutsideATenantIsThePolicysAndATenantsAreTheRoles(t *testing.T) {
	client := newApp(t, panelWithTenants())
	ctx := client.Context()
	forge := publication{Slug: "forge", Name: "The Forge"}
	if err := model.Create(ctx, &forge); err != nil {
		t.Fatal(err)
	}
	superAdmin, err := spatie.From(ctx).CreateGlobalRole(ctx, "super-admin", "admin")
	if err != nil {
		t.Fatal(err)
	}
	give(t, spatie.WithTeam(ctx, key(forge.ID)), "admin", ada, superAdmin)

	client.ActingAs(&ada).Get("/admin/forge/posts").AssertOK()
	// Cam holds no role, so the newsroom lets him in by its policy, and The Forge's posts refuse him.
	client.ActingAs(&cam).Get("/admin/forge/posts").AssertForbidden()
}
