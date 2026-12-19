package halogen

import (
	"context"
	"errors"
	"fmt"
	"net/http"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/laraveltest"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/internal/bind"
)

func TestARunsFilesSitUnderThePanelAndTheTenantItStartedIn(t *testing.T) {
	forge := origin{Panel: "admin", Tenant: "forge", TenantKey: "1", Resource: "subscribers", Owner: "7"}
	for name, other := range map[string]origin{
		"another panel":    {Panel: "write", Tenant: "forge", TenantKey: "1", Resource: "subscribers", Owner: "7"},
		"another tenant":   {Panel: "admin", Tenant: "anvil", TenantKey: "2", Resource: "subscribers", Owner: "7"},
		"another resource": {Panel: "admin", Tenant: "forge", TenantKey: "1", Resource: "posts", Owner: "7"},
		"another user":     {Panel: "admin", Tenant: "forge", TenantKey: "1", Resource: "subscribers", Owner: "8"},
	} {
		if forge.directory() == other.directory() {
			t.Errorf("a run in %s keeps its files in %s too", name, forge.directory())
		}
	}
	// A tenant whose segment changed since keeps its files.
	renamed := forge
	renamed.Tenant = "the-forge"
	if forge.directory() != renamed.directory() {
		t.Errorf("a renamed tenant's files moved from %s to %s", forge.directory(), renamed.directory())
	}
}

func TestAPanelsPruneKeepsTheFilesOfAnotherPanelOnTheSameDisk(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{}, laraveltest.FakeDisk("local"))
	ctx := client.Context()
	disk := client.Disk("local")
	allow := func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } }
	daily := NewPanel("admin", allow).FilesDisk("local").ExportsRetention(24 * time.Hour)
	weekly := NewPanel("admin-archive", allow).FilesDisk("local")
	write := func(panel string) string {
		at := origin{Panel: panel, Tenant: "forge", TenantKey: "1", Resource: "subscribers", Owner: "7"}
		path := at.directory() + "/01KCB4Q4ZQ0000000000000000.csv"
		if err := disk.Put(ctx, path, []byte("email")); err != nil {
			t.Fatal(err)
		}
		return path
	}
	daysOld, archived := write("admin"), write("admin-archive")
	prune := func() {
		for _, panel := range []*panel{daily.engine, weekly.engine} {
			if _, err := panel.Prune(ctx); err != nil {
				t.Fatal(err)
			}
		}
	}

	client.Travel(2 * 24 * time.Hour)
	prune()
	disk.AssertMissing(daysOld).AssertExists(archived)

	client.Travel(6 * 24 * time.Hour)
	prune()
	disk.AssertMissing(archived)
}

func TestOfVisitsToAOneTimeLinkAtTheSameTimeOneGoesOn(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	ctx := client.Context()
	key := downloadKey("token")
	if err := cache.Put(ctx, key, pendingDownload{Owner: "7"}, time.Minute); err != nil {
		t.Fatal(err)
	}

	var claimed, refused atomic.Int32
	var visits sync.WaitGroup
	for range 8 {
		visits.Go(func() {
			err := claimOnce(ctx, key, time.Minute)
			switch {
			case err == nil:
				claimed.Add(1)
			case web.StatusOf(err) == http.StatusNotFound:
				refused.Add(1)
			default:
				t.Error(err)
			}
		})
	}
	visits.Wait()
	if claimed.Load() != 1 || refused.Load() != 7 {
		t.Errorf("%d visits claimed the link and %d were refused", claimed.Load(), refused.Load())
	}
	if _, ok, err := cache.Get[pendingDownload](ctx, key); err != nil || ok {
		t.Errorf("the claimed link's entry stays: %v", err)
	}
}

