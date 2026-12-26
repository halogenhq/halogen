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
			map[string]any{"Model": "Order", "Plural": "orders", "Counts": []modelCount{{Model: "Order", Var: "orderCount"}}},
			`return widgets.NewStatsOverview(orderCount), nil`,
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
	for model, want := range map[string]string{"Post": "CreatedAt", "Author": ""} {
		declared, err := modelNamed(dir, model)
		if err != nil {
			t.Fatal(err)
		}
		if field, _ := declared.dateField(); field.name != want {
			t.Errorf("the chart buckets a %s by %q", model, field.name)
		}
		if field, _ := declared.createdAt(); field.name != want {
			t.Errorf("the latest %s come by %q", model, field.name)
		}
	}
}

func TestAnOverviewNamesEachCountOnce(t *testing.T) {
	_, counts := countsOf([]modelList{{model: "PostMeta"}, {model: "Post_Meta"}})
	if counts[0].Var != "postMetaCount" || counts[1].Var != "postMetaCount2" {
		t.Errorf("the counts are %v", counts)
	}
}

func TestAWidgetIsForTheUsersWhoMayListTheRecords(t *testing.T) {
	client, base := application(t)
	put(t, base, "models/order.go", "package models\n\nimport \"time\"\n\ntype Order struct {\n\tID uint64\n\tCreatedAt time.Time\n}\n\ntype Visit struct {\n\tID uint64\n}\n")
	resource := func(ability string) string {
		return "package admin\n\nimport (\n\t\"app/models\"\n\trules \"app/policies\"\n)\n\nfunc Orders() *Resource[models.Order] {\n\treturn panels.NewResource[models.Order]().Policy(Policy[models.Order]{ViewAny: " + ability + "})\n}\n"
	}
	put(t, base, "admin/orders.go", resource("rules.ViewAnyOrder"))

	client.Command("make:halogen-widget Figures --model Order --model Visit").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/widgets/figures.go"),
		`rules "app/policies"`,
		"if auth.Authorize(ctx, rules.ViewAnyOrder()) == nil {\n\t\torderCount, err := ",
		"\tvisitCount, err := widgets.NewStatAggregate(c.Scope(model.Query[models.Visit]())).Count(ctx)",
		"return widgets.NewStatsOverview(stats...), nil",
	)
	client.Command("make:halogen-widget OrdersPerDay --chart --model Order").AssertSuccessful().
		AssertErrorOutputContains("Place it with `halogenwidgets.New(widgets.OrdersPerDay{}).VisibleFor(rules.ViewAnyOrder)`")
	client.Command("make:halogen-widget Recent --table --model Order").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/widgets/recent.go"), `return "Latest orders"`, "DefaultSort(")
	client.Command("make:halogen-widget Visits --table --model Visit").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/widgets/visits.go"), `return "Visits"`, "NewTableWidget[models.Visit]().\n\t\tWithoutSearch().")

	put(t, base, "admin/orders.go", resource("viewAnyOrder"))
	client.Command("make:halogen-widget Counted --model Order").AssertFailed().
		AssertErrorOutputContains("the widgets package can't ask who may list the orders")
	if _, err := os.Stat(filepath.Join(base, "admin/widgets/counted.go")); err == nil {
		t.Error("the refused widget is written")
	}
}

func TestAFileOfTheBuildsIsNamedForWhatItHolds(t *testing.T) {
	for name, want := range map[string]string{"Order": "order", "ABTest": "ab_test_policy", "PayArm": "pay_arm_policy", "SalesWindows": "sales_windows_policy", "Windows": "windows"} {
		if got := fileStem(name, "policy"); got != want {
			t.Errorf("%s is in %s.go, not %s.go", name, got, want)
		}
	}
}
