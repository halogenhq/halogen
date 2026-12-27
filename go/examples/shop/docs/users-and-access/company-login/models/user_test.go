package models

import (
	"context"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth/social"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"

	"shop/models"
	"shop/tests"
)

func alterUsers(_ testing.TB, o *laravel.Options) {
	o.Migrations = append(o.Migrations, db.Migration{Name: "2026_12_27_120000_alter_users_table", Run: func(ctx context.Context) error {
		return schema.Alter(ctx, "users", func(table *schema.Blueprint) {
			table.String("password").Nullable().Change()
			table.String("okta_id").Nullable().Unique()
		})
	}})
}

func TestAnAccountKeepsTheUserOfItsAddress(t *testing.T) {
	ctx := tests.New(t, laraveltest.OptionFunc(alterUsers)).Context()
	olivia, err := model.Query[models.User]().First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	linked := comes(t, ctx, "1", olivia.Email)
	if linked == nil || linked.ID != olivia.ID || linked.Password == nil {
		t.Errorf("a verified address brings %+v", linked)
	}
	if err := model.Update(ctx, linked, db.Values{"okta_id": nil, "email_verified_at": nil}); err != nil {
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
