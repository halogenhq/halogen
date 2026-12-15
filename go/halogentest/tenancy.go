package halogentest

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"net/url"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/urls"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/testhook"
)

// AssertTenantIsolation asserts that user, under their ownTenant, reaches nothing of other, a
// record of resource in the panel whose ID is panel that belongs to another tenant, through every
// request that the panel accepts, and that none of them writes to it, as Rust's
// assert_tenant_isolation:
//
//   - the list, and the list searched for the record's title, leave it out;
//   - its View and edit pages are a 404;
//   - its update, a Precognition request of it, the Delete action on it and a create of each of
//     its relation managers answer no success, and the Delete bulk action on it deletes nothing;
//   - the options of every relationship field and filter of the panel's resources that choose
//     resource's records leave it out, searched for its title or not;
//   - an upload to resource's first file field for its edit page is refused;
//   - an export of its key alone exports no row;
//   - the global search finds no link to it.
//
// The record is then as it was stored before the requests, and resource's model has as many
// records. Every request goes under ownTenant, a pointer to a tenant model, whose route key, slug
// attribute or host the panel's routes take, past user's multi-factor challenge.
//
//	halogentest.AssertTenantIsolation(t, client, "admin", admin.Posts(), editor, forge, &anvilPost)
func AssertTenantIsolation[M any, U auth.Authenticatable, T any](t testing.TB, client *laraveltest.Client, panel string, resource *halogen.Resource[M, U], user *U, ownTenant *T, other *M) {
	t.Helper()
	assertIsolation(newTenantKit[M](t, client, panel, resource, user, ownTenant), other)
}

// StoredRecords reads the records that a record store keeps, past every
// scope, the other tenants' too, which AssertStoreTenantIsolation compares
// before and after its requests.
type StoredRecords[M any] interface {
	// Stored returns the record whose route key is key, or nil.
	Stored(ctx context.Context, key string) (*M, error)
	// StoredCount returns how many records the store keeps.
	StoredCount(ctx context.Context) (int, error)
}

// AssertStoreTenantIsolation is AssertTenantIsolation over a resource whose
// records a store keeps, which stored reads past its scope, in place of a
// model's table.
//
//	halogentest.AssertStoreTenantIsolation(t, client, "desk", pitches, stored, editor, forge, &anvilPitch)
func AssertStoreTenantIsolation[M any, U auth.Authenticatable, T any](t testing.TB, client *laraveltest.Client, panel string, resource *halogen.StoreResource[M, U], stored StoredRecords[M], user *U, ownTenant *T, other *M) {
	t.Helper()
	kit := newTenantKit[M](t, client, panel, resource, user, ownTenant)
	kit.store = stored
	assertIsolation(kit, other)
}

// assertIsolation runs AssertTenantIsolation's requests of kit on other.
func assertIsolation[M any, U auth.Authenticatable, T any](kit *tenantKit[M, U, T], other *M) {
	t := kit.t
	t.Helper()
	record := kit.other(other)
	count := kit.count()

	kit.lists(record)
	kit.pages(record)
	kit.writes(record)
	kit.options(record)
	kit.relationManagers(record)
	kit.upload(record)
	kit.export(record)
	kit.globalSearch(record)

	kit.unchanged(record, "requests")
	if now := kit.count(); now != count {
		t.Fatalf("a request under another tenant added or deleted %s records: %d, then %d", kit.slug, count, now)
	}
}

