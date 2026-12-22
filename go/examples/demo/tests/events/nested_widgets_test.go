package events

import (
	"context"
	"fmt"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A dashboard names no meetup, so its widgets over the slots keep to the meetups that the user reaches.

type slotCount struct{}

func (slotCount) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	slots, err := c.Scope(model.Query[models.AgendaItem]()).Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(widgets.NewStat("Slots", slots)), nil
}

type slotTable struct{}

func (slotTable) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.TableWidget[models.AgendaItem], error) {
	return widgets.NewTableWidget[models.AgendaItem](), nil
}

func TestADashboardsWidgetsReachTheSlotsOfTheUsersMeetupsAlone(t *testing.T) {
	const reached = 6
	meetups := panels.NewResource[models.Meetup]().
		WithoutTenantScope().
		Policy(Policy[models.Meetup]{ViewAny: policies.ViewAnyMeetups, Create: policies.CreateMeetup, Update: policies.UpdateMeetup, Delete: policies.DeleteMeetup}).
		QueryFunc(func(_ context.Context, query *model.Builder[models.Meetup], _ *models.User) *model.Builder[models.Meetup] {
			return query.Where("id", "=", reached)
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
	slots := panels.NewResource[models.AgendaItem]().
		WithoutTenantScope().
		ParentResource(meetups, func(a *models.AgendaItem) **models.Meetup { return &a.Meetup }).
		Policy(Policy[models.AgendaItem]{ViewAny: policies.ViewAnyAgendaItems, Create: policies.CreateAgendaItem, Update: policies.UpdateAgendaItem, Delete: policies.DeleteAgendaItem}).
		Table(func(a *models.AgendaItem) *table.Table { return table.New(table.NewTextColumn(&a.Title)) })
	renderer := halogentest.NewFixtureRenderer()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, halogen.NewPanel("programme", policies.ViewPanel).
			Renderer(renderer).
			Resources(meetups, slots).
			Dashboards(panels.NewDashboard[struct{}]("").Widgets(widgets.New(slotCount{}).Eager(), widgets.New(slotTable{}).Eager())))
	}))
	ctx := client.Context()
	want, err := model.Query[models.AgendaItem]().Where("meetup_id", "=", reached).Count(ctx)
	if err != nil || want == 0 {
		t.Fatalf("the seed has %d slots: %v", want, err)
	}
	if all, err := model.Query[models.AgendaItem]().Count(ctx); err != nil || all == want {
		t.Fatalf("the seed has %d slots in all: %v", all, err)
	}

	page := tests.As(t, client, models.RoleAdmin).Get("/programme").AssertOK()

	stat := halogentest.StatsOverviewData[slotCount](t, page).Stats[0]
	if counted := fmt.Sprint(stat.Value); counted != fmt.Sprint(want) {
		t.Errorf("the widget counts %s slots, not %d", counted, want)
	}
	if listed := halogentest.TableWidgetData[slotTable](t, page).Records.Paginator.Total; listed != int64(want) {
		t.Errorf("the table lists %d slots, not %d", listed, want)
	}
}
