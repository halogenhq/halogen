package health_test

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"os"
	"slices"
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
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	health "github.com/halogenhq/halogen-health/go"
)

// member is someone whom the panel lets in, and whom the application lets
// see the results and run the checks, or not.
type member struct {
	ID   int64
	Sees bool
	Runs bool
}

func (m member) AuthIdentifier() string   { return strconv.FormatInt(m.ID, 10) }
func (member) AuthPassword() string       { return "" }
func (member) AuthRememberToken() string  { return "" }
func (m member) CanViewHealth() bool      { return m.Sees }
func (m member) CanRunHealthChecks() bool { return m.Runs }

var (
	admin  = member{ID: 1, Sees: true, Runs: true}
	viewer = member{ID: 2, Sees: true}
	staff  = member{ID: 3}
)

// everyone lets every member into the panel.
func everyone() auth.Ability[member] {
	return func(context.Context, *member) error { return nil }
}

// finds is a check that always finds the same.
func finds(result spatie.Result) spatie.Check {
	return spatie.CheckFunc(func(context.Context) (spatie.Result, error) { return result, nil })
}

func checks(config *spatie.Config) {
	config.NotificationsEnabled = false
	database := spatie.Register("database", finds(spatie.Result{Status: spatie.OK, ShortSummary: "3 ms"}))
	database.Label = "Database"
	// A check that measures nothing, whose card says its status in words.
	connection := spatie.Register("connection", finds(spatie.Result{Status: spatie.OK}))
	connection.Label = "Connection"
	disk := spatie.Register("disk", finds(spatie.Result{
		Status:              spatie.Warning,
		ShortSummary:        "82%",
		NotificationMessage: "The disk is almost full (82% used).",
	}))
	disk.Label = "Disk space"
	config.Checks = []spatie.Registration{database, connection, disk}
}

// refuses is a store that refuses every run, as a full disk or a lost
// connection would.
type refuses struct{}

var errRefused = errors.New("the store refuses the run")

func (refuses) Save(context.Context, spatie.Snapshot) error { return errRefused }

func (refuses) Latest(context.Context) (*spatie.Snapshot, error) { return nil, nil }

func panel(plugin *health.Plugin[member]) *halogen.Panel[member] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin)
}

// newApp returns an application with the panel and a home dashboard, on
// SQLite in memory or on the database that DATABASE_URL names, with the
// plugin's table.
func newApp(t testing.TB) *laraveltest.Client {
	t.Helper()

	return newAppOf(t, panel(health.New[member](checks)))
}

func newAppOf(t testing.TB, panel *halogen.Panel[member]) *laraveltest.Client {
	t.Helper()

	return laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: []laravel.Package{panel.Dashboards(halogen.For[member]().NewDashboard[struct{}](""))},
	},
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	)
}

func runChecks(client *laraveltest.Client, as *member) *webtest.Response {
	return halogentest.CallResourceAction(client.ActingAs(as).From("/admin/health").Client, "/admin/health", "run-health-checks", nil)
}

func assertRuns(t *testing.T, client *laraveltest.Client, want int) {
	t.Helper()
	client.AssertDatabaseCount(spatie.HistoryItem{}.TableName(), want)
}

func TestThePluginConforms(t *testing.T) {
	schemas := os.DirFS(t.TempDir())
	halogentest.AssertPluginConforms(t, halogen.NewPanel("admin", func() auth.Ability[health.CheckUser] {
		return func(context.Context, *health.CheckUser) error { return nil }
	}).Renderer(react.New()).Plugins(health.New[health.CheckUser]()), "health", schemas)
	halogentest.AssertPluginConforms(t, panel(health.New[member](checks).NavigationGroup("Administration")), "health", schemas)
}

// The names that a roles plugin grants, the same in the Rust edition's test,
// with what a user who sees the results and can't run the checks gets of each.
func TestThePanelListsThePluginsChecksByName(t *testing.T) {
	plugged := panel(health.New[member](checks))
	ctx := newAppOf(t, plugged).Context()
	type listed struct {
		subject    halogen.AbilitySubject
		slug, name string
		allowed    bool
	}
	var got []listed
	for _, ability := range plugged.Abilities(ctx) {
		allowed, err := plugged.Allows(ctx, &viewer, ability)
		if err != nil || allowed == nil {
			t.Fatalf("%s answers %v, %v", ability.Name, allowed, err)
		}
		got = append(got, listed{ability.Subject, ability.Slug, ability.Name, *allowed})
	}
	want := []listed{
		{halogen.AbilitySubjectPanel, "", "HealthPolicy::view", true},
		{halogen.AbilitySubjectPage, "health", "HealthPolicy::view", true},
		{halogen.AbilitySubjectPage, "health", "RunHealthChecks::authorize", false},
	}
	if !slices.Equal(got, want) {
		t.Errorf("the panel lists %+v, want %+v", got, want)
	}
}