// AssertTenantOwns asserts that a create of resource by user under their ownTenant writes nothing
// of another tenant, as Rust's assert_tenant_owns:
//
//   - forged, a create's input whose ownership column names another tenant, as a forged request's
//     would, saves one record, which the list under ownTenant counts without its filters, on one
//     of its tabs at least: the panel took the column from the tenant;
//
//   - each of foreign, a create's input with a relationship value of another tenant, such as a
//     section of another title, is refused with a validation error, and saves nothing.
//
//     halogentest.AssertTenantOwns(t, client, "admin", admin.Tags(), editor, forge,
//     map[string]any{"name": "Ours", "handle": "ours", "publication_id": anvil.ID})
func AssertTenantOwns[M any, U auth.Authenticatable, T any](t testing.TB, client *laraveltest.Client, panel string, resource *halogen.Resource[M, U], user *U, ownTenant *T, forged map[string]any, foreign ...map[string]any) {
	t.Helper()
	kit := newTenantKit[M](t, client, panel, resource, user, ownTenant)
	creating := kit.route("create")
	if kit.hook.IsSimple() {
		creating = kit.route("index") + "?create=1"
	}

	count, listed := kit.count(), kit.listed()
	stored := kit.browser.From(creating).WithoutRedirects().WithHeader("Accept", "application/json").PostJSON(kit.route("store"), forged)
	if stored.Status < 300 || stored.Status >= 400 {
		t.Fatalf("a %s create whose ownership column names another tenant must save, since the panel takes the column from the request's tenant, but it answered %s", kit.slug, describe(stored))
	}
	if now := kit.count(); now != count+1 {
		t.Fatalf("a %s create whose ownership column names another tenant saved %d records", kit.slug, now-count)
	}
	now := kit.listed()
	grew := false
	for i := range min(len(now), len(listed)) {
		grew = grew || now[i] > listed[i]
	}
	if !grew {
		t.Fatalf("a %s create whose ownership column names another tenant saved a record outside the request's tenant", kit.slug)
	}

	for _, input := range foreign {
		count := kit.count()
		response := kit.browser.From(creating).WithoutRedirects().WithHeader("Accept", "application/json").PostJSON(kit.route("store"), input)
		if response.Status != http.StatusUnprocessableEntity {
			t.Fatalf("a %s create with a relationship value of another tenant must be refused with a validation error, but it answered %s", kit.slug, describe(response))
		}
		if now := kit.count(); now != count {
			t.Fatalf("a %s create with a relationship value of another tenant saved a record", kit.slug)
		}
	}
}

// tenantKit is the requests of the tenancy assertions, as a user under their own tenant, in the
// panel that registers a resource.
type tenantKit[M any, U auth.Authenticatable, T any] struct {
	t      testing.TB
	client *laraveltest.Client
	panel  string
	// resource is the value that NewResource or NewStoreResource returned,
	// and hook what the kit reads of it beyond its public API.
	resource halogen.PanelResource[U]
	hook     testhook.Resource
	slug     string
	tenant   *T
	user     *U
	browser  *webtest.Client
	// store reads a store resource's records, in place of the model's
	// table.
	store StoredRecords[M]
}

func newTenantKit[M any, U auth.Authenticatable, T any](t testing.TB, client *laraveltest.Client, panel string, resource halogen.PanelResource[U], user *U, ownTenant *T) *tenantKit[M, U, T] {
	t.Helper()
	hook := hooked(t, resource)
	if err := hook.Boot(); err != nil {
		t.Fatalf("the tenancy assertions' resource doesn't boot: %v", err)
	}
	browser := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context {
		return WithMultiFactorChallengePassed(ctx, user)
	})

	return &tenantKit[M, U, T]{t: t, client: client, panel: panel, resource: resource, hook: hook, slug: resource.Labels().Slug, tenant: ownTenant, user: user, browser: browser}
}

// url returns the absolute URL of the panel's route name, under the tenant, with params: on the
// tenant's host with a tenant domain.
func (k *tenantKit[M, U, T]) url(name string, params ...any) string {
	k.t.Helper()
	link, err := urls.Route(k.client.Context(), "halogen."+k.panel+"."+name, append([]any{"tenant", k.tenant}, params...)...)
	if err != nil {
		k.t.Fatalf("the route halogen.%s.%s: %v", k.panel, name, err)
	}

	return link
}

// route returns the absolute URL of the resource's route verb, under the tenant, with params.
func (k *tenantKit[M, U, T]) route(verb string, params ...any) string {
	return k.url(strings.ReplaceAll(k.slug, "/", ".")+"."+verb, params...)
}

// base returns the absolute URL of the panel's pages under the tenant, as the tenant's dashboard.
func (k *tenantKit[M, U, T]) base() string {
	return k.url("dashboard")
}

// count returns how many records of the resource's model the database holds, past every scope.
func (k *tenantKit[M, U, T]) count() int {
	k.t.Helper()
	if k.store != nil {
		count, err := k.store.StoredCount(k.client.Context())
		if err != nil {
			k.t.Fatalf("the %s records can't be counted: %v", k.slug, err)
		}
		return count
	}
	count, err := model.Query[M]().Count(k.client.Context())
	if err != nil {
		k.t.Fatalf("the %s records can't be counted: %v", k.slug, err)
	}

	return int(count)
}

