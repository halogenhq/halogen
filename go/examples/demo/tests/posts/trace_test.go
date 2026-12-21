package posts

import (
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.opentelemetry.io/otel/attribute"
	sdktrace "go.opentelemetry.io/otel/sdk/trace"
	"go.opentelemetry.io/otel/sdk/trace/tracetest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func traced(t *testing.T) (*laraveltest.Client, *tracetest.SpanRecorder) {
	recorder := tracetest.NewSpanRecorder()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.TracerProvider = sdktrace.NewTracerProvider(sdktrace.WithSpanProcessor(recorder))
	}))

	return client, recorder
}

// The stages of the spans that ended, in order and once each, such as "query posts export".
func stagesOf(t *testing.T, recorder *tracetest.SpanRecorder) []string {
	t.Helper()
	var stages []string
	for _, span := range recorder.Ended() {
		stage, ok := strings.CutPrefix(span.Name(), "halogen.")
		if !ok {
			continue
		}
		attributes := span.Attributes()
		if len(attributes) != 2 || attributes[0].Key != "halogen.resource" || attributes[1].Key != "halogen.action" {
			t.Errorf("%s has the attributes %v, not the resource's and the action's alone", span.Name(), attributes)
			continue
		}
		stage += " " + attributes[0].Value.AsString() + " " + attributes[1].Value.AsString()
		if !slices.Contains(stages, stage) {
			stages = append(stages, stage)
		}
	}

	return stages
}

func TestASavesStagesEachTakeASpanThatNamesTheResourceAndTheSave(t *testing.T) {
	client, recorder := traced(t)
	editor := tests.As(t, client, models.RoleEditor)
	recorder.Reset()

	editor.WithoutRedirects().From("/admin/forge/posts/5/edit").
		PatchJSON("/admin/forge/posts/5", map[string]any{"title": "Tracing the save"}).
		AssertFound()
	if post := client.Find[models.Post](5); post.Title != "Tracing the save" {
		t.Fatalf("the save left the title %q", post.Title)
	}

	want := []string{"query posts update", "authorize posts update", "validate posts update", "write posts update"}
	if stages := stagesOf(t, recorder); !slices.Equal(stages, want) {
		t.Errorf("the save's stages are %v, want %v", stages, want)
	}
	// The record's update runs under the write's span.
	spans := recorder.Ended()
	at := slices.IndexFunc(spans, func(span sdktrace.ReadOnlySpan) bool { return span.Name() == "halogen.write" })
	if at >= 0 && !slices.ContainsFunc(spans, func(span sdktrace.ReadOnlySpan) bool {
		return span.Parent().SpanID() == spans[at].SpanContext().SpanID() &&
			slices.Contains(span.Attributes(), attribute.String("db.collection.name", "posts"))
	}) {
		t.Errorf("no query of the posts runs under the write's span: %v", spanNames(spans))
	}
}

func TestAnExportTheOrderOfTheSectionsAndTheGlobalSearchHaveTheirSpans(t *testing.T) {
	client, recorder := traced(t)
	editor := tests.As(t, client, models.RoleEditor)

	for _, traced := range []struct {
		name string
		run  func()
		want []string
	}{
		{"an export", func() {
			halogentest.ExportRows(t, editor, "/admin/forge/posts", halogentest.ExportChoice{Columns: []string{"title"}})
		}, []string{"authorize posts export", "query posts export"}},
		{"a reorder", func() {
			editor.From("/admin/forge/categories").PostJSON("/admin/forge/categories/reorderings", map[string]any{
				"keys": []string{"opinion", "news", "releases", "industry", "tutorials", "databases", "web"},
			}).AssertRedirect("/admin/forge/categories")
		}, []string{"authorize categories reorder", "query categories reorder", "write categories reorder"}},
		{"a global search", func() {
			editor.Get("/admin/forge/global-search?search=WebAssembly").AssertOK()
		}, []string{"query posts global_search"}},
	} {
		recorder.Reset()
		traced.run()
		stages := stagesOf(t, recorder)
		for _, want := range traced.want {
			if !slices.Contains(stages, want) {
				t.Errorf("%s has the stages %v, without %q", traced.name, stages, want)
			}
		}
	}
}

func TestAnImportedRowsStagesNameTheImport(t *testing.T) {
	client, recorder := traced(t)
	ctx := client.Context()
	moderator, err := model.Query[models.User]().WhereEq("role", models.RoleModerator).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	importRow := func(name string) []string {
		recorder.Reset()
		outcome, err := halogentest.ImportRow(t, ctx, "admin", "forge", "subscribers", &moderator, [][2]string{{"Email", "carl@example.com"}, {"First name", name}}, nil)
		if err != nil || outcome != halogentest.ImportOutcomeImported() {
			t.Fatalf("%s's row is %v, %v", name, outcome, err)
		}

		return stagesOf(t, recorder)
	}

	want := []string{"query subscribers import", "authorize subscribers import", "validate subscribers import", "write subscribers import"}
	if stages := importRow("Carl"); !slices.Equal(stages, want) {
		t.Errorf("a new reader's row has the stages %v, want %v", stages, want)
	}
	if stages := importRow("Karl"); !slices.Equal(stages, want) {
		t.Errorf("a known reader's row has the stages %v, want %v", stages, want)
	}
}

func spanNames(spans []sdktrace.ReadOnlySpan) []string {
	var named []string
	for _, span := range spans {
		named = append(named, span.Name())
	}

	return named
}
