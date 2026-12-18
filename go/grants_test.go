package permissions_test

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/model"
)

func TestASuperAdminIsAllowedEveryAbility(t *testing.T) {
	client := newApp(t, panel())
	seed(t, client.Context(), "admin")

	client.ActingAs(&ada).Get("/admin/posts").AssertOK()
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
	client.ActingAs(&cam).WithoutRedirects().PatchJSON("/admin/posts/"+key(others.ID), map[string]any{"title": "Mine now"})
	if kept, err := model.Find[post](ctx, others.ID); err != nil || kept.Title != "Bao's" {
		t.Errorf("Bao's post is %+v: %v", kept, err)
	}
}

func TestTheGrantsAreReadOncePerRequest(t *testing.T) {
	read := &queries{}
	client := newAppWith(t, laravel.Options{QueryListener: read.listen}, panel())
	seed(t, client.Context(), "admin")

	read.reset()
	client.ActingAs(&cam).Get("/admin/posts").AssertOK()
	if count := read.counted(); count != 1 {
		t.Errorf("a list's checks read the grants %d times", count)
	}
}
