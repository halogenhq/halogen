package accountflows

import (
	"encoding/json/jsontext"
	"testing"

	"halogenhq.dev/halogen/schema"
)

func TestAGuestLosesARelationshipFilterNamedTabButKeepsTheOpenTab(t *testing.T) {
	var resource schema.Resource
	resource.Table.Filters = []schema.Filter{
		{Component: "SelectFilter", Label: "Tab", Name: "tab", Props: map[string]jsontext.Value{
			"relationship": jsontext.Value(`{"name":"tab","titleAttribute":"name"}`),
		}},
		{Component: "TernaryFilter", Label: "Featured", Name: "featured"},
	}
	query := guestQuery(schema.TableQuery{
		Filters: map[string]schema.FilterValue{"tab": {Value: "3"}, "featured": {Value: "1"}},
		Tab:     new("pending"),
	}, GuestSchema(resource).Table)
	if _, ok := query.Filters["tab"]; ok || len(query.Filters) != 1 || query.Filters["featured"].Value != "1" {
		t.Errorf("a guest's query keeps the filters %+v, not the featured filter alone", query.Filters)
	}
	if query.Tab == nil || *query.Tab != "pending" {
		t.Errorf("a guest's query opens the tab %v, not pending", query.Tab)
	}
}
