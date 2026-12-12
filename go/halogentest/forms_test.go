package halogentest

import (
	"encoding/json/v2"
	"fmt"
	"net/http"
	"os"
	"reflect"
	"testing"
	"time"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// story is a post with the fields whose states the form's assertions read.
type story struct {
	ID          int64      `json:"id"`
	Title       string     `json:"title"`
	Published   bool       `json:"published"`
	PublishedAt *time.Time `json:"published_at"`
	Words       int        `json:"words"`
	Pinned      bool       `json:"pinned"`
	Featured    bool       `json:"featured"`
}

// storyForm returns the components of a story's form: a publication date shown only while the
// story is published, a title fixed once created, a word count that a published story locks, and
// two flags that hide each other.
func storyForm(t *testing.T) []any {
	t.Helper()
	probe, s := bind.NewProbe[story]()
	var components []any
	for _, built := range []*form.Form{
		form.New(
			form.NewTextInput(&s.Title).DisabledOn(schema.OperationEdit),
			form.NewToggle(&s.Published),
			form.NewDateTimePicker(&s.PublishedAt).VisibleWhen(form.Field(&s.Published).IsTrue()),
			form.NewTextInput(&s.Words).DisabledWhen(form.Field(&s.Published).IsTrue()).Default(0),
		),
		// A form refuses two fields that hide each other, so each binds
		// alone, and the kit reads the page they make as a browser would.
		form.New(form.NewToggle(&s.Pinned).HiddenWhen(form.Field(&s.Featured).IsTrue())),
		form.New(form.NewToggle(&s.Featured).HiddenWhen(form.Field(&s.Pinned).IsTrue())),
	} {
		bound, err := built.BindForm(probe)
		if err != nil {
			t.Fatal(err)
		}
		encoded, err := json.Marshal(bound.Schema.Components)
		if err != nil {
			t.Fatal(err)
		}
		var decoded []any
		if err := json.Unmarshal(encoded, &decoded); err != nil {
			t.Fatal(err)
		}
		components = append(components, decoded...)
	}

	return components
}

// formPage returns an Inertia response with the contract's edit page of a story, whose record is
// record and whose errors prop is errors.
func formPage(t *testing.T, record, errors map[string]any) *webtest.Response {
	t.Helper()
	data, err := os.ReadFile("../../conformance/contract/v1/resources-edit-props.json")
	if err != nil {
		t.Fatal(err)
	}
	var presence struct {
		Document map[string]any `json:"document"`
	}
	if err := json.Unmarshal(data, &presence); err != nil {
		t.Fatal(err)
	}
	props := presence.Document
	props["resource"].(map[string]any)["form"].(map[string]any)["components"] = storyForm(t)
	props["record"] = record
	if errors != nil {
		props["errors"] = errors
	}
	body, err := json.Marshal(map[string]any{"component": "Halogen/Resources/Edit", "props": props, "url": "/admin/stories/1/edit", "version": "1"})
	if err != nil {
		t.Fatal(err)
	}

	return &webtest.Response{Status: http.StatusOK, Header: http.Header{"X-Inertia": {"true"}}, Body: string(body)}
}

// recorder is a test that keeps the failures that it is told of.
type recorder struct {
	testing.TB
	failures []string
}

func (r *recorder) Helper() {}

func (r *recorder) Errorf(format string, args ...any) {
	r.failures = append(r.failures, fmt.Sprintf(format, args...))
}

func TestAFormPagesFieldsAreHiddenAndDisabledAsTheirExpressionsSettleOverTheRecord(t *testing.T) {
	draft := ReadFormPage(t, formPage(t, map[string]any{"title": "Rust", "published": false, "published_at": nil, "words": 900}, nil))
	draft.AssertFormFieldExists("published_at").
		AssertFormFieldDoesNotExist("slug").
		AssertFormFieldHidden("published_at").
		AssertFormFieldDisabled("title").
		AssertFormFieldEnabled("words").
		AssertHasNoFormErrors()
	if got, want := draft.Submitted(), map[string]any{"published": false, "words": 900.0, "pinned": false, "featured": false}; !reflect.DeepEqual(got, want) {
		t.Errorf("the draft's form submits %v, not %v", got, want)
	}

	published := ReadFormPage(t, formPage(t, map[string]any{"title": "Rust", "published": true, "published_at": "2026-12-01T09:00:00Z", "words": 900}, nil))
	published.AssertFormFieldVisible("published_at").AssertFormFieldDisabled("words")
	if got, want := published.Submitted(), map[string]any{"published": true, "published_at": "2026-12-01T09:00:00Z", "pinned": false, "featured": false}; !reflect.DeepEqual(got, want) {
		t.Errorf("the published story's form submits %v, not %v", got, want)
	}
}

func TestTwoFieldsThatHideEachOtherNeverSettleAndAreDisabled(t *testing.T) {
	page := ReadFormPage(t, formPage(t, map[string]any{"pinned": true, "featured": true}, nil))
	page.AssertFormFieldDisabled("pinned").AssertFormFieldDisabled("featured")
}

func TestAFormPageReportsTheErrorsThatItShowsAndThoseItLacks(t *testing.T) {
	recorded := &recorder{TB: t}
	page := ReadFormPage(recorded, formPage(t, map[string]any{"title": ""}, map[string]any{"title": "The title field is required."}))
	page.AssertHasFormErrors("title").AssertHasFormErrors("words").AssertHasNoFormErrors().AssertFormFieldReadOnly("title")
	want := []string{
		"the page Halogen/Resources/Edit at : want the form to have an error on words, but it has errors on [title]",
		"the page Halogen/Resources/Edit at : want the form to have no errors, but it has errors on [title]",
		"the page Halogen/Resources/Edit at : want the form's field title to be read-only, but it isn't",
	}
	if !reflect.DeepEqual(recorded.failures, want) {
		t.Errorf("the page reports\n%q\nnot\n%q", recorded.failures, want)
	}
}

func TestANumberInputStartsWithTheNumberThatItsTextHolds(t *testing.T) {
	for text, want := range map[string]any{"": nil, " 42 ": 42.0, "1.5": 1.5, "12abc": "12abc", "9007199254740993": "9007199254740993"} {
		if got := numberValue(text); got != want {
			t.Errorf("%q starts as %v, not %v", text, got, want)
		}
	}
}

func TestALiveFieldsChangeSendsTheFormsStateAndReadsWhatItsHookSet(t *testing.T) {
	var sent map[string]any
	browser := webtest.New(t, http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost || r.URL.Path != "/admin/stories/form-state" {
			http.NotFound(w, r)
			return
		}
		if err := json.UnmarshalRead(r.Body, &sent); err != nil {
			t.Fatal(err)
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = w.Write([]byte(`{"state":{"words":120,"published_at":null},"fields":{"words":{"required":true}}}`))
	}))

	stories := ResourceAt("/admin/stories/")
	stories.FormState(map[string]any{"title": "Rust"}).Record(5).Set("published", true).Send(t, browser).
		AssertSet("words", 120).
		AssertSet("published_at", nil).
		AssertNotSet("title")
	want := map[string]any{"action": "update", "key": "5", "field": "published", "state": map[string]any{"title": "Rust", "published": true}}
	if !reflect.DeepEqual(sent, want) {
		t.Errorf("the change sends %v, not %v", sent, want)
	}
}

