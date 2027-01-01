package audience

import (
	"context"
	"encoding/json/v2"
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	demowidgets "demo/admin/widgets"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

func TestTheSubscribersListShowsTheAudiencesGrowthAndItsStatuses(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.As(t, client, models.RoleModerator)
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	list := moderator.Get("/admin/forge/subscribers").AssertOK().
		AssertProp("headerWidgets.0.name", "audience-growth").
		AssertProp("headerWidgets.0.component", "ChartWidget").
		AssertProp("headerWidgets.0.heading", "Tăng trưởng độc giả").
		AssertProp("headerWidgets.1.name", "subscribers-by-status").
		AssertProp("headerWidgets.2.name", "sign-ups").
		AssertPropMissing("widget:subscribers-by-status")
	if growth := halogentest.ChartData[demowidgets.AudienceGrowth](t, list); growth.Type != schema.ChartTypeArea || len(growth.Labels) != 12 {
		t.Errorf("the growth is a %s of %d months", growth.Type, len(growth.Labels))
	}
	statuses := halogentest.ChartData[demowidgets.SubscribersByStatus](t, list)
	if statuses.Type != schema.ChartTypePie || !slices.Equal(statuses.Labels, []string{"Đang chờ", "Đã đăng ký", "Đã hủy đăng ký", "Bị trả về"}) {
		t.Errorf("the statuses are a %s of %v", statuses.Type, statuses.Labels)
	}
	for i, status := range []models.SubscriberStatus{models.SubscriberStatusPending, models.SubscriberStatusSubscribed, models.SubscriberStatusUnsubscribed, models.SubscriberStatusBounced} {
		readers, err := model.Query[models.Subscriber]().WhereEq("publication_id", forge.ID).WhereEq("status", status).Count(ctx)
		if err != nil {
			t.Fatal(err)
		}
		if got := statuses.Datasets[0].Data[i]; got != float64(readers) {
			t.Errorf("the chart counts %v %s readers, not %d", got, status, readers)
		}
	}
}

func statValue(t *testing.T, stat schema.Stat) float64 {
	t.Helper()
	var value float64
	if err := json.Unmarshal(stat.Value, &value); err != nil {
		t.Fatalf("the stat %s is %s: %v", stat.Label, stat.Value, err)
	}

	return value
}

// The new subscribers cover the range that a moderator picks: the readers
// added at fixed moments count in the ranges that hold them, over the seed's.
func TestTheNewSubscribersCoverTheRangeThatAModeratorPicks(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	publication := tests.Forge(t, ctx)
	moderator := tests.As(t, client, models.RoleModerator)
	client.TravelTo(time.Date(2026, time.December, 21, 10, 30, 0, 0, time.UTC))
	newSubscribers := func(picked string) schema.Stat {
		t.Helper()
		stat := halogentest.StatsOverviewData[demowidgets.SignUps](t, moderator.Get("/admin/forge/subscribers?sign-ups[range]="+picked).AssertOK()).Stats[0]
		if want := []schema.StatRange{"7d", "30d", "90d", "mtd", "qtd"}; !slices.Equal(stat.Ranges, want) {
			t.Errorf("the new subscribers offer %v", stat.Ranges)
		}
		return stat
	}
	picks := []string{"", "7d", "90d", "mtd", "ytd"}
	before := map[string]float64{}
	for _, picked := range picks {
		before[picked] = statValue(t, newSubscribers(picked))
	}
	for i, joined := range []string{"2026-12-18T09:00:00Z", "2026-12-02T09:00:00Z", "2026-11-25T09:00:00Z", "2026-11-10T09:00:00Z", "2026-10-01T09:00:00Z"} {
		at, err := time.Parse(time.RFC3339, joined)
		if err != nil {
			t.Fatal(err)
		}
		reader := models.Subscriber{
			PublicationID: publication.ID, Email: "range.reader." + strconv.Itoa(i) + "@example.net", FirstName: "Range",
			Status: models.SubscriberStatusSubscribed, Interests: db.NewJSON([]string{}), CreatedAt: at,
		}
		if err := model.Create(ctx, &reader); err != nil {
			t.Fatal(err)
		}
	}

	// The last 30 days until the moderator picks a range, and that default for
	// a range that the stat doesn't offer; the month so far counts its 21
	// days.
	for _, c := range []struct {
		picked string
		covers schema.StatRange
		added  float64
		days   int64
	}{
		{"", "30d", 3, 30},
		{"7d", "7d", 1, 7},
		{"90d", "90d", 5, 90},
		{"mtd", "mtd", 2, 21},
		{"ytd", "30d", 3, 30},
	} {
		stat := newSubscribers(c.picked)
		if stat.Range != c.covers || stat.Comparison == nil || stat.Comparison.Days != c.days {
			t.Errorf("a pick of %q covers %q and compares with %+v", c.picked, stat.Range, stat.Comparison)
		}
		if added := statValue(t, stat) - before[c.picked]; added != c.added {
			t.Errorf("a pick of %q counts %v more readers, not %v", c.picked, added, c.added)
		}
	}
}

// readersPerEdition is a chart of the desk's own numbers, one of which leads
// to the readers behind it.
type readersPerEdition struct {
	readers *halogen.Resource[models.Subscriber, models.User]
}

func (w readersPerEdition) Content(_ context.Context, _ *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	english := widgets.NewListURL(w.readers).Filter(func(s *models.Subscriber) *string { return &s.Locale }, "en")

	return widgets.NewBarChart().Labels("English", "Print").
		Dataset(widgets.NewDataset("Readers", 4, 9).URLs(english, nil)).
		Dataset(widgets.NewDataset("Target", 5, 5)), nil
}

func TestAChartsValuesLeadToTheListsThatTheUserMayOpen(t *testing.T) {
	readers := halogen.For[models.User]().NewResource[models.Subscriber]().Slug("readers").
		Policy(halogen.Policy[models.Subscriber, models.User]{
			ViewAny: policies.ManageSubscribers,
			Create:  policies.ManageSubscribers,
			Update:  policies.ManageSubscriber,
			Delete:  policies.ManageSubscriber,
		}).
		Form(func(s *models.Subscriber) *form.Form { return form.New(form.NewTextInput(&s.FirstName).Required()) }).
		Table(func(s *models.Subscriber) *table.Table { return table.New(table.NewTextColumn(&s.Email)) })
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, halogen.NewPanel("editions", policies.ViewPanel).
			Renderer(halogentest.NewFixtureRenderer()).
			Resources(readers).
			Dashboards(halogen.For[models.User]().NewDashboard[struct{}]("").Title("Home").Widgets(widgets.New(readersPerEdition{readers: readers}))))
	}))
	drawn := func(role models.Role) []schema.ChartDataset {
		return halogentest.ChartData[readersPerEdition](t, tests.As(t, client, role).Get("/editions").AssertOK()).Datasets
	}

	allowed := drawn(models.RoleModerator)
	if urls := allowed[0].URLs; len(urls) != 2 || urls[0] == nil || !strings.HasSuffix(*urls[0], "/editions/readers?filter%5Blocale%5D=en") || urls[1] != nil {
		t.Errorf("the values lead a moderator to %v", urls)
	}
	if allowed[1].URLs != nil {
		t.Errorf("values without a list lead to %v", allowed[1].URLs)
	}
	if refused := drawn(models.RoleAuthor); refused[0].URLs != nil {
		t.Errorf("the values lead an author, who may not list the readers, to %v", refused[0].URLs)
	}
}

