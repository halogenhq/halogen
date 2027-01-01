package settings_test

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"os"
	"reflect"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/crypt"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	halogenschema "halogenhq.dev/halogen/schema"

	settings "github.com/halogenhq/halogen-settings/go"
)

const (
	key           = "sk_live_stored"
	signingSecret = "whsec_stored"
	cached        = "halogen-settings:payments:"
)

type user struct {
	ID int64 `json:"id"`
}

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }

func (*user) Tenants(ctx context.Context) ([]team, error) {
	return model.Query[team]().OrderBy("id").Get(ctx)
}

func (*user) CanAccessTenant(context.Context, *team) (bool, error) { return true, nil }

var ada = user{ID: 1}

// team is the tenant of the panel with teams.
type team struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
	Slug string `json:"slug"`
}

func (t team) TenantName() string { return t.Name }

func (team) RouteKeyName() string { return "slug" }

var fixtures = []db.Migration{{Name: "2026_12_17_000001_create_teams_table", Run: func(ctx context.Context) error {
	return schema.Create(ctx, "teams", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("slug")
	})
}}}

type payments struct {
	Provider string      `json:"provider"`
	Retries  int64       `json:"retries"`
	APIKey   form.Secret `json:"api_key"`
	Webhook  webhook     `json:"webhook"`
}

func (payments) Group() string { return "payments" }

func (payments) Defaults() payments {
	return payments{Provider: "stripe", Retries: 3, Webhook: webhook{Timeout: 10}}
}

// webhook is where the provider calls back, which no page field edits.
type webhook struct {
	URL           string      `json:"url"`
	SigningSecret form.Secret `json:"signing_secret"`
	Timeout       int64       `json:"timeout"`
}

var defaulted = payments{}.Defaults()

// vault is a group that holds its secrets under a pointer, in a list of
// nested groups and in a map.
type vault struct {
	FallbackKey *form.Secret           `json:"fallback_key"`
	Endpoints   []endpoint             `json:"endpoints"`
	Signing     map[string]form.Secret `json:"signing"`
}

func (vault) Group() string { return "vault" }

type endpoint struct {
	URL    string      `json:"url"`
	Secret form.Secret `json:"secret"`
}

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

func paymentsPage(title string, store halogen.PageStore[payments, user]) *halogen.Page[payments, user] {
	return halogen.NewPage[payments](title, everyone).
		Form(func(p *payments) *form.Form {
			return form.New(form.NewTextInput(&p.Provider).Required(), form.NewTextInput(&p.Retries), form.NewTextInput(&p.APIKey))
		}).
		Store(store)
}

func teamPage() *halogen.Page[payments, user] {
	return paymentsPage("Team payments", settings.TenantStore[payments, user, int64]())
}

// panel has no tenants, so the tenant's page has none to read its group under.
func panel() *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(settings.New[user]()).
		Pages(paymentsPage("Payments", settings.Store[payments, user]()), teamPage())
}

func teamsPanel() *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Tenant[team]().Plugins(settings.New[user]()).
		Pages(teamPage())
}

// newApp returns an application on SQLite, or on the database that
// DATABASE_URL names, with the plugin's table.
func newApp(t *testing.T, panel *halogen.Panel[user]) *laraveltest.Client {
	t.Helper()

	return laraveltest.New(t, laravel.Options{
		Drivers:    []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages:   []laravel.Package{panel},
		Migrations: fixtures,
	},
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	)
}

func payload(t *testing.T, ctx context.Context, tenant string) string {
	t.Helper()

	return stored(t, ctx, payments{}.Group(), tenant)
}

func stored(t *testing.T, ctx context.Context, name, tenant string) string {
	t.Helper()
	text, err := db.Table("halogen_settings").Where("name", "=", name).Where("tenant", "=", tenant).Value[string](ctx, "payload")
	if err != nil {
		t.Fatal(err)
	}

	return text
}

func load(t *testing.T, ctx context.Context) payments {
	t.Helper()
	loaded, err := settings.Load[payments](ctx)
	if err != nil {
		t.Fatal(err)
	}

	return *loaded
}

func store(t *testing.T, ctx context.Context, group payments) {
	t.Helper()
	if err := settings.Save(ctx, &group); err != nil {
		t.Fatal(err)
	}
}

func save(provider, apiKey string) map[string]any {
	return map[string]any{"provider": provider, "retries": 3, "api_key": apiKey}
}

func TestThePluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(settings.New[user]()), "settings", os.DirFS(t.TempDir()))
}

