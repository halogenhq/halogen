package health_test

import (
	"cmp"
	"context"
	"errors"
	"os"
	"strconv"
	"strings"
	"testing"

	spatie "github.com/spatie/laravel-health-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	health "github.com/halogenhq/halogen-health/go"
)

// user is the tests' user, whom the panel lets in and whose first one sees
// the application's health.
type user struct{ ID int64 }

func (u user) AuthIdentifier() string   { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string       { return "" }
func (user) AuthRememberToken() string  { return "" }
func (u user) CanViewHealth() bool      { return u.ID == 1 }
func (u user) CanRunHealthChecks() bool { return u.ID == 1 }

var (
	admin = user{ID: 1}
	staff = user{ID: 2}
)

// everyone lets every user into the panel.
func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

// finds is a check that always finds the same.
func finds(result spatie.Result) spatie.Check {
	return spatie.CheckFunc(func(context.Context) (spatie.Result, error) { return result, nil })
}

func checks(config *spatie.Config) {
	config.NotificationsEnabled = false
	database := spatie.Register("database", finds(spatie.Result{Status: spatie.OK, ShortSummary: "3 ms"}))
	database.Label = "Database"
	disk := spatie.Register("disk", finds(spatie.Result{
		Status:              spatie.Warning,
		ShortSummary:        "82%",
		NotificationMessage: "The disk is almost full (82% used).",
	}))
	disk.Label = "Disk space"
	config.Checks = []spatie.Registration{database, disk}
}

func panel(plugin *health.Plugin[user]) *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin)
}

// newApp returns an application with the panel and a home dashboard, on
// SQLite in memory or on the database that DATABASE_URL names, with the
// plugin's table.
func newApp(t testing.TB) *laraveltest.Client {
	t.Helper()

	return newAppOf(t, panel(health.New[user](checks)))
}

func newAppOf(t testing.TB, panel *halogen.Panel[user]) *laraveltest.Client {
	t.Helper()

	return laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: []laravel.Package{panel.Dashboards(halogen.For[user]().NewDashboard[struct{}](""))},
	},
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	)
}

func TestThePluginConforms(t *testing.T) {
	schemas := os.DirFS(t.TempDir())
	halogentest.AssertPluginConforms(t, panel(health.New[user]()), "health", schemas)
	halogentest.AssertPluginConforms(t, panel(health.New[user](checks).NavigationGroup("Administration")), "health", schemas)
}

func TestThePageIsEmptyBeforeTheFirstRun(t *testing.T) {
	page := newApp(t).ActingAs(&admin).Get("/admin/health").AssertOK()

	halogentest.AssertPageActionVisible(t, page, "run-health-checks")
	if cards := halogentest.StatsOverviewData[health.HealthChecks[user]](t, page); len(cards.Stats) != 0 {
		t.Errorf("the page has the cards %+v before any run", cards.Stats)
	}
}

func TestRunningTheChecksShowsTheirResultsAndKeepsTheRun(t *testing.T) {
	runsTheChecks(t, newApp(t))
}

// A check whose query fails, which on PostgreSQL would fail every query after
// it in the panel's transaction.
func TestTheChecksRunOnAPanelWithTransactions(t *testing.T) {
	failing := func(config *spatie.Config) {
		checks(config)
		lost := spatie.Register("lost", spatie.CheckFunc(func(ctx context.Context) (spatie.Result, error) {
			if _, err := db.Table("a_table_that_is_gone").Count(ctx); err == nil {
				return spatie.Result{}, errors.New("the table is there")
			}

			return spatie.Result{Status: spatie.OK, ShortSummary: "gone"}, nil
		}))
		lost.Label = "Lost table"
		config.Checks = append([]spatie.Registration{lost}, config.Checks...)
	}
	client := newAppOf(t, panel(health.New[user](failing)).DatabaseTransactions())
	ran := halogentest.CallResourceAction(client.ActingAs(&admin).From("/admin/health").Client, "/admin/health", "run-health-checks", nil)
	halogentest.AssertNotified(t, ran, schema.StatusWarning, "1 check needs attention.")
	client.ActingAs(&admin).Get("/admin/health").AssertOK().AssertProp("table.records.total", 1)
}

func runsTheChecks(t *testing.T, client *laraveltest.Client) {
	t.Helper()
	ran := halogentest.CallResourceAction(client.ActingAs(&admin).From("/admin/health").Client, "/admin/health", "run-health-checks", nil)
	halogentest.AssertNotified(t, ran, schema.StatusWarning, "1 check needs attention.")

	page := client.ActingAs(&admin).Get("/admin/health").AssertOK()
	cards := halogentest.StatsOverviewData[health.HealthChecks[user]](t, page).Stats
	if len(cards) != 2 || cards[0].Label != "Database" || string(cards[0].Value) != `"3 ms"` ||
		cards[1].Label != "Disk space" || string(cards[1].Value) != `"82%"` || cards[1].Color != schema.ColorWarning {
		t.Errorf("the cards are %+v", cards)
	}

	home := client.ActingAs(&admin).Get("/admin").AssertOK()
	summary := halogentest.StatsOverviewData[health.HealthSummary[user]](t, home).Stats
	if len(summary) != 1 || summary[0].Label != "Checks that need attention" || string(summary[0].Value) != "1" ||
		summary[0].URL == nil || !strings.HasSuffix(*summary[0].URL, "/admin/health") {
		t.Errorf("the summary is %+v", summary)
	}
}

func TestTheHistoryReadsTheRunsNewestFirst(t *testing.T) {
	ctx := newApp(t).Context()
	for range 3 {
		if _, err := spatie.From(ctx).Run(ctx, spatie.RunOptions{}); err != nil {
			t.Fatal(err)
		}
	}

	page, err := health.HealthRuns[user]{}.Records(ctx, halogen.SourceQuery{Page: 1, PerPage: 2}, &admin)
	if err != nil {
		t.Fatal(err)
	}
	if page.Total == nil || *page.Total != 3 || len(page.Rows) != 2 || page.Rows[0].ID < page.Rows[1].ID {
		t.Fatalf("the page is %+v", page)
	}
	if run := page.Rows[0]; run.Status != health.RunStatusWarning || run.Problems == nil || *run.Problems != "Disk space" {
		t.Errorf("the run is %+v", run)
	}
}

func TestAUserWhoCantSeeTheResultsGetsNoneOfThem(t *testing.T) {
	client := newApp(t)
	client.ActingAs(&staff).Get("/admin/health").AssertForbidden()
	halogentest.CallResourceAction(client.ActingAs(&staff).Client, "/admin/health", "run-health-checks", nil).AssertForbidden()
	halogentest.AssertWidgetHidden[health.HealthSummary[user]](t, client.ActingAs(&staff).Get("/admin").AssertOK())
}