func TestTheStatusesAreCountedInOneQueryWithZeroForOneThatNoReaderHas(t *testing.T) {
	var mu sync.Mutex
	var read []string
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.QueryListener = func(_ context.Context, query db.ExecutedQuery) {
			sql := strings.ToLower(strings.NewReplacer(`"`, "", "`", "").Replace(query.SQL))
			if strings.Contains(sql, "from subscribers") || strings.Contains(sql, "from (select subscribers.") {
				mu.Lock()
				defer mu.Unlock()
				read = append(read, sql)
			}
		}
	}))
	ctx := client.Context()
	moderator := tests.As(t, client, models.RoleModerator)
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := model.Query[models.Subscriber]().WhereEq("publication_id", forge.ID).WhereEq("status", models.SubscriberStatusBounced).Delete(ctx); err != nil {
		t.Fatal(err)
	}
	list := moderator.Get("/admin/forge/subscribers").AssertOK()
	mu.Lock()
	read = nil
	mu.Unlock()

	statuses := halogentest.ChartData[demowidgets.SubscribersByStatus](t, list)
	if got := statuses.Datasets[0].Data; len(got) != 4 || got[3] != 0 {
		t.Errorf("the statuses count %v, with no bounced reader left", got)
	}
	mu.Lock()
	defer mu.Unlock()
	if len(read) != 1 || !strings.Contains(read[0], "group by status") {
		t.Errorf("the statuses are read by %q, not one query grouped by status", read)
	}
}