func TestThePageIsEmptyBeforeTheFirstRun(t *testing.T) {
	page := newApp(t).ActingAs(&admin).Get("/admin/health").AssertOK()

	halogentest.AssertPageActionVisible(t, page, "run-health-checks")
	if cards := halogentest.StatsOverviewData[health.HealthChecks[member]](t, page); len(cards.Stats) != 0 {
		t.Errorf("the page has the cards %+v before any run", cards.Stats)
	}
	page.ReloadOnly("navigationBadges").AssertProp("navigationBadges", map[string]any{})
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
	client := newAppOf(t, panel(health.New[member](failing)).DatabaseTransactions())
	halogentest.AssertNotified(t, runChecks(client, &admin), schema.StatusWarning, "1 check needs attention.")
	client.ActingAs(&admin).Get("/admin/health").AssertOK().AssertProp("table.records.total", 1)
}

func runsTheChecks(t *testing.T, client *laraveltest.Client) {
	t.Helper()
	halogentest.AssertNotified(t, runChecks(client, &admin), schema.StatusWarning, "1 check needs attention.")

	page := client.ActingAs(&admin).Get("/admin/health").AssertOK()
	cards := halogentest.StatsOverviewData[health.HealthChecks[member]](t, page).Stats
	if len(cards) != 3 || cards[0].Label != "Database" || string(cards[0].Value) != `"3 ms"` ||
		cards[1].Label != "Connection" || string(cards[1].Value) != `"Healthy"` ||
		cards[2].Label != "Disk space" || string(cards[2].Value) != `"82%"` || cards[2].Color != schema.ColorWarning {
		t.Errorf("the cards are %+v", cards)
	}
	page.AssertProp("table.records.total", 1).
		AssertProp("table.records.data.0.status", "warning").
		AssertProp("table.records.data.0.problems", "Disk space")
	page.ReloadOnly("navigationBadges").
		AssertProp("navigationBadges./admin/health", map[string]any{"label": "1", "color": "danger"})

	home := client.ActingAs(&admin).Get("/admin").AssertOK()
	summary := halogentest.StatsOverviewData[health.HealthSummary[member]](t, home).Stats
	if len(summary) != 1 || summary[0].Label != "Checks that need attention" || string(summary[0].Value) != "1" ||
		summary[0].URL == nil || !strings.HasSuffix(*summary[0].URL, "/admin/health") {
		t.Errorf("the summary is %+v", summary)
	}
}

// A check that keeps laravel-health's name and label reads in the panel's
// locale, and one that the application labels keeps its label.
func TestABuiltInCheckReadsInThePanelsLocaleAndOneThatTheApplicationLabelsKeepsItsLabel(t *testing.T) {
	inVietnamese := func(config *spatie.Config) {
		config.NotificationsEnabled = false
		database := spatie.Register("Database", finds(spatie.Result{Status: spatie.OK}))
		database.Label = "Primary database"
		config.Checks = []spatie.Registration{
			spatie.Register("UsedDiskSpace", finds(spatie.Result{Status: spatie.Warning, ShortSummary: "82%"})),
			database,
		}
	}
	client := newAppOf(t, panel(health.New[member](inVietnamese)).Translations("vi", []byte("{}")).Locale("vi"))
	halogentest.AssertNotified(t, runChecks(client, &admin), schema.StatusWarning, "1 kiểm tra cần chú ý.")

	page := client.ActingAs(&admin).Get("/admin/health").AssertOK()
	cards := halogentest.StatsOverviewData[health.HealthChecks[member]](t, page).Stats
	if len(cards) != 2 || cards[0].Label != "Dung lượng đĩa đã dùng" || cards[1].Label != "Primary database" {
		t.Errorf("the cards are %+v", cards)
	}
	page.AssertProp("table.resource.table.heading", "Các lần chạy").
		AssertProp("table.records.data.0.problems", "Dung lượng đĩa đã dùng")
}

var errGone = errors.New("the store is gone")

