// Package releases runs the cases of a model with a column named version,
// conformance/http/releases, against Go Shop with a panel of its own beside
// Shop's.
package releases

import (
	"context"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	dbschema "go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/halogentest/conformance"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// Read where they live.
var cases = filepath.Join("..", "..", "..", "..", "..", "conformance", "http")

type release struct {
	ID          int64  `json:"id"`
	Name        string `json:"name"`
	Version     string `json:"version"`
	LockVersion int64  `json:"lock_version"`
}

func createReleasesTable(ctx context.Context) error {
	return dbschema.Create(ctx, "releases", func(table *dbschema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("version")
		table.BigInteger("lock_version").Default(0)
	})
}

type tagInput struct {
	Version string `json:"version"`
}

type tag struct{}

func (tag) Definition(d *action.Definition[release, tagInput]) *action.Definition[release, tagInput] {
	return d.RequiresVersion().
		Schema(func(in *tagInput) []form.Component {
			return []form.Component{form.NewTextInput(&in.Version).Required()}
		}).
		FillFunc(func(_ context.Context, r *release) (tagInput, error) { return tagInput{r.Version}, nil })
}

func (tag) Authorize(context.Context, *models.User, *release) error { return nil }

func (tag) Handle(ctx context.Context, r *release, _ *models.User, input tagInput) (*action.Result, error) {
	return nil, model.Update(ctx, r, db.Values{"version": input.Version, "lock_version": r.LockVersion + 1})
}

func releases() *halogen.Resource[release, models.User] {
	anyone := func(*release) auth.Ability[models.User] { return policies.ViewPanel() }

	return halogen.For[models.User]().NewResource[release]().
		Policy(halogen.Policy[release, models.User]{ViewAny: policies.ViewPanel, View: anyone, Create: policies.ViewPanel, Update: anyone, Delete: anyone}).
		RecordTitleAttribute(func(r *release) *string { return &r.Name }).
		Version(func(r *release) *int64 { return &r.LockVersion }).
		Form(func(r *release) *form.Form {
			return form.New(form.NewTextInput(&r.Name).Required(), form.NewTextInput(&r.Version).Required())
		}).
		Infolist(func(r *release) *entries.Infolist { return entries.New(entries.NewTextEntry(&r.Version)) }).
		Table(func(r *release) *table.Table {
			return table.New(table.NewTextColumn(&r.Name), table.NewTextColumn(&r.Version))
		}).
		EditHeaderActions(action.NewRecordAction(tag{})).
		API(func(*release) *api.Access { return api.NewReadAccess() })
}

type latest struct {
	Version string `json:"version"`
}

func latestPage() *halogen.Page[latest, models.User] {
	first := func(ctx context.Context) (release, error) {
		return model.Query[release]().LockForUpdate().OrderBy("id").First(ctx)
	}

	return halogen.NewPage[latest]("Latest", policies.ViewPanel).
		Form(func(l *latest) *form.Form { return form.New(form.NewTextInput(&l.Version).Required()) }).
		MountFunc(func(ctx context.Context, _ *models.User) (*latest, error) {
			r, err := first(ctx)
			return &latest{r.Version}, err
		}).
		VersionFunc(func(ctx context.Context, _ *models.User) (string, error) {
			r, err := first(ctx)
			return strconv.FormatInt(r.LockVersion, 10), err
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, input latest) (*halogen.Notification, error) {
			r, err := first(ctx)
			if err != nil {
				return nil, err
			}
			return nil, model.Update(ctx, &r, db.Values{"version": input.Version, "lock_version": r.LockVersion + 1})
		})
}

func newClient(t *testing.T, env map[string]string) *laraveltest.Client {
	t.Helper()
	panel := halogen.NewPanel("releases", policies.ViewPanel).Renderer(react.New()).
		Resources(releases()).Pages(latestPage()).AccessTokens(admin.AccessTokens).API(api.New())
	client := tests.New(t, laraveltest.Env(env), laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Migrations = append(options.Migrations, db.Migration{Name: "2027_01_01_000001_create_releases_table", Run: createReleasesTable})
		options.Packages = append(options.Packages, panel)
	}))
	if err := model.Create(client.Context(), &release{Name: "Halogen", Version: "1.0"}); err != nil {
		t.Fatal(err)
	}

	return client
}

func TestShopPassesTheReleasesCases(t *testing.T) {
	all := conformance.ReadHTTPCases(t, cases)
	named := slices.DeleteFunc(all.Names(), func(name string) bool { return !strings.HasPrefix(name, "releases/") })
	all.RunEach(t, named, nil, func(t *testing.T, env map[string]string) (*laraveltest.Client, conformance.ActAs) {
		client := newClient(t, env)
		return client, conformance.ActAsFirst[models.User](t, client.Context(), "role")
	})
}

func TestTheAPIShowsAColumnNamedVersion(t *testing.T) {
	client := newClient(t, nil)
	admin := client.Create(factories.User)
	halogentest.NewAPI(t, client, "releases", "/releases/api", &admin).Scopes(ai.ScopeRead).
		Get("releases", 1).AssertOK().AssertJSONPath("version", "1.0").AssertJSONMissingPath("$version")
}
