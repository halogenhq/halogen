package audience

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"os"
	"path/filepath"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

type trendCase struct {
	Why       string          `json:"why"`
	Now       time.Time       `json:"now"`
	Timezone  string          `json:"timezone"`
	Interval  schema.Interval `json:"interval"`
	WeekStart string          `json:"weekStart"`
	Last      int             `json:"last"`
	Between   []date.Date     `json:"between"`
	Records   []time.Time     `json:"records"`
	Buckets   []trendBucket   `json:"buckets"`
}

type trendBucket struct {
	Label   string    `json:"label"`
	Start   time.Time `json:"start"`
	Count   float64   `json:"count"`
	Filter  string    `json:"filter"`
	Partial bool      `json:"partial"`
}

// caseTrend draws the trend of the case that the test is at, and keeps its
// values and what each one's link filters by.
type caseTrend struct {
	at      *trendCase
	values  *[]widgets.TrendValue
	filters *[]string
}

func (w caseTrend) Content(ctx context.Context, _ *widgets.Context[models.User, struct{}]) (*widgets.Chart, error) {
	trend := widgets.NewTrend(model.Query[models.Subscriber](), func(s *models.Subscriber) *time.Time { return &s.CreatedAt }).Per(w.at.Interval)
	if w.at.WeekStart == "sunday" {
		trend = trend.FirstDayOfWeek(time.Sunday)
	}
	if w.at.Between != nil {
		trend = trend.Between(w.at.Between[0], w.at.Between[1])
	} else {
		trend = trend.Last(w.at.Last)
	}
	*w.filters = nil
	values, err := trend.URLFunc(func(_ context.Context, days string) (*widgets.ListURL[models.Subscriber], error) {
		*w.filters = append(*w.filters, days)

		return nil, nil
	}).Count(ctx)
	if err != nil {
		return nil, err
	}
	*w.values = values

	return widgets.NewLineChart().Trend("Subscribers", values), nil
}

// TestATrendBucketsItsRowsInTheReadersZone runs every case of
// conformance/vectors/trend-buckets.json, which every language passes, on
// the database.
func TestATrendBucketsItsRowsInTheReadersZone(t *testing.T) {
	file, err := os.ReadFile(filepath.Join("..", "..", "..", "..", "..", "conformance", "vectors", "trend-buckets.json"))
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Cases []trendCase `json:"cases"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	if len(vectors.Cases) == 0 {
		t.Fatal("no trend cases")
	}
	var at trendCase
	var values []widgets.TrendValue
	var filters []string
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, halogen.NewPanel("trends", policies.ViewPanel).
			Renderer(halogentest.NewFixtureRenderer()).
			TimezoneFunc(func(*models.User) string { return at.Timezone }).
			Dashboards(halogen.For[models.User]().NewDashboard[struct{}]("").Title("Home").Widgets(widgets.New(caseTrend{at: &at, values: &values, filters: &filters}))))
	}))
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	reader := tests.Staff(t, ctx, models.RoleEditor)
	for _, at = range vectors.Cases {
		if _, err := model.Query[models.Subscriber]().Delete(ctx); err != nil {
			t.Fatal(err)
		}
		for i, moment := range at.Records {
			subscriber := models.Subscriber{PublicationID: forge.ID, Email: fmt.Sprintf("reader-%d@example.com", i), FirstName: "An", CreatedAt: moment}
			if err := model.Create(ctx, &subscriber); err != nil {
				t.Fatal(err)
			}
		}
		client.TravelTo(at.Now)
		halogentest.ChartData[caseTrend](t, client.ActingAs(reader).Get("/trends").AssertOK())
		if len(values) != len(at.Buckets) {
			t.Errorf("%s: %d buckets, not %d", at.Why, len(values), len(at.Buckets))
			continue
		}
		for i, value := range values {
			got := trendBucket{Label: value.Label(), Start: value.Start.UTC(), Count: value.Aggregate, Filter: filters[i], Partial: value.Partial}
			if got != at.Buckets[i] {
				t.Errorf("%s: bucket %d is %+v, not %+v", at.Why, i, got, at.Buckets[i])
			}
		}
	}
}