// What laravel-health's own checks find reads in the panel's locale, with the
// numbers that they measured, and a check of the application's own keeps its
// words.
func TestWhatTheBuiltInChecksFindReadsInThePanelsLocaleWithItsNumbers(t *testing.T) {
	findings := func(config *spatie.Config) {
		config.NotificationsEnabled = false
		config.Checks = []spatie.Registration{
			spatie.Register("Database", finds(spatie.Result{Status: spatie.Failed, NotificationMessage: "Could not connect to the database."})),
			spatie.Register("DatabaseConnectionCount", spatie.ThresholdCheck{
				Measure:   func(context.Context) (float64, error) { return 60, nil },
				FailAbove: 50,
				Unit:      " connections",
			}),
			spatie.Register("UsedDiskSpace", spatie.UsedDiskSpaceCheck{
				Usage: func(context.Context, string) (float64, error) { return 82, nil },
			}),
			spatie.Register("Cache", spatie.CheckFunc(func(context.Context) (spatie.Result, error) { return spatie.Result{}, errGone })),
			spatie.Register("SearchIndex", finds(spatie.Result{
				Status:              spatie.Failed,
				ShortSummary:        "Stale",
				NotificationMessage: "The search index is stale.",
			})),
		}
	}
	client := newAppOf(t, panel(health.New[member](findings)).Translations("vi", []byte("{}")).Locale("vi"))
	runChecks(client, &admin).AssertOK()
	client.AssertReported(errGone)

	type card struct{ label, value, description string }
	var got []card
	for _, stat := range halogentest.StatsOverviewData[health.HealthChecks[member]](t, client.ActingAs(&admin).Get("/admin/health").AssertOK()).Stats {
		shown := card{label: stat.Label}
		if err := json.Unmarshal(stat.Value, &shown.value); err != nil {
			t.Fatal(err)
		}
		if stat.Description != nil {
			shown.description = *stat.Description
		}
		got = append(got, shown)
	}
	want := []card{
		{"Cơ sở dữ liệu", "Đang lỗi", "Không kết nối được với cơ sở dữ liệu."},
		{"Kết nối cơ sở dữ liệu", "60 kết nối", "Có quá nhiều kết nối cơ sở dữ liệu (60)."},
		{"Dung lượng đĩa đã dùng", "82%", "Đĩa sắp đầy (đã dùng 82%)."},
		{"Bộ nhớ đệm", "Chưa chạy xong", "Nhật ký có ghi lỗi."},
		{"SearchIndex", "Stale", "The search index is stale."},
	}
	if !slices.Equal(got, want) {
		t.Errorf("the cards are\n%+v\nwant\n%+v", got, want)
	}
}

func TestTheHistoryListsTheRunsNewestFirstAPageAtATime(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	for range 11 {
		if _, err := spatie.From(ctx).Run(ctx, spatie.RunOptions{}); err != nil {
			t.Fatal(err)
		}
	}
	type run struct {
		ID int64 `json:"id"`
	}
	ids := func(rows []run) []int64 {
		found := make([]int64, len(rows))
		for i, row := range rows {
			found[i] = row.ID
		}

		return found
	}

	first := client.ActingAs(&admin).Get("/admin/health").AssertOK().AssertProp("table.records.total", 11)
	newest := ids(first.Prop[[]run]("table.records.data"))
	if len(newest) != 10 || !slices.IsSortedFunc(newest, func(a, b int64) int { return cmp.Compare(b, a) }) {
		t.Fatalf("the first page has the runs %v", newest)
	}
	oldest := ids(client.ActingAs(&admin).Get("/admin/health?table%5Bpage%5D=2").AssertOK().Prop[[]run]("table.records.data"))
	if len(oldest) != 1 || oldest[0] >= newest[9] {
		t.Errorf("the second page has the runs %v after %v", oldest, newest)
	}
}

func TestAUserRunsTheChecksFiveTimesAMinute(t *testing.T) {
	client := newApp(t)
	client.Freeze()
	for range 5 {
		runChecks(client, &admin).AssertOK()
	}
	runChecks(client, &admin).AssertTooManyRequests().AssertHeaderPresent("Retry-After")
	assertRuns(t, client, 5)
}

func TestARunWhileTheChecksArePausedSaysSo(t *testing.T) {
	client := newApp(t)
	client.Command("health:pause").AssertSuccessful()
	halogentest.AssertNotified(t, runChecks(client, &admin), schema.StatusWarning, "The checks are paused.")
	assertRuns(t, client, 0)
}

func TestARunThatFailsIsReportedAndSaysSo(t *testing.T) {
	client := newAppOf(t, panel(health.New[member](checks, func(config *spatie.Config) {
		config.Stores = append(config.Stores, refuses{})
	})))
	halogentest.AssertNotified(t, runChecks(client, &admin), schema.StatusDanger, "The checks didn't finish.")
	client.AssertReported(errRefused)
}

func TestAUserWhoSeesTheResultsAndCantRunTheChecks(t *testing.T) {
	client := newApp(t)
	page := client.ActingAs(&viewer).Get("/admin/health").AssertOK()
	halogentest.AssertPageActionHidden(t, page, "run-health-checks")
	runChecks(client, &viewer).AssertForbidden()
	assertRuns(t, client, 0)
}

func TestAUserWhoCantSeeTheResultsGetsNoneOfThem(t *testing.T) {
	client := newApp(t)
	client.ActingAs(&staff).Get("/admin/health").AssertForbidden()
	runChecks(client, &staff).AssertForbidden()
	halogentest.AssertWidgetHidden[health.HealthSummary[member]](t, client.ActingAs(&staff).Get("/admin").AssertOK())
	assertRuns(t, client, 0)
}
