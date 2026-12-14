package halogentest

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/schema"
)

// The assertions on a page's widgets: a dashboard's, or a resource page's
// header and footer widgets. A widget is named by its type W, as
// widgets.New names it, by its Name method or else its type's name, so a
// renamed widget fails to compile its tests rather than pass them.

// AssertWidgetVisible asserts that the page shows the user the widget W.
func AssertWidgetVisible[W any](t testing.TB, response *webtest.Response) {
	t.Helper()
	name := widgetName[W]()
	if names := widgetNames(t, response); !slices.Contains(names, name) {
		t.Fatalf("expected the page to show the %s widget, but it shows %v", name, names)
	}
}

// AssertWidgetHidden asserts that the page doesn't show the user the widget
// W, and holds none of its data.
func AssertWidgetHidden[W any](t testing.TB, response *webtest.Response) {
	t.Helper()
	name := widgetName[W]()
	if names := widgetNames(t, response); slices.Contains(names, name) {
		t.Fatalf("expected the page to hide the %s widget, but it shows %v", name, names)
	}
	if _, ok := readCheckedPage(t, response).Props["widget:"+name]; ok {
		t.Fatalf("expected the page to hold none of the %s widget's data", name)
	}
}

// StatsOverviewData returns the data of the stats overview W that the page
// shows: the page's own when W is eager, or else that of the partial reload
// of the page for W's prop that the browser sends.
func StatsOverviewData[W any](t testing.TB, response *webtest.Response) schema.StatsOverview {
	t.Helper()

	return loadWidget[W, schema.StatsOverview](t, response, "schema.schema.json#/$defs/StatsOverview")
}

// ChartData returns the data of the chart W that the page shows: the page's
// own when W is eager, or else that of the partial reload of the page for
// W's prop that the browser sends once the chart scrolls into view.
func ChartData[W any](t testing.TB, response *webtest.Response) schema.Chart {
	t.Helper()

	return loadWidget[W, schema.Chart](t, response, "schema.schema.json#/$defs/Chart")
}

// TableWidgetData returns the data of the table widget W that the page
// shows: its resource's schema, the page of its records that the page's
// query string asks for under W's name, and what the user may do to each.
// It is the page's own when W is eager, or else that of the partial reload
// of the page for W's prop that the browser sends.
func TableWidgetData[W any](t testing.TB, response *webtest.Response) schema.TableWidgetData {
	t.Helper()

	return loadWidget[W, schema.TableWidgetData](t, response, "schema.schema.json#/$defs/TableWidgetData")
}

// CustomWidgetData returns the data D of the widget W that a component of
// the host's asset module draws, which the page shows as loadWidget's do,
// once schema, the component's <name>.schema.json, accepts it:
//
//	next := halogentest.CustomWidgetData[widgets.NextMeetup, widgets.NextMeetupData](t, page, schema)
func CustomWidgetData[W, D any](t testing.TB, response *webtest.Response, schema []byte) D {
	t.Helper()
	name := widgetName[W]()
	data := loadedWidget[W](t, response)
	compiled := compileProps(t, name, schema)
	var decoded any
	if err := json.Unmarshal(data, &decoded); err != nil {
		t.Fatalf("the %s widget's data: %v", name, err)
	}
	if problems := violations(compiled, decoded, "widget:"+name); len(problems) > 0 {
		t.Fatalf("the data of the %s widget isn't what its schema describes:\n%s", name, strings.Join(problems, "\n"))
	}
	var typed D
	if err := json.Unmarshal(data, &typed); err != nil {
		t.Fatalf("the %s widget's data: %v", name, err)
	}

	return typed
}

// loadedWidget returns the JSON of the data of the widget W that the page
// shows: the page's own when W is eager, or else that of the partial reload
// of the page for W's prop.
func loadedWidget[W any](t testing.TB, response *webtest.Response) jsontext.Value {
	t.Helper()
	name := widgetName[W]()
	AssertWidgetVisible[W](t, response)
	data, ok := readCheckedPage(t, response).Props["widget:"+name]
	if !ok {
		data, ok = readCheckedPage(t, response.ReloadOnly("widget:"+name).AssertOK()).Props["widget:"+name]
		if !ok {
			t.Fatalf("expected the reload to load the %s widget's data, but it holds none", name)
		}
	}

	return data
}

func loadWidget[W, D any](t testing.TB, response *webtest.Response, definition string) D {
	t.Helper()
	name := widgetName[W]()
	data := loadedWidget[W](t, response)
	if err := Validate(definition, data); err != nil {
		t.Fatalf("the %s widget's data breaks the contract: %v", name, err)
	}
	var decoded D
	if err := json.Unmarshal(data, &decoded); err != nil {
		t.Fatalf("the %s widget's data: %v", name, err)
	}

	return decoded
}

// widgetName returns the name of the widget W: its Name method's, or else
// its type's name in kebab case.
func widgetName[W any]() string {
	if named, ok := any(*new(W)).(interface{ Name() string }); ok {
		return named.Name()
	}
	if named, ok := any(new(W)).(interface{ Name() string }); ok {
		return named.Name()
	}

	return names.Kebab(bind.TypeName(reflect.TypeFor[W]()))
}

// widgetNames returns the names of the widgets that the page lists: its
// dashboard's, or its header's and its footer's.
func widgetNames(t testing.TB, response *webtest.Response) []string {
	t.Helper()
	p := readCheckedPage(t, response)
	var lists []jsontext.Value
	if dashboard, ok := p.Props["dashboard"]; ok {
		var d struct {
			Widgets jsontext.Value `json:"widgets"`
		}
		if err := json.Unmarshal(dashboard, &d, json.RejectUnknownMembers(false)); err != nil {
			t.Fatalf("the dashboard: %v", err)
		}
		lists = append(lists, d.Widgets)
	}
	lists = append(lists, p.Props["headerWidgets"], p.Props["footerWidgets"])
	var names []string
	for _, list := range lists {
		if list == nil {
			continue
		}
		var widgets []schema.Widget
		if err := json.Unmarshal(list, &widgets); err != nil {
			t.Fatalf("the page's widgets: %v", err)
		}
		for _, widget := range widgets {
			names = append(names, widget.Name)
		}
	}

	return names
}
