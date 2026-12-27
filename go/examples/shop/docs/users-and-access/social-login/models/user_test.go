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
		})
	}})
}

func TestAVerifiedAddressReplacesThePasswordOfAnUnverifiedUser(t *testing.T) {
	ctx := tests.New(t, laraveltest.OptionFunc(alterUsers)).Context()
	olivia, err := model.Query[models.User]().First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	comes := func(isVerified bool) *User {
		user, err := User{}.FindForSocialLogin(ctx, &social.Profile{ID: "1", Provider: social.GitHub, Email: olivia.Email, EmailVerified: isVerified})
		if err != nil {
			t.Fatal(err)
		}
		return user
	}

	if user := comes(true); user == nil || user.ID != olivia.ID || user.Password == nil {
		t.Errorf("a verified user is %+v", user)
	}
	if err := model.Update(ctx, &olivia, db.Values{"email_verified_at": nil}); err != nil {
		t.Fatal(err)
	}
	if user := comes(false); user != nil {
		t.Errorf("an address that GitHub didn't verify brings %+v", user)
	}
	if user := comes(true); user == nil || user.ID != olivia.ID || user.Password != nil || user.EmailVerifiedAt == nil {
		t.Errorf("an unverified user is %+v", user)
	}
}
