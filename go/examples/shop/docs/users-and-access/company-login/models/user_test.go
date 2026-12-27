package models

import (
	"context"
	"testing"

	"go.laravel.com/auth/social"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/schema"

	"shop/models"
	"shop/tests"
)

func TestAnAccountKeepsTheUserOfItsAddress(t *testing.T) {
	ctx := tests.New(t).Context()
	if err := schema.Alter(ctx, "users", func(table *schema.Blueprint) {
		table.String("password").Nullable().Change()
		table.String("okta_id").Nullable().Unique()
	}); err != nil {
		t.Fatal(err)
	}
	olivia, err := model.Query[models.User]().First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	linked := comes(t, ctx, "1", olivia.Email)
	if linked == nil || linked.ID != olivia.ID || linked.Password == nil {
		t.Errorf("a verified address brings %+v", linked)
	}
	if err := model.Update(ctx, &olivia, db.Values{"okta_id": nil, "email_verified_at": nil}); err != nil {
		t.Fatal(err)
	}
	linked = comes(t, ctx, "2", olivia.Email)
	if linked == nil || linked.ID != olivia.ID || linked.Password != nil || linked.EmailVerifiedAt == nil {
		t.Errorf("an address that was never verified brings %+v", linked)
	}
	if second := comes(t, ctx, "3", olivia.Email); second != nil {
		t.Errorf("a second account brings %+v", second)
	}
	if added := comes(t, ctx, "3", "Nina@shop.test"); added == nil || added.Email != "nina@shop.test" {
		t.Errorf("an address of its own brings %+v", added)
	}
}

func comes(t *testing.T, ctx context.Context, id, email string) *User {
	t.Helper()
	user, err := User{}.FindForSocialLogin(ctx, &social.Profile{
		ID: id, Provider: "okta", Name: "Nina", Email: email, EmailVerified: true,
		Raw: map[string]any{"groups": []any{"shop-staff"}},
	})
	if err != nil {
		t.Fatal(err)
	}

	return user
}