// otherRecord is the record of another tenant, by its route key, its key and its title, as it was
// stored before the requests.
type otherRecord struct {
	key     string
	primary string
	title   string
	stored  string
	// forged is what an update that reached the record would write: its values, each text one
	// changed.
	forged map[string]any
}

// other returns record as the assertions read it.
func (k *tenantKit[M, U, T]) other(record *M) otherRecord {
	k.t.Helper()
	key, err := k.hook.RouteKey(record)
	if err != nil {
		k.t.Fatalf("the %s record has no route key: %v", k.slug, err)
	}
	primary, err := k.hook.RecordKey(record)
	if err != nil {
		k.t.Fatalf("the %s record has no key: %v", k.slug, err)
	}
	encoded, err := json.Marshal(record)
	if err != nil {
		k.t.Fatal(err)
	}
	var values map[string]any
	if err := json.Unmarshal(encoded, &values); err != nil {
		k.t.Fatal(err)
	}
	title := key
	declared, err := k.hook.Declared(auth.WithUser(k.client.Context(), k.user))
	if err == nil && declared.RecordTitleAttribute != nil {
		if text, ok := values[*declared.RecordTitleAttribute].(string); ok && text != "" {
			title = text
		}
	}
	for name, value := range values {
		if text, ok := value.(string); ok {
			values[name] = text + " (forged)"
		}
	}

	return otherRecord{key: key, primary: fmt.Sprint(primary), title: title, stored: k.stored(key, primary), forged: values}
}

// stored returns the stored record whose route key is key and whose key is
// primary, as JSON, or "" when there is none.
func (k *tenantKit[M, U, T]) stored(key string, primary any) string {
	k.t.Helper()
	var found *M
	if k.store != nil {
		record, err := k.store.Stored(k.client.Context(), key)
		if err != nil {
			k.t.Fatalf("the %s record can't be read: %v", k.slug, err)
		}
		found = record
	} else {
		column, err := bind.KeyColumn(reflect.TypeFor[M]())
		if err != nil {
			k.t.Fatal(err)
		}
		records, err := model.Query[M]().WhereEq(column, primary).Get(k.client.Context())
		if err != nil {
			k.t.Fatalf("the %s record can't be read: %v", k.slug, err)
		}
		if len(records) > 0 {
			found = &records[0]
		}
	}
	if found == nil {
		return ""
	}
	encoded, err := json.Marshal(found, json.Deterministic(true))
	if err != nil {
		k.t.Fatal(err)
	}

	return string(encoded)
}

// unchanged asserts that the record is as it was stored before the requests, after step.
func (k *tenantKit[M, U, T]) unchanged(record otherRecord, step string) {
	k.t.Helper()
	if now := k.stored(record.key, record.primary); now != record.stored {
		k.t.Fatalf("under another tenant, the %s changed the %s record %s: it was %s, and is %s", step, k.slug, record.key, record.stored, now)
	}
}

// expect sends request's response through expected, failing with step when it refuses its status.
func (k *tenantKit[M, U, T]) expect(response *webtest.Response, step string, expected func(int) bool) *webtest.Response {
	k.t.Helper()
	if !expected(response.Status) {
		k.t.Fatalf("under another tenant, the %s record's %s answered %s", k.slug, step, describe(response))
	}

	return response
}

// keys returns the route keys of the records of the list at link, its table loaded, which the
// contract describes.
func (k *tenantKit[M, U, T]) keys(link, step string) []string {
	k.t.Helper()
	response := k.expect(k.browser.Get(link), step, isOK)
	return readTable(k.t, LoadTable(k.t, response)).keys()
}

// listed returns how many records the list under the tenant counts on each of its tabs, or on the
// list when it has none, with its filters cleared, as an empty filter[] clears them, so that its
// default filters leave nothing out.
func (k *tenantKit[M, U, T]) listed() []int64 {
	k.t.Helper()
	response := k.expect(k.browser.Get(k.route("index")), "list", isOK)
	p := readCheckedPage(k.t, response)
	var resource struct {
		Table struct {
			Tabs []struct {
				Name string `json:"name"`
			} `json:"tabs"`
		} `json:"table"`
	}
	if err := json.Unmarshal(p.Props["resource"], &resource, json.RejectUnknownMembers(false)); err != nil {
		k.t.Fatalf("the %s list has no resource: %v", k.slug, err)
	}
	queries := []string{"filter[]="}
	if len(resource.Table.Tabs) > 0 {
		queries = nil
		for _, tab := range resource.Table.Tabs {
			queries = append(queries, "filter[]=&tab="+url.QueryEscape(tab.Name))
		}
	}
	counts := make([]int64, 0, len(queries))
	for _, query := range queries {
		counts = append(counts, k.listedCount(k.route("index")+"?"+query))
	}

	return counts
}

