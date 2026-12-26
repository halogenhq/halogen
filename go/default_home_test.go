package halogen_test

import (
	"context"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/config"
	"go.laravel.com/crypt"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

func emptyHome(t *testing.T, env config.Environment) *webtest.Response {
	t.Helper()
	members := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	client := laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{halogen.NewPanel("admin", members).Renderer(halogentest.NewFixtureRenderer())},
		Env: config.NewEnv(map[string]string{
			"APP_ENV": string(env), "APP_KEY": crypt.GenerateKey(crypt.AES256CBC), "APP_URL": "http://example.com",
			"CACHE_STORE": "memory", "SESSION_DRIVER": "memory",
		}),
	})

	return client.Client.NewBrowser().
		WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) }).
		Get("/admin").AssertOK()
}

func TestTheHomeOfAnEmptyPanelSaysThatItIsOpenLocallyOnlyWhileItIs(t *testing.T) {
	emptyHome(t, config.Local).AssertProp("guide.isLocal", true)
	emptyHome(t, config.Production).AssertPropMissing("guide.isLocal")
}