func TestAnImportColumnReadsItsFieldsCatalogLabelInEachRequest(t *testing.T) {
	type reader struct {
		ID    int64  `json:"id"`
		Name  string `json:"name"`
		Email string `json:"email"`
	}
	catalog := i18n.NewCatalog("forge", "name").
		Messages("en", []byte(`{"name": "Full name"}`)).
		Messages("vi", []byte(`{"name": "Họ và tên"}`))
	probe, p := bind.NewProbe[reader]()
	bound, err := form.New(
		form.NewTextInput(&p.Name).Label(catalog.Label("name")),
		form.NewTextInput(&p.Email),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	readers := For[storyUser]().NewResource[reader]().Import(func(r *reader) *imports.Importer {
		return imports.New(imports.NewColumn(&r.Name), imports.NewColumn(&r.Email))
	})
	if problems := readers.engine.bootTransfers(probe, bound); len(problems) > 0 {
		t.Fatal(problems)
	}
	for locale, want := range map[string]string{"en": "Full name", "vi": "Họ và tên"} {
		ctx := i18n.WithLocale(context.Background(), locale)
		if got := readers.engine.resolved.imports.Columns[0].Label.Message(ctx); got != want {
			t.Errorf("the name's column in %s is %q", locale, got)
		}
		if got := readers.engine.resolved.imports.Columns[1].Label.Message(ctx); got != "Email" {
			t.Errorf("the email's column in %s is %q", locale, got)
		}
	}
}

// A talk's topics are a plugin's, in rows of its own.
type talk struct {
	ID     int64    `json:"id"`
	Title  string   `json:"title"`
	Topics []string `json:"topics" db:"-"`
}

type talkTopics struct{}

func (talkTopics) Load(_ context.Context, records []*talk) ([][]string, error) {
	return make([][]string, len(records)), nil
}

func (talkTopics) Save(context.Context, *talk, []string, *form.Save) (*form.Change, error) {
	return nil, nil
}

// importedTopics reads a cell's topics.
type importedTopics struct{ talkTopics }

func (importedTopics) Import(_ context.Context, cell string) ([]string, error) {
	return strings.Split(cell, ", "), nil
}

func TestAnImportColumnOfARelatedValueNeedsAValueThatReadsItsCell(t *testing.T) {
	withTopics := func(topics form.RelatedValue[talk, []string]) (*resource, []error) {
		probe, p := bind.NewProbe[talk]()
		bound, err := form.New(
			form.NewTextInput(&p.Title),
			form.NewRelatedCustomField[talk](&p.Topics, "TopicsInput", topics).Label("Subjects"),
		).BindForm(probe)
		if err != nil {
			t.Fatal(err)
		}
		talks := For[storyUser]().NewResource[talk]().Import(func(p *talk) *imports.Importer {
			return imports.New(imports.NewColumn(&p.Title), imports.NewColumn(&p.Topics))
		})
		return talks.engine, talks.engine.bootTransfers(probe, bound)
	}

	_, problems := withTopics(talkTopics{})
	want := "its import writes topics, a related value that a plugin keeps in rows of its own and reads from no file's text: leave the column out of the import"
	if err := errors.Join(problems...); err == nil || err.Error() != want {
		t.Errorf("an import of topics that no cell gives boots with %v", err)
	}

	talks, problems := withTopics(importedTopics{})
	if len(problems) > 0 {
		t.Fatal(problems)
	}
	if got := talks.resolved.imports.Columns[1].Label.Message(context.Background()); got != "Subjects" {
		t.Errorf("the topics' column is %q, not its field's label", got)
	}
}

// A failed row is read later, so what it tells doesn't change with APP_DEBUG.
func TestAFailedRowTellsTheUserWhatItsErrorsAuthorWroteForThem(t *testing.T) {
	soldOut := fmt.Errorf("reserving stock for order 42: %w", web.Errorf(http.StatusConflict, "Sold out"))
	locked := errors.New("the stock_levels table is locked")
	for _, debug := range []string{"false", "true"} {
		client := laraveltest.New(t, laravel.Options{}, laraveltest.Env(map[string]string{"APP_DEBUG": debug}))
		panel := NewPanel("admin", func() auth.Ability[storyUser] { return func(context.Context, *storyUser) error { return nil } })
		if problems := panel.engine.languages.boot(); len(problems) > 0 {
			t.Fatal(problems)
		}
		req := submit(http.MethodPost, "{}").WithContext(client.Context())
		resource := For[storyUser]().NewResource[story]().engine
		if reason, ok := resource.rowReason(req, panel.engine, soldOut); !ok || reason != "Sold out" {
			t.Errorf("with APP_DEBUG=%s, a conflict's row tells %q", debug, reason)
		}
		if reason, ok := resource.rowReason(req, panel.engine, locked); ok || strings.Contains(reason, "stock_levels") {
			t.Errorf("with APP_DEBUG=%s, a server error's row tells %q", debug, reason)
		}
	}
}
