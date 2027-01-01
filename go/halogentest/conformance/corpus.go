package conformance

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"

	"halogenhq.dev/halogen/internal/contract"
	"halogenhq.dev/halogen/schema"
)

// CorpusPart is a part of a case of the schema corpus, with the contract's definition that describes
// it.
type CorpusPart struct {
	// Name is the part's place in the case, such as "form", "records/0" or "props/query".
	Name string
	// Definition is the contract's definition of the part, from [schema.ContractBase].
	Definition string
	// Value is the part, as the contract validates it.
	Value jsontext.Value
	// Prop is the prop that the part is of the page props Page, when the part is one of the case's
	// props: such a part reads into the page props as their prop.
	Prop string
	// Page is the page props that Prop is of, such as "ResourcesIndexProps".
	Page string
}

// CorpusParts returns the parts of a case of the schema corpus that the contract describes, each
// with its definition: its form, infolist, resource, operation, record, records, widgets and the
// props of the page that renders it. A case's paginator is the page's records without them, and its
// query is what it shows over a list's first page with nothing searched, grouped or filtered.
func CorpusParts(corpusCase jsontext.Value) ([]CorpusPart, error) {
	var fields map[string]jsontext.Value
	if err := json.Unmarshal(corpusCase, &fields); err != nil {
		return nil, err
	}
	var parts []CorpusPart
	for _, part := range []struct{ name, definition string }{
		{"form", "schema.schema.json#/$defs/Form"},
		{"dashboard", "schema.schema.json#/$defs/Dashboard"},
		{"infolist", "schema.schema.json#/$defs/Infolist"},
		{"resource", "schema.schema.json#/$defs/Resource"},
		{"operation", "schema.schema.json#/$defs/Operation"},
		{"record", "records.schema.json#/$defs/ResourceRecord"},
	} {
		if value, ok := fields[part.name]; ok {
			parts = append(parts, CorpusPart{Name: part.name, Definition: part.definition, Value: value})
		}
	}
	for _, list := range []struct{ name, definition string }{
		{"records", "records.schema.json#/$defs/ResourceRecord"},
		{"widgets", "schema.schema.json#/$defs/Widget"},
	} {
		var items []jsontext.Value
		if value, ok := fields[list.name]; ok {
			if err := json.Unmarshal(value, &items); err != nil {
				return nil, fmt.Errorf("%s: %w", list.name, err)
			}
		}
		for i, item := range items {
			parts = append(parts, CorpusPart{Name: fmt.Sprintf("%s/%d", list.name, i), Definition: list.definition, Value: item})
		}
	}
	data, err := widgetData(fields)
	if err != nil {
		return nil, err
	}
	parts = append(parts, data...)
	var props map[string]jsontext.Value
	if value, ok := fields["props"]; ok {
		if err := json.Unmarshal(value, &props); err != nil {
			return nil, fmt.Errorf("props: %w", err)
		}
	}
	for _, key := range slices.Sorted(maps.Keys(props)) {
		part, err := scenePart(key, props[key])
		if err != nil {
			return nil, err
		}
		parts = append(parts, part)
	}

	return parts, nil
}

func widgetData(fields map[string]jsontext.Value) ([]CorpusPart, error) {
	var data map[string]jsontext.Value
	if value, ok := fields["data"]; ok {
		if err := json.Unmarshal(value, &data); err != nil {
			return nil, fmt.Errorf("data: %w", err)
		}
	}
	if len(data) == 0 {
		return nil, nil
	}
	var widgets []schema.Widget
	if value, ok := fields["widgets"]; ok {
		if err := json.Unmarshal(value, &widgets, json.RejectUnknownMembers(false)); err != nil {
			return nil, fmt.Errorf("widgets: %w", err)
		}
	}
	if value, ok := fields["dashboard"]; ok {
		var dashboard struct {
			Widgets []schema.Widget `json:"widgets"`
		}
		if err := json.Unmarshal(value, &dashboard, json.RejectUnknownMembers(false)); err != nil {
			return nil, fmt.Errorf("dashboard: %w", err)
		}
		widgets = append(widgets, dashboard.Widgets...)
	}
	definitions := map[string]string{
		"StatsOverviewWidget": "schema.schema.json#/$defs/StatsOverview",
		"ChartWidget":         "schema.schema.json#/$defs/Chart",
		"TableWidget":         "schema.schema.json#/$defs/TableWidgetData",
	}
	var parts []CorpusPart
	for _, name := range slices.Sorted(maps.Keys(data)) {
		index := slices.IndexFunc(widgets, func(widget schema.Widget) bool { return widget.Name == name })
		if index < 0 {
			return nil, fmt.Errorf("data/%s: no widget of the case is named %s", name, name)
		}
		if definition, ok := definitions[widgets[index].Component]; ok {
			parts = append(parts, CorpusPart{Name: "data/" + name, Definition: definition, Value: data[name]})
		}
	}

	return parts, nil
}

func scenePart(key string, value jsontext.Value) (CorpusPart, error) {
	name := "props/" + key
	switch key {
	case "errors":
		return CorpusPart{Name: name, Definition: contract.DefinitionValidationErrors, Value: value}, nil
	case "paginator":
		var records map[string]jsontext.Value
		if err := json.Unmarshal(value, &records); err != nil {
			return CorpusPart{}, fmt.Errorf("%s: %w", name, err)
		}
		records["data"] = jsontext.Value("[]")
		value, err := json.Marshal(records, json.Deterministic(true))
		if err != nil {
			return CorpusPart{}, err
		}
		return CorpusPart{
			Name:       name,
			Definition: "paginator.schema.json#/$defs/Records",
			Value:      value,
			Prop:       "records",
			Page:       "ResourcesIndexProps",
		}, nil
	case "query":
		query := map[string]jsontext.Value{
			"search": jsontext.Value("null"), "searchColumns": jsontext.Value("{}"), "sort": jsontext.Value("[]"),
			"group": jsontext.Value("null"), "page": jsontext.Value("1"), "cursor": jsontext.Value("null"),
			"perPage": jsontext.Value("10"), "filters": jsontext.Value("{}"), "tab": jsontext.Value("null"),
		}
		var shown map[string]jsontext.Value
		if err := json.Unmarshal(value, &shown); err != nil {
			return CorpusPart{}, fmt.Errorf("%s: %w", name, err)
		}
		maps.Copy(query, shown)
		var err error
		if value, err = json.Marshal(query, json.Deterministic(true)); err != nil {
			return CorpusPart{}, err
		}
	}
	page := map[string]string{
		"aiAccess":      "PagesShowProps",
		"entryUrls":     "ResourcesViewProps",
		"optionLabels":  "ResourcesEditProps",
		"formActions":   "ResourcesEditProps",
		"query":         "ResourcesIndexProps",
		"boardColumns":  "ResourcesIndexProps",
		"plannerRows":   "ResourcesIndexProps",
		"recordParents": "ResourcesIndexProps",
		"groups":        "ResourcesIndexProps",
		"pageSummaries": "ResourcesIndexProps",
		"allSummaries":  "ResourcesIndexProps",
		"lazyStates":    "ResourcesIndexProps",
		"tabCounts":     "ResourcesIndexProps",
		"searchCapped":  "ResourcesIndexProps",
		"savedViews":    "ResourcesIndexProps",
	}[key]
	if page == "" {
		return CorpusPart{}, fmt.Errorf("%s is no prop of a resource's pages", name)
	}
	definition, err := contract.PropDefinition(page, key)
	if err != nil {
		return CorpusPart{}, err
	}

	return CorpusPart{Name: name, Definition: definition, Value: value, Prop: key, Page: page}, nil
}
