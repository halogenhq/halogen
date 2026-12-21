package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"

	"shop/database/factories"
	setup "shop/docs/users-and-access/tenancy/set-up/admin"
	domains "shop/docs/users-and-access/tenant-pages/domains/admin"
	"shop/docs/users-and-access/tenant-pages/domains/bootstrap"
	"shop/models"
	"shop/tests"
)

func TestTheTeamEntersOnlyItsOwnStore(t *testing.T) {
	for _, tc := range []struct {
		name                  string
		panel                 *halogen.Panel[models.User]
		audio, books, missing string
	}{
		{"slug", setup.Panel(), "/shops/audio", "/shops/books", "/shops/missing"},
		{"prefix", setup.PrefixedPanel(), "/shops/store/audio", "/shops/store/books", "/shops/store/missing"},
		{"domain", domains.Panel(), "http://audio.shop.example.com/shops", "http://books.shop.example.com/shops", "http://missing.shop.example.com/shops"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			tc.panel.TenantMiddleware(web.MiddlewareFunc(func(r *web.Request, next web.Next) *web.Response {
				current, err := models.CurrentStore(r)
				if err != nil {
					return web.Fail(err)
				}
				return next(r).WithHeader("X-Store", current.Slug)
			}))
			const host = "http://shop.example.com"
			client := tests.New(t, laraveltest.Env(map[string]string{"APP_URL": host}), laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
				o.Packages = append(o.Packages, tc.panel)
				if tc.name == "domain" {
					o.Middleware = bootstrap.Hosts
				}
			}))
			staff := client.Create(factories.User.State(factories.Staff))
			admin := client.Create(factories.User)
			ctx := client.Context()
			if _, err := models.CurrentStore(ctx); err == nil {
				t.Fatal("expected a missing store outside the panel")
			}
			audio := models.Store{Name: "Audio", Slug: "audio"}
			books := models.Store{Name: "Books", Slug: "books"}
			for _, s := range []*models.Store{&audio, &books} {
				if err := model.Create(ctx, s); err != nil {
					t.Fatal(err)
				}
			}
			root := "/shops"
			if tc.name == "domain" {
				root = host + "/shops"
				client.Client.NewBrowser().WithoutRedirects().Get(tc.audio).AssertRedirect(root + "/login")
			}
			member := client.ActingAs(&staff).WithoutRedirects()
			member.Get(root).AssertForbidden()
			if err := model.Attach(ctx, &audio, staff); err != nil {
				t.Fatal(err)
			}
			member.Get(root).AssertRedirect(tc.audio)
			member.Get(tc.audio).AssertOK().AssertHeader("X-Store", "audio").AssertProp("panel.tenant.name", "Audio")
			member.Get(tc.books).AssertNotFound()
			member.Get(tc.missing).AssertNotFound()
			client.ActingAs(&admin).Get(tc.books).AssertOK().AssertHeader("X-Store", "books")
		})
	}
}