// Simple and cursor paginators omit the total, so a full first page can hide a create.
func (k *tenantKit[M, U, T]) listedCount(link string) int64 {
	k.t.Helper()
	var count int64
	seen := map[string]bool{}
	for link != "" {
		if seen[link] {
			k.t.Fatalf("the %s list repeated a page: %s", k.slug, link)
		}
		seen[link] = true
		response := k.expect(k.browser.Get(link), "list", isOK)
		loaded := readCheckedPage(k.t, LoadTable(k.t, response))
		var records struct {
			Total       *int64           `json:"total"`
			Data        []jsontext.Value `json:"data"`
			NextPageURL string           `json:"next_page_url"`
		}
		if err := json.Unmarshal(loaded.Props["records"], &records, json.RejectUnknownMembers(false)); err != nil {
			k.t.Fatalf("the %s list has no records: %v", k.slug, err)
		}
		if records.Total != nil {
			return *records.Total
		}
		count += int64(len(records.Data))
		link = records.NextPageURL
	}

	return count
}

// lists asserts that the list, and the list searched for the record's title, leave it out.
func (k *tenantKit[M, U, T]) lists(record otherRecord) {
	k.t.Helper()
	for step, link := range map[string]string{
		"list":                        k.route("index"),
		"list searched for its title": k.route("index") + "?search=" + url.QueryEscape(record.title),
	} {
		if slices.Contains(k.keys(link, step), record.key) {
			k.t.Fatalf("under another tenant, the %s %s shows the record %s", k.slug, step, record.key)
		}
	}
}

// pages asserts that its View and edit pages are a 404.
func (k *tenantKit[M, U, T]) pages(record otherRecord) {
	k.t.Helper()
	if !k.hook.IsSimple() {
		k.expect(k.browser.Get(k.route("show", "record", record.key)), "View page", isNotFound)
		k.expect(k.browser.Get(k.route("edit", "record", record.key)), "edit page", isNotFound)
	}
}

// writes asserts that its update, a Precognition request of it, the Delete action and the Delete
// bulk action on it write nothing, and answer no success: a 404, or as the panel goes back from a
// write that it refuses.
func (k *tenantKit[M, U, T]) writes(record otherRecord) {
	k.t.Helper()
	index := k.route("index")
	refused := func(status int) bool { return status >= 300 && status < 500 }
	update := k.route("update", "record", record.key)
	k.expect(k.browser.From(index).WithoutRedirects().PatchJSON(update, record.forged), "update", refused)
	k.unchanged(record, "update")
	k.expect(k.browser.From(index).WithoutRedirects().WithHeader("Precognition", "true").PatchJSON(update, record.forged), "Precognition update", refused)
	k.unchanged(record, "Precognition update")
	deleted := k.browser.From(index).WithoutRedirects().PostJSON(k.route("actions", "record", record.key, "action", "delete"), map[string]any{})
	k.expect(deleted, "Delete action", refused)
	k.unchanged(record, "Delete action")
	bulk := k.browser.From(index).WithoutRedirects().PostJSON(k.route("bulk-actions", "action", "delete"), map[string]any{"keys": []string{record.key}, "input": map[string]any{}})
	k.expect(bulk, "Delete bulk action", func(status int) bool { return status < 500 })
	k.unchanged(record, "Delete bulk action")
}

// targets returns what reaches the resource's records besides its own pages.
func (k *tenantKit[M, U, T]) targets() testhook.IsolationTargets {
	k.t.Helper()
	targets, err := testhook.TenantIsolationTargets(k.client.Context(), k.panel, k.resource)
	if err != nil {
		k.t.Fatal(err)
	}

	return targets
}

