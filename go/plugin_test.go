package settings_test

import (
	"cmp"
	"context"
	"os"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	settings "github.com/halogenhq/halogen-settings/go"
)

const key = "sk_live_stored"

type user struct {
	ID int64 `json:"id"`
}

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }

var ada = user{ID: 1}

type payments struct {
	Provider string      `json:"provider"`
	Retries  int64       `json:"retries"`
	APIKey   form.Secret `json:"api_key"`
}

func (payments) Group() string { return "payments" }

func (payments) Defaults() payments { return payments{Provider: "stripe", Retries: 3} }

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

func panel() *halogen.Panel[user] {
	page := halogen.NewPage[payments]("Payments", everyone).
		Form(func(p *payments) *form.Form {
			return form.New(form.NewTextInput(&p.Provider).Required(), form.NewTextInput(&p.Retries), form.NewTextInput(&p.APIKey))
		}).
		Store(settings.Store[payments, user]())

	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(settings.New[user]()).Pages(page)
}

// newApp returns an application on SQLite, or on the database that
// DATABASE_URL names, with the plugin's table.
func newApp(t *testing.T) *laraveltest.Client {
	t.Helper()

	return laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: []laravel.Package{panel()},
	},
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	)
}

func payload(t *testing.T, ctx context.Context, tenant string) string {
	t.Helper()
	text, err := db.Table("halogen_settings").Where("name", "=", "payments").Where("tenant", "=", tenant).Value[string](ctx, "payload")
	if err != nil {
		t.Fatal(err)
	}

	return text
}

func TestThePluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(settings.New[user]()), "settings", os.DirFS(t.TempDir()))
}

func TestAGroupIsTypedAndItsSecretIsEncryptedInTheTableAndTheCache(t *testing.T) {
	ctx := newApp(t).Context()
	loaded, err := settings.Load[payments](ctx)
	if err != nil || *loaded != (payments{Provider: "stripe", Retries: 3}) {
		t.Fatalf("the group loads %+v: %v", loaded, err)
	}

	saved := payments{Provider: "adyen", Retries: 5, APIKey: form.NewSecret(key)}
	if err := settings.Save(ctx, &saved); err != nil {
		t.Fatal(err)
	}
	loaded, err = settings.Load[payments](ctx)
	if err != nil || *loaded != saved {
		t.Fatalf("the group loads %+v: %v", loaded, err)
	}
	if stored := payload(t, ctx, ""); !strings.Contains(stored, "adyen") || strings.Contains(stored, key) {
		t.Errorf("the row holds %s", stored)
	}
	cached, ok, err := cache.Get[map[string]any](ctx, "halogen-settings:payments:")
	if err != nil || !ok || strings.Contains(cached["payload"].(string), key) {
		t.Errorf("the cache holds %v, %t: %v", cached, ok, err)
	}
}

func TestAFieldThatTheRowLacksKeepsItsDefaultAndAnUndeclaredValueStays(t *testing.T) {
	ctx := newApp(t).Context()
	now := date.Now(ctx)
	err := db.Table("halogen_settings").Insert(ctx, db.Values{
		"name": "payments", "tenant": "", "payload": `{"provider":"adyen","webhook":"https://example.com/hook"}`,
		"revision": 1, "created_at": now, "updated_at": now,
	})
	if err != nil {
		t.Fatal(err)
	}

	loaded, err := settings.Load[payments](ctx)
	if err != nil || loaded.Provider != "adyen" || loaded.Retries != 3 {
		t.Fatalf("the group loads %+v: %v", loaded, err)
	}
	if err := settings.Save(ctx, loaded); err != nil {
		t.Fatal(err)
	}
	if stored := payload(t, ctx, ""); !strings.Contains(stored, "https://example.com/hook") {
		t.Errorf("the save dropped the webhook: %s", stored)
	}
}

func TestEachTenantHasAGroupOfItsOwn(t *testing.T) {
	ctx := newApp(t).Context()
	forge := payments{Provider: "adyen", Retries: 3}
	if err := settings.SaveTenant(ctx, 1, &forge); err != nil {
		t.Fatal(err)
	}
	defaulted := payments{Provider: "stripe", Retries: 3}
	for tenant, want := range map[any]payments{1: forge, 2: defaulted} {
		if loaded, err := settings.LoadTenant[payments](ctx, tenant); err != nil || *loaded != want {
			t.Errorf("tenant %v loads %+v: %v", tenant, loaded, err)
		}
	}
	if loaded, err := settings.Load[payments](ctx); err != nil || *loaded != defaulted {
		t.Errorf("the application loads %+v: %v", loaded, err)
	}
}

func TestThePageKeepsTheSecretOutAndMergesASaveThatAnotherOvertook(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	if err := settings.Save(ctx, &payments{Provider: "stripe", Retries: 3, APIKey: form.NewSecret(key)}); err != nil {
		t.Fatal(err)
	}
	const page = "/admin/payments"
	editor := client.ActingAs(&ada)
	opened := editor.Get(page).AssertOK().AssertDontSee(key).Prop[string]("record.version")
	save := func(provider, version string) map[string]any {
		return map[string]any{"provider": provider, "retries": 3, "api_key": "", "version": version}
	}

	// A blank key keeps the stored one.
	editor.From(page).WithoutRedirects().PatchJSON(page, save("adyen", opened)).AssertRedirect(page)
	if loaded, err := settings.Load[payments](ctx); err != nil || loaded.Provider != "adyen" || loaded.APIKey.Expose() != key {
		t.Fatalf("the save left %+v: %v", loaded, err)
	}

	late := editor.From(page).PatchJSON(page, save("braintree", opened)).AssertOK()
	conflict := late.Flash[schema.Conflict]("conflict")
	if theirs := string(conflict.Theirs["provider"]); theirs != `"adyen"` {
		t.Errorf("the late save brought %s", theirs)
	}
	if _, ok := conflict.Theirs["api_key"]; ok {
		t.Error("the conflict brought the key")
	}
	if loaded, err := settings.Load[payments](ctx); err != nil || loaded.Provider != "adyen" {
		t.Errorf("the late save wrote %+v: %v", loaded, err)
	}
}