func TestAFormActionSendsTheFormsStateAndReadsWhatItDid(t *testing.T) {
	var sent map[string]any
	browser := webtest.New(t, http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Method != http.MethodPost || r.URL.Path != "/admin/stories/form-actions/publish-now" {
			http.NotFound(w, r)
			return
		}
		sent = nil
		if err := json.UnmarshalRead(r.Body, &sent); err != nil {
			t.Fatal(err)
		}
		w.Header().Set("Content-Type", "application/json")
		_, _ = w.Write([]byte(`{"state":{"published":true},"notification":{"status":"success","title":"Published"},"redirect":"/admin/stories/5"}`))
	}))

	stories := ResourceAt("/admin/stories")
	stories.FormAction("publish-now", map[string]any{"title": "Rust"}).Record(5).Send(t, browser).
		AssertSet("published", true).
		AssertNotSet("title").
		AssertNotification(schema.StatusSuccess, "Published").
		AssertRedirect("/admin/stories/5")
	want := map[string]any{"action": "update", "key": "5", "state": map[string]any{"title": "Rust"}}
	if !reflect.DeepEqual(sent, want) {
		t.Errorf("the run sends %v, not %v", sent, want)
	}

	stories.FormAction("publish-now", nil).Send(t, browser)
	if sent["action"] != "create" || sent["key"] != nil {
		t.Errorf("a run on the create form sends %v", sent)
	}
	if status := stories.FormAction("waive-fee", nil).Send(t, browser).Response.Status; status != http.StatusNotFound {
		t.Errorf("a refused run answers %d, which a test reads", status)
	}
}

func TestAWriteFromAFormPageIsAnInertiaVisitAndAJSONOneOtherwise(t *testing.T) {
	var headers []http.Header
	browser := webtest.New(t, http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		headers = append(headers, r.Header.Clone())
		w.Header().Set("Content-Type", "application/json")
		w.WriteHeader(http.StatusUnprocessableEntity)
		_, _ = w.Write([]byte(`{"message":"The title field is required.","errors":{"title":["The title field is required."]}}`))
	}))

	stories := ResourceAt("/admin/stories")
	stories.Store(t, browser, map[string]any{"title": ""}).AssertUnprocessable()
	stories.Update(t, browser, "a b", map[string]any{"title": ""}).AssertUnprocessable()
	if len(headers) != 2 || headers[0].Get("Accept") != "application/json" || headers[1].Get("X-Inertia") != "" {
		t.Errorf("the writes send %v", headers)
	}
}