// options asserts that the options of every relationship field and filter of the panel's
// resources that choose the resource's records leave it out.
func (k *tenantKit[M, U, T]) options(record otherRecord) {
	k.t.Helper()
	for _, path := range k.targets().Options {
		for _, query := range []string{"", "?search=" + url.QueryEscape(record.title)} {
			response := k.browser.GetJSON(k.base() + path + query)
			if response.Status != http.StatusOK {
				continue
			}
			var options []struct {
				Value any `json:"value"`
			}
			if err := json.Unmarshal([]byte(response.Body), &options); err != nil {
				continue
			}
			for _, option := range options {
				if value := fmt.Sprint(option.Value); value == record.key || value == record.primary {
					k.t.Fatalf("under another tenant, the options at %s offer the %s record %s", path, k.slug, record.key)
				}
			}
		}
	}
}

// relationManagers asserts that a create of each of the resource's relation managers under the
// record is a 404.
func (k *tenantKit[M, U, T]) relationManagers(record otherRecord) {
	k.t.Helper()
	for _, relation := range k.targets().Relations {
		created := k.browser.WithoutRedirects().PostJSON(k.route("relations.store", "record", record.key, "relation", relation), map[string]any{})
		k.expect(created, "relation manager "+relation+"'s create", isNotFound)
	}
}

// upload asserts that an upload to the resource's first file field for its edit page is refused.
func (k *tenantKit[M, U, T]) upload(record otherRecord) {
	k.t.Helper()
	field := k.targets().Upload
	if field == "" {
		return
	}
	response := k.browser.WithHeader("Accept", "application/json").
		Upload(k.url("uploads"), url.Values{"resource": {k.slug}, "field": {field}, "record": {record.key}}, webtest.FakeImage("file", "isolation.png", 16, 16))
	k.expect(response, "upload", func(status int) bool { return status >= 400 && status < 500 })
}

// export asserts that an export of its key alone exports no row.
func (k *tenantKit[M, U, T]) export(record otherRecord) {
	k.t.Helper()
	if !urls.Has(k.client.Context(), "halogen."+k.panel+"."+strings.ReplaceAll(k.slug, "/", ".")+".exports.store") {
		return
	}
	response := k.expect(Export(k.browser, k.route("index"), ExportChoice{Keys: []string{record.key}}), "export", func(status int) bool { return status < 500 })
	if response.Status != http.StatusOK {
		return
	}
	if rows := len(ReadCSV(k.t, []byte(response.Body))); rows > 1 {
		k.t.Fatalf("under another tenant, an export of the %s record %s exported %d rows", k.slug, record.key, rows-1)
	}
}

// globalSearch asserts that the global search finds no link to it.
func (k *tenantKit[M, U, T]) globalSearch(record otherRecord) {
	k.t.Helper()
	response := k.browser.Get(k.base() + "/global-search?search=" + url.QueryEscape(record.title))
	if response.Status != http.StatusOK {
		return
	}
	link := "/" + k.slug + "/" + url.PathEscape(record.key)
	for _, group := range response.JSON[[]halogen.GlobalSearchGroup]() {
		for _, result := range group.Results {
			if strings.HasSuffix(result.URL, link) || strings.Contains(result.URL, link+"/") {
				k.t.Fatalf("under another tenant, the global search finds the %s record %s", k.slug, record.key)
			}
		}
	}
}

// isOK reports whether status is a 200.
func isOK(status int) bool { return status == http.StatusOK }

// isNotFound reports whether status is a 404.
func isNotFound(status int) bool { return status == http.StatusNotFound }

// describe returns response's status, with where it redirects to.
func describe(response *webtest.Response) string {
	if location := response.Header.Get("Location"); location != "" {
		return fmt.Sprintf("%d to %s", response.Status, location)
	}

	return fmt.Sprint(response.Status)
}

// InTenant returns ctx inside panel under tenant, a pointer to a record of
// the panel's tenants, as the panel's InTenant does, for a test of code that
// no request runs, such as a resource's ScopedQuery or URLs:
//
//	ctx := halogentest.InTenant(t, client.Context(), admin, &forge)
func InTenant[U auth.Authenticatable](t testing.TB, ctx context.Context, panel *halogen.Panel[U], tenant any) context.Context {
	t.Helper()
	scoped, err := panel.InTenant(ctx, tenant)
	if err != nil {
		t.Fatal(err)
	}

	return scoped
}
