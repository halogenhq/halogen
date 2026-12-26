package console

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestTheWidgetStubRendersGoForEachKind(t *testing.T) {
	for _, kind := range []struct {
		data map[string]any
		want string
	}{
		{map[string]any{}, `widgets.NewStatsOverview().EmptyState(widgets.NewEmptyState("No data yet"))`},
		{map[string]any{"Chart": true}, `func (OrdersOverview) Heading(context.Context, *widgets.Context[models.User, struct{}]) string`},
		{map[string]any{"Chart": true}, `widgets.NewLineChart().EmptyState(widgets.NewEmptyState("No data yet"))`},
		{
			map[string]any{"Model": "Order", "Plural": "orders", "Counts": []modelCount{{"Order", "orderCount"}}},
			`orderCount, err := widgets.NewStatAggregate(c.Scope(model.Query[models.Order]())).Count(ctx)`,
		},
		{
			map[string]any{"Model": "Order", "Headline": "Orders", "Plural": "orders", "Chart": true, "DateField": "PlacedAt", "Date": "*time.Time"},
			`widgets.NewTrend(c.Scope(model.Query[models.Order]()), func(m *models.Order) **time.Time { return &m.PlacedAt })`,
		},
	} {
		kind.data["Module"], kind.data["Widget"], kind.data["Label"] = "app", "OrdersOverview", "Orders Overview"
		source, err := render(t.TempDir(), "widget.go.stub", kind.data)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.Contains(string(source), kind.want) {
			t.Errorf("the widget doesn't hold %s:\n%s", kind.want, source)
		}
	}
}

func TestTheTableWidgetStubListsTheModelsRecords(t *testing.T) {
	data := map[string]any{"Module": "app", "Widget": "LatestOrders", "Label": "Latest orders", "Model": "Order", "Plural": "orders", "Sort": "PlacedAt", "Date": "time.Time"}
	source, err := render(t.TempDir(), "widget.table.go.stub", data)
	if err != nil {
		t.Fatal(err)
	}
	for _, want := range []string{
		`(*widgets.TableWidget[models.Order], error)`,
		`DefaultSort(func(m *models.Order) *time.Time { return &m.PlacedAt }, table.SortDirectionDesc).`,
		`WithoutSearch().`,
		`Limit(5), nil`,
		`return "Latest orders"`,
		`"app/models"`,
	} {
		if !strings.Contains(string(source), want) {
			t.Errorf("the widget doesn't hold %s:\n%s", want, source)
		}
	}
}

func TestAModelsChartBucketsItsRecordsByTheirCreationTime(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "models.go"), []byte(models), 0o644); err != nil {
		t.Fatal(err)
	}
	field, goType, err := dateField(dir, "Post")
	if err != nil || field != "CreatedAt" || goType != "time.Time" {
		t.Errorf("the chart buckets posts by %s, a %s: %v", field, goType, err)
	}
	if _, _, err := dateField(dir, "Author"); err == nil || !strings.Contains(err.Error(), "Author has no time field") {
		t.Errorf("an author's chart is refused with %v", err)
	}
	for model, want := range map[string]string{"Post": "CreatedAt", "Author": "ID"} {
		if field, _, err := newestField(dir, model); err != nil || field != want {
			t.Errorf("the newest %s come by %q: %v", model, field, err)
		}
	}
}
