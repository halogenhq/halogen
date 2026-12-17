package halogen_test

import (
	"context"
	"fmt"
	"strings"
	"sync"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
)

const (
	storedKey = "sk_live_stored"
	typedKey  = "sk_live_typed"
)

type gateway struct {
	Name string      `json:"name"`
	Key  form.Secret `json:"key"`
}

// gatewayStore holds the gateway's settings.
type gatewayStore struct {
	mu    sync.Mutex
	saved gateway
}

func (s *gatewayStore) Mount(context.Context, *staffer) (*gateway, error) {
	s.mu.Lock()
	defer s.mu.Unlock()

	return new(s.saved), nil
}

func (*gatewayStore) Version(context.Context, *staffer) (string, error) { return "", nil }

func (s *gatewayStore) Save(_ context.Context, _ *staffer, data gateway) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.saved = data

	return nil
}

func TestAPageNeverShowsNorLogsASecret(t *testing.T) {
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	store := &gatewayStore{saved: gateway{Name: "The Forge", Key: form.NewSecret(storedKey)}}
	page := halogen.NewPage[gateway]("Gateway", everyone).
		Form(func(g *gateway) *form.Form { return form.New(form.NewTextInput(&g.Name), form.NewTextInput(&g.Key)) }).
		Store(store)
	var saves []halogen.PageSaved
	client := laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Pages(page)},
		Listeners: []laravel.Listener{laravel.Listen(func(_ context.Context, e halogen.PageSaved) error {
			saves = append(saves, e)
			return nil
		})},
	})
	browser := client.Client.NewBrowser().
		WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 7}) })

	browser.Get("/admin/gateway").AssertOK().AssertDontSee(storedKey)
	browser.WithoutRedirects().PatchJSON("/admin/gateway", map[string]any{"name": "The Anvil", "key": ""}).AssertRedirect("/admin/gateway")
	if store.saved.Name != "The Anvil" || store.saved.Key.Expose() != storedKey {
		t.Fatalf("a blank key leaves %+v", store.saved)
	}
	browser.WithoutRedirects().PatchJSON("/admin/gateway", map[string]any{"name": "The Anvil", "key": typedKey}).AssertRedirect("/admin/gateway")
	if store.saved.Key.Expose() != typedKey {
		t.Fatalf("the typed key isn't saved")
	}
	logged := fmt.Sprintf("%+v %#v", saves, saves)
	if len(saves) != 2 || strings.Contains(logged, storedKey) || strings.Contains(logged, typedKey) {
		t.Errorf("the saves tell %s", logged)
	}
	if key, _ := saves[1].Change("key"); string(key.New) != `"[redacted]"` {
		t.Errorf("the key changes to %s", key.New)
	}
	if printed := fmt.Sprintf("%v %+v %s %#v", store.saved, store.saved, store.saved.Key, store.saved.Key); strings.Contains(printed, typedKey) {
		t.Errorf("printing the settings shows the key: %s", printed)
	}
}

type vaultEntry struct {
	Name string      `json:"name"`
	Key  form.Secret `json:"key"`
}

type vault struct{}

func (vault) Capabilities() halogen.SourceCapabilities { return halogen.SourceCapabilities{} }

func (vault) Records(context.Context, halogen.SourceQuery, *user) (halogen.SourcePage[vaultEntry], error) {
	return halogen.SourcePage[vaultEntry]{}, nil
}

func TestAStoresRowsHoldNoSecret(t *testing.T) {
	entries := halogen.NewStoreResource[vaultEntry, user](vault{}, func(e *vaultEntry) *string { return &e.Name }).
		Policy(open[vaultEntry]()).
		Table(func(e *vaultEntry) *table.Table { return table.New(table.NewTextColumn(&e.Name)) }).
		WithoutCreatePage().WithoutEditPage().WithoutViewPage()
	message := boot(t, halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Resources(entries))
	if !strings.Contains(message, "its rows hold a form.Secret in Key, which the lists, the API and MCP read") {
		t.Errorf("the boot fails with %s", message)
	}
}

func TestAPageTablesRowsHoldNoSecret(t *testing.T) {
	entries := halogen.NewSourceTable(vault{}, func(e *vaultEntry) *string { return &e.Name }, func(e *vaultEntry) *table.Table {
		return table.New(table.NewTextColumn(&e.Name))
	})
	page := halogen.NewPage[preferences]("Vault", everyone).Table(entries)
	message := boot(t, halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Pages(page))
	if !strings.Contains(message, "its rows hold a form.Secret in Key") {
		t.Errorf("the boot fails with %s", message)
	}
}

func TestAPageOverAStoreTakesNoHookOfItsOwnForIt(t *testing.T) {
	everyone := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }
	page := halogen.NewPage[gateway]("Gateway", everyone).
		Form(func(g *gateway) *form.Form { return form.New(form.NewTextInput(&g.Name)) }).
		MountFunc(func(context.Context, *staffer) (*gateway, error) { return nil, nil }).
		Store(&gatewayStore{})
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).Pages(page)}})
	if err == nil || !strings.Contains(err.Error(), "takes its mount, version and save from its Store, which its MountFunc would replace") {
		t.Errorf("the boot fails with %v", err)
	}
}
