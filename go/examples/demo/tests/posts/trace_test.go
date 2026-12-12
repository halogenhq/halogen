package posts

import (
	"slices"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.opentelemetry.io/otel/attribute"
	sdktrace "go.opentelemetry.io/otel/sdk/trace"
	"go.opentelemetry.io/otel/sdk/trace/tracetest"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestASavesStagesEachTakeASpanThatNamesTheResourceAndTheSave(t *testing.T) {
	recorder := tracetest.NewSpanRecorder()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.TracerProvider = sdktrace.NewTracerProvider(sdktrace.WithSpanProcessor(recorder))
	}))
	ctx := client.Context()
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	recorder.Reset()

	editor.WithoutRedirects().From("/admin/forge/posts/5/edit").
		PatchJSON("/admin/forge/posts/5", map[string]any{"title": "Tracing the save"}).
		AssertFound()
	if post := postWithID(t, ctx, 5); post.Title != "Tracing the save" {
		t.Fatalf("the save left the title %q", post.Title)
	}

	spans := recorder.Ended()
	stages := map[string]sdktrace.ReadOnlySpan{}
	for _, span := range spans {
		switch span.Name() {
		case "halogen.authorize", "halogen.validate", "halogen.write", "halogen.query":
			stages[span.Name()] = span
			want := []attribute.KeyValue{attribute.String("halogen.resource", "posts"), attribute.String("halogen.action", "update")}
			if !slices.Equal(span.Attributes(), want) {
				t.Errorf("%s has the attributes %v, not the resource's and the action's alone", span.Name(), span.Attributes())
			}
		}
	}
	for _, stage := range []string{"halogen.authorize", "halogen.validate", "halogen.write", "halogen.query"} {
		if stages[stage] == nil {
			t.Errorf("the save has no %s span", stage)
		}
	}
	// The record's update runs under the write's span.
	write := stages["halogen.write"]
	if write != nil && !slices.ContainsFunc(spans, func(span sdktrace.ReadOnlySpan) bool {
		return span.Parent().SpanID() == write.SpanContext().SpanID() &&
			slices.Contains(span.Attributes(), attribute.String("db.collection.name", "posts"))
	}) {
		t.Errorf("no query of the posts runs under the write's span: %v", spanNames(spans))
	}
}

// spanNames returns the names of spans.
func spanNames(spans []sdktrace.ReadOnlySpan) []string {
	var named []string
	for _, span := range spans {
		named = append(named, span.Name())
	}

	return named
}