func TestAGroupIsTypedAndItsSecretsAreEncryptedInTheTableAndTheCache(t *testing.T) {
	ctx := newApp(t, panel()).Context()
	if loaded := load(t, ctx); loaded != defaulted {
		t.Fatalf("the group loads %+v", loaded)
	}

	saved := payments{Provider: "adyen", Retries: 5, APIKey: form.NewSecret(key), Webhook: webhook{
		URL: "https://example.com/hook", SigningSecret: form.NewSecret(signingSecret), Timeout: 30,
	}}
	store(t, ctx, saved)
	if loaded := load(t, ctx); loaded != saved {
		t.Fatalf("the group loads %+v", loaded)
	}
	if stored := payload(t, ctx, ""); !strings.Contains(stored, "adyen") || strings.Contains(stored, key) || strings.Contains(stored, signingSecret) {
		t.Errorf("the row holds %s", stored)
	}
	entry, ok, err := cache.Get[map[string]any](ctx, cached)
	if err != nil || !ok {
		t.Fatalf("the cache holds %v, %t: %v", entry, ok, err)
	}
	if text := entry["payload"].(string); strings.Contains(text, key) || strings.Contains(text, signingSecret) {
		t.Errorf("the cache holds %s", text)
	}
}

func TestASecretUnderAPointerInAListOrInAMapIsEncryptedToo(t *testing.T) {
	ctx := newApp(t, panel()).Context()
	saved := vault{
		FallbackKey: new(form.NewSecret("sk_live_fallback")),
		Endpoints:   []endpoint{{URL: "https://example.com/hook", Secret: form.NewSecret("whsec_endpoint")}},
		Signing:     map[string]form.Secret{"stripe": form.NewSecret("whsec_signing")},
	}
	if err := settings.Save(ctx, &saved); err != nil {
		t.Fatal(err)
	}
	if loaded, err := settings.Load[vault](ctx); err != nil || !reflect.DeepEqual(*loaded, saved) {
		t.Fatalf("the vault loads %+v: %v", loaded, err)
	}

	row := stored(t, ctx, vault{}.Group(), "")
	if !strings.Contains(row, "https://example.com/hook") {
		t.Errorf("the row holds %s", row)
	}
	for _, secret := range []string{"sk_live_fallback", "whsec_endpoint", "whsec_signing"} {
		if strings.Contains(row, secret) {
			t.Errorf("the row holds %s in the clear: %s", secret, row)
		}
	}
}

func TestAFieldThatTheRowLacksKeepsItsDefaultAtAnyDepthAndAnUndeclaredValueStays(t *testing.T) {
	ctx := newApp(t, panel()).Context()
	now := date.Now(ctx)
	err := db.Table("halogen_settings").Insert(ctx, db.Values{
		"name": "payments", "tenant": "", "payload": `{"provider":"adyen","webhook":{"url":"https://example.com/hook"},"region":"eu"}`,
		"revision": 1, "created_at": now, "updated_at": now,
	})
	if err != nil {
		t.Fatal(err)
	}

	want := payments{Provider: "adyen", Retries: 3, Webhook: webhook{URL: "https://example.com/hook", Timeout: 10}}
	loaded := load(t, ctx)
	if loaded != want {
		t.Fatalf("the group loads %+v", loaded)
	}
	store(t, ctx, loaded)
	if stored := payload(t, ctx, ""); !strings.Contains(stored, `"region":"eu"`) {
		t.Errorf("the save dropped the region: %s", stored)
	}
}

func TestEachTenantHasAGroupOfItsOwn(t *testing.T) {
	ctx := newApp(t, panel()).Context()
	forge := payments{Provider: "adyen", Retries: 3, Webhook: webhook{Timeout: 10}}
	if err := settings.SaveTenant(ctx, 1, &forge); err != nil {
		t.Fatal(err)
	}
	for tenant, want := range map[int64]payments{1: forge, 2: defaulted} {
		if loaded, err := settings.LoadTenant[payments](ctx, tenant); err != nil || *loaded != want {
			t.Errorf("tenant %d loads %+v: %v", tenant, loaded, err)
		}
	}
	if loaded := load(t, ctx); loaded != defaulted {
		t.Errorf("the application loads %+v", loaded)
	}
}

func TestASaveThatRollsBackLeavesTheRowAndTheCacheAlone(t *testing.T) {
	ctx := newApp(t, panel()).Context()
	kept := payments{Provider: "adyen", Retries: 3, Webhook: webhook{Timeout: 10}}
	store(t, ctx, kept)
	failed := errors.New("the request failed after the save")
	err := db.Transaction(ctx, func(ctx context.Context) error {
		if err := settings.Save(ctx, &payments{Provider: "braintree", Retries: 3}); err != nil {
			return err
		}

		return failed
	})
	if !errors.Is(err, failed) {
		t.Fatalf("the transaction ended with %v", err)
	}

	if loaded := load(t, ctx); loaded != kept {
		t.Errorf("the cache holds %+v", loaded)
	}
	if err := cache.Forget(ctx, cached); err != nil {
		t.Fatal(err)
	}
	if loaded := load(t, ctx); loaded != kept {
		t.Errorf("the row holds %+v", loaded)
	}
}

