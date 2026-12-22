package halogen

import (
	"context"
	"encoding/json/v2"
	"reflect"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/langtest"
	"halogenhq.dev/halogen/schema"
)

// It counts the records that the list's search finds.
type searched struct{}

func TestACachedWidgetOnAListKeepsItsDataForEachOfTheListsQueries(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	ctx := client.Context()
	panel := &panel{id: "admin"}
	widget := bind.Widget{Name: "searched", Type: reflect.TypeFor[searched](), Fresh: time.Minute, Stale: time.Hour,
		Content: func(_ context.Context, run bind.WidgetRun) (any, error) { return run.TableQuery.Search, nil }}
	data := func(search string) string {
		t.Helper()
		run := bind.WidgetRun{Page: "index", TableQuery: &schema.TableQuery{Search: &search}}
		encoded, err := panel.widgetData(ctx, widget, run)
		if err != nil {
			t.Fatal(err)
		}
		var found string
		if err := json.Unmarshal(encoded, &found); err != nil {
			t.Fatal(err)
		}
		return found
	}

	if got := data("rust"); got != "rust" {
		t.Errorf("the widget shows %q for a search of rust", got)
	}
	if got := data("go"); got != "go" {
		t.Errorf("the widget shows %q for a search of go, the data of another search", got)
	}
}

func TestACachedWidgetKeepsItsDataForEachLocale(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{})
	ctx := client.Context()
	panel := &panel{id: "admin"}
	widget := bind.Widget{Name: "searched", Type: reflect.TypeFor[searched](), Fresh: time.Minute, Stale: time.Hour,
		Content: func(ctx context.Context, _ bind.WidgetRun) (any, error) { return i18n.Locale(ctx), nil }}
	data := func(locale string) string {
		t.Helper()
		encoded, err := panel.widgetData(langtest.Words{}.In(t, locale), widget, bind.WidgetRun{})
		if err != nil {
			t.Fatal(err)
		}
		var found string
		if err := json.Unmarshal(encoded, &found); err != nil {
			t.Fatal(err)
		}
		return found
	}

	if got := data("en"); got != "en" {
		t.Errorf("the widget shows %q in en", got)
	}
	if got := data("vi"); got != "vi" {
		t.Errorf("the widget shows %q in vi, the words of another locale", got)
	}
}
