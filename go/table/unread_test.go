package table_test

import (
	"context"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

func TestARunOnEveryMatchNamesWhatTheTableDoesntRead(t *testing.T) {
	everyStory := func(query *model.Builder[story]) *model.Builder[story] { return query }
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewTextColumn(&s.Title).SearchableIndividually(),
			table.NewTextColumn(&s.Words),
		).Filters(
			table.NewTernaryFilter(&s.Featured),
			table.NewSelectFilter(&s.Status).Options(form.Option("draft", "Draft"), form.Option("ready", "Ready")).Multiple(),
			table.NewDateFilter(&s.EmbargoOn),
			table.NewQueryFilter("mine").Scope(everyStory),
			table.NewTrashedFilter(),
			table.NewCustomFilter[near]("near", "VenueRadius").QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff, _ *near) (*model.Builder[story], error) {
				return query, nil
			}),
			table.NewQuerySelectFilter("zone").
				SearchResultsFunc(func(context.Context, string) ([]schema.SelectOption, error) { return nil, nil }).
				OptionLabelsFunc(func(_ context.Context, values []string) ([]schema.SelectOption, error) {
					if slices.Contains(values, "Asia/Saigon") {
						return []schema.SelectOption{{Value: "Asia/Saigon", Label: "Saigon"}}, nil
					}
					return nil, nil
				}).
				QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff, _ []string) (*model.Builder[story], error) {
					return query, nil
				}),
		).Tabs(table.NewTab("all"), table.NewTab("drafts").Filter(&s.Status, "draft"))
	})
	if err != nil {
		t.Fatal(err)
	}
	for query, want := range map[string][]string{
		"": nil,
		"filter[]=&filter[status][]=&sort=-unknown&group=unknown&page=9&utm=%zz":                   nil,
		"tab=drafts&search_columns[title]=ann&filter[featured]=0&filter[mine]=1&filter[trashed]=0": nil,
		"filter[status][]=draft&filter[status][]=ready&filter[embargo_on]=2026-01-01..":            nil,
		"filter[near][venue]=3&filter[zone]=Asia/Saigon":                                           nil,
		"tab=archive":                                           {"tab"},
		"search_columns[words]=5":                               {"search_columns.words"},
		"search_columns[unknown]=5":                             {"search_columns.unknown"},
		"layout=board":                                          {"layout"},
		"calendar=year&date=someday":                            {"calendar", "date"},
		"layout=planner&planner=agenda":                         {"layout", "planner"},
		"filter[unknown]=1":                                     {"filters.unknown"},
		"filter[featured]=maybe":                                {"filters.featured"},
		"filter[featured]=%zz":                                  {"filters.featured"},
		"filter[status]=gone":                                   {"filters.status"},
		"filter[embargo_on]=tomorrow":                           {"filters.embargo_on"},
		"filter[embargo_on]=..":                                 {"filters.embargo_on"},
		"filter[mine]=x":                                        {"filters.mine"},
		"filter[trashed]=x":                                     {"filters.trashed"},
		"filter[near][venue]=x":                                 {"filters.near"},
		"filter[near][venue]=3&filter[near][city]=1":            {"filters.near"},
		"filter[zone][]=Asia/Saigon&filter[zone][]=Mars":        {"filters.zone"},
		"filter[status][]=draft&filter[status][]=gone":          {"filters.status"},
		"filter[status=draft":                                   {"filters.status"},
		strings.Repeat("filter[status][]=draft&", 1001):         {"filters.status"},
		"filter[status]" + strings.Repeat("[a]", 20) + "=draft": {"filters.status"},
	} {
		if got, err := bound.Unread(context.Background(), query); err != nil || !slices.Equal(got, want) {
			t.Errorf("?%.80s leaves out %v, not %v (%v)", query, got, want, err)
		}
	}

	unsearchable := bind.Table{}
	if got, err := unsearchable.Unread(context.Background(), "search=ann&tab=all"); err != nil || !slices.Equal(got, []string{"search", "tab"}) {
		t.Errorf("a table without search or tabs leaves out %v (%v)", got, err)
	}

	raw := "search=ann&tab=all&filter[featured]=maybe&filter[mine]=1&filter[embargo_on]=tomorrow"
	kept := bound.Kept(context.Background(), bind.ParseQuery(raw, &bound))
	if len(kept.Filters) != 1 || kept.Filters["mine"].Value != "1" {
		t.Errorf("the page keeps %+v", kept.Filters)
	}
}
