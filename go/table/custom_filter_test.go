package table_test

import (
	"context"
	"encoding/json/v2"
	"reflect"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
)

type near struct {
	Venue int64 `json:"venue"`
	Km    int   `json:"km"`
}

var reach = i18n.NewCatalog("venues", "reach").
	Messages("en", []byte(`{"reach": "Within the venue's reach"}`)).
	Messages("vi", []byte(`{"reach": "Trong tầm của địa điểm"}`))

func TestACustomFilterNarrowsTheListByTheInputItsComponentWrites(t *testing.T) {
	var narrowed []near
	bound, err := bindTable(t, func(*story) *table.Table {
		return table.New().Filters(table.NewCustomFilter[near]("near", "VenueRadius").Label("Near a venue").AlwaysVisible().
			Props(map[string]int{"zoom": 11}).
			QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff, input *near) *model.Builder[story] {
				narrowed = append(narrowed, *input)
				return query
			}).
			IndicatorsFunc(func(_ context.Context, input *near) []*table.Indicator {
				return []*table.Indicator{table.NewIndicator(reach.Label("reach")).Removing(&input.Km)}
			}))
	})
	if err != nil {
		t.Fatal(err)
	}
	filter := mustJSON(t, bound.Schema.Filters[0])
	want := `{"component":"VenueRadius","name":"near","label":"Near a venue","alwaysOn":true,"custom":"filter","props":{"zoom":11}}`
	if !equalJSON(t, filter, want) {
		t.Errorf("the filter's schema is %s, not %s", filter, want)
	}
	if err := halogentest.Validate("schema.schema.json#/$defs/CustomFilter", filter); err != nil {
		t.Error(err)
	}

	near5 := schema.FilterValue{Fields: map[string]schema.FilterValue{"venue": {Value: "3"}, "km": {Value: "5"}}}
	for _, test := range []struct {
		value  schema.FilterValue
		scoped bool
	}{
		{near5, true},
		{schema.FilterValue{Fields: map[string]schema.FilterValue{"venue": {Value: "three"}}}, false},
		{schema.FilterValue{Value: "1"}, false},
	} {
		constraints, err := bound.Filters[0].Constrain(context.Background(), test.value)
		if err != nil || (len(constraints) == 1 && constraints[0].Op == bind.ConstraintScope) != test.scoped {
			t.Errorf("the filter keeps %+v for %+v (%v)", constraints, test.value, err)
		}
		for _, constraint := range constraints {
			constraint.Scope(auth.WithUser(context.Background(), &staff{}), rows.Of(model.Query[story]()))
		}
	}
	if len(narrowed) != 1 || narrowed[0] != (near{Venue: 3, Km: 5}) {
		t.Errorf("the query narrowed for %+v", narrowed)
	}
	chips, err := bound.Filters[0].Indicators(context.Background(), near5)
	if err != nil {
		t.Fatal(err)
	}
	if got := mustJSON(t, chips); !equalJSON(t, got, `[{"label":"Within the venue's reach","removable":true,"field":"km"}]`) {
		t.Errorf("the chips are %s", got)
	}
	chips, err = bound.Filters[0].Indicators(i18n.WithLocale(context.Background(), "vi"), near5)
	if err != nil || chips[0].Label != "Trong tầm của địa điểm" {
		t.Errorf("the chips in vi are %+v (%v)", chips, err)
	}

	if _, err := bindTable(t, func(*story) *table.Table {
		return table.New().Filters(table.NewCustomFilter[near]("near", "VenueRadius"))
	}); err == nil {
		t.Error("a custom filter without a query binds")
	}
}

func TestACustomFilterIgnoresANumberThatJSONCantHold(t *testing.T) {
	type within struct {
		Km float64 `json:"km"`
	}
	bound, err := bindTable(t, func(*story) *table.Table {
		return table.New().Filters(table.NewCustomFilter[within]("near", "VenueRadius").
			QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff, _ *within) *model.Builder[story] {
				return query
			}))
	})
	if err != nil {
		t.Fatal(err)
	}
	for km, scoped := range map[string]bool{"2.5": true, "NaN": false, "Inf": false, "1e999": false} {
		constraints, err := bound.Filters[0].Constrain(context.Background(), schema.FilterValue{Fields: map[string]schema.FilterValue{"km": {Value: km}}})
		if err != nil || (len(constraints) == 1) != scoped {
			t.Errorf("the filter keeps %+v for %s (%v)", constraints, km, err)
		}
	}
}

func TestACustomColumnsAndFiltersPropsReadACatalogsLabelsInEachRequest(t *testing.T) {
	catalog := i18n.NewCatalog("tags", "heading", "count").
		Messages("en", []byte(`{"heading": "Tags", "count": ":count tags"}`)).
		Messages("vi", []byte(`{"heading": "Thẻ", "count": ":count thẻ"}`))
	props := map[string]any{"heading": catalog.Label("heading"), "count": catalog.Label("count"), "max": 5}
	bound, err := bindTable(t, func(s *story) *table.Table {
		return table.New(
			table.NewCustomColumn(&s.Title, "TagsCell").Props(props),
			table.NewCustomColumn(&s.Status, "PlainCell").Props(map[string]int{"max": 5}),
		).Filters(table.NewCustomFilter[near]("near", "TagsFilter").Props(props).
			QueryFunc(func(_ context.Context, query *model.Builder[story], _ *staff, _ *near) *model.Builder[story] {
				return query
			}))
	})
	if err != nil {
		t.Fatal(err)
	}
	read := func(data []byte) map[string]any {
		var props map[string]any
		if err := json.Unmarshal(data, &props); err != nil {
			t.Fatal(err)
		}
		return props
	}
	for locale, want := range map[string]map[string]any{
		"en": {"heading": "Tags", "count": ":count tags", "max": 5.0},
		"vi": {"heading": "Thẻ", "count": ":count thẻ", "max": 5.0},
	} {
		adjusted, err := bind.AdjustTable(i18n.WithLocale(context.Background(), locale), bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		if got := read(adjusted.Columns[0].Props["props"]); !reflect.DeepEqual(got, want) {
			t.Errorf("the column's props in %s are %v, not %v", locale, got, want)
		}
		if got := read(adjusted.Filters[0].Props["props"]); !reflect.DeepEqual(got, want) {
			t.Errorf("the filter's props in %s are %v, not %v", locale, got, want)
		}
		if got := read(adjusted.Columns[1].Props["props"]); !reflect.DeepEqual(got, map[string]any{"max": 5.0}) {
			t.Errorf("props without a label are %v in %s", got, locale)
		}
	}
	if got := read(bound.Schema.Columns[0].Props["props"]); got["heading"] != "Tags" {
		t.Errorf("a request in vi changed the column's props as they were bound: %v", got)
	}
}