func TestThePageKeepsTheSecretOutAndMergesASaveThatAnotherOvertook(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	store(t, ctx, payments{Provider: "stripe", Retries: 3, APIKey: form.NewSecret(key)})
	const page = "/admin/payments"
	editor := client.ActingAs(&ada)
	opened := editor.Get(page).AssertOK().AssertDontSee(key).Prop[string]("record.$version")

	// A blank key keeps the stored one.
	editor.From(page).WithoutRedirects().WithHeader("If-Match", opened).PatchJSON(page, save("adyen", "")).AssertRedirect(page)
	if loaded := load(t, ctx); loaded.Provider != "adyen" || loaded.APIKey.Expose() != key {
		t.Fatalf("the save left %+v", loaded)
	}

	late := editor.From(page).WithHeader("If-Match", opened).PatchJSON(page, save("braintree", "")).AssertOK()
	conflict := late.Flash[halogenschema.Conflict]("conflict")
	if theirs := string(conflict.Theirs["provider"]); theirs != `"adyen"` {
		t.Errorf("the late save brought %s", theirs)
	}
	if _, ok := conflict.Theirs["api_key"]; ok {
		t.Error("the conflict brought the key")
	}
	if loaded := load(t, ctx); loaded.Provider != "adyen" {
		t.Errorf("the late save wrote %+v", loaded)
	}
}

func TestThePageReadsTheRowWhateverTheCacheKeeps(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	old := payments{Provider: "stripe", Retries: 3, APIKey: form.NewSecret("sk_live_old"), Webhook: webhook{Timeout: 10}}
	store(t, ctx, old)
	load(t, ctx)
	// A write that the cache missed, as a failed put after the commit, or two
	// saves' puts out of order, leave the cache behind the row.
	sealed, err := crypt.EncryptString(ctx, key)
	if err != nil {
		t.Fatal(err)
	}
	rotated, err := json.Marshal(map[string]any{
		"provider": "adyen", "retries": 3, "api_key": sealed, "webhook": map[string]any{"url": "https://example.com/hook"},
	})
	if err != nil {
		t.Fatal(err)
	}
	_, err = db.Table("halogen_settings").Where("name", "=", "payments").Update(ctx, db.Values{"payload": string(rotated), "revision": 2})
	if err != nil {
		t.Fatal(err)
	}
	if loaded := load(t, ctx); loaded != old {
		t.Fatalf("the cache holds %+v", loaded)
	}

	const page = "/admin/payments"
	editor := client.ActingAs(&ada)
	opened := editor.Get(page).AssertOK().AssertProp("record.provider", "adyen").Prop[string]("record.$version")
	editor.From(page).WithoutRedirects().WithHeader("If-Match", opened).PatchJSON(page, save("adyen", "")).AssertRedirect(page)

	if err := cache.Forget(ctx, cached); err != nil {
		t.Fatal(err)
	}
	want := payments{Provider: "adyen", Retries: 3, APIKey: form.NewSecret(key), Webhook: webhook{URL: "https://example.com/hook", Timeout: 10}}
	if loaded := load(t, ctx); loaded != want {
		t.Errorf("the row holds %+v", loaded)
	}
}

func insertTeams(t *testing.T, ctx context.Context) {
	t.Helper()
	for _, values := range []db.Values{{"id": 1, "name": "The Forge", "slug": "forge"}, {"id": 2, "name": "The Anvil", "slug": "anvil"}} {
		if err := db.Table("teams").Insert(ctx, values); err != nil {
			t.Fatal(err)
		}
	}
}

func TestTheTenantsPageEditsTheGroupOfItsTenantAlone(t *testing.T) {
	client := newApp(t, teamsPanel())
	ctx := client.Context()
	insertTeams(t, ctx)
	const forge = "/admin/forge/team-payments"
	editor := client.ActingAs(&ada)
	opened := editor.Get(forge).AssertOK().AssertProp("record.provider", "stripe").Prop[string]("record.$version")
	editor.From(forge).WithoutRedirects().WithHeader("If-Match", opened).PatchJSON(forge, save("adyen", key)).AssertRedirect(forge)

	if loaded, err := settings.LoadTenant[payments](ctx, 1); err != nil || loaded.Provider != "adyen" || loaded.APIKey.Expose() != key {
		t.Errorf("The Forge's group is %+v: %v", loaded, err)
	}
	editor.Get("/admin/anvil/team-payments").AssertOK().AssertProp("record.provider", "stripe")
	if loaded, err := settings.LoadTenant[payments](ctx, 2); err != nil || *loaded != defaulted {
		t.Errorf("The Anvil's group is %+v: %v", loaded, err)
	}
	if loaded := load(t, ctx); loaded != defaulted {
		t.Errorf("the application's group is %+v", loaded)
	}
}

func TestTheTenantsPageWithoutATenantReadsAndWritesNoGroup(t *testing.T) {
	client := newApp(t, panel())
	const page = "/admin/team-payments"
	editor := client.ActingAs(&ada)
	editor.Get(page).AssertInternalServerError()
	editor.From(page).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(page, map[string]any{"provider": "adyen", "retries": 3, "api_key": key}).AssertRedirect(page)
	client.AssertDatabaseCount("halogen_settings", 0)
}
