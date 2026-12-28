package halogentest

import (
	"encoding/json/v2"
	"fmt"
	"net/http"
	"os"
	"reflect"
	"slices"
	"testing"
	"time"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

type story struct {
	ID          int64      `json:"id"`
	Title       string     `json:"title"`
	Published   bool       `json:"published"`
	PublishedAt *time.Time `json:"published_at"`
	Words       int        `json:"words"`
	Pinned      bool       `json:"pinned"`
	Featured    bool       `json:"featured"`
}

// The date shows only while the story is published, a title is fixed once created, a published story locks the words,
// and each of two flags hides the other.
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

// The other fields of a speaker's item hide and disable some of its fields.
const meetupForm = `[
	{ "component": "TextInput", "name": "title" },
	{ "component": "Section", "children": [{
		"component": "Repeater",
		"name": "speakers",
		"minItems": 1,
		"children": [
			{ "component": "TextInput", "name": "name" },
			{ "component": "Grid", "children": [
				{ "component": "Toggle", "name": "remote", "default": true },
				{ "component": "TextInput", "name": "fee", "type": "number" }
			] },
			{ "component": "TextInput", "name": "link", "visibleWhen": { "op": "isTrue", "field": "remote" } },
			{ "component": "TextInput", "name": "room", "disabledWhen": { "op": "isTrue", "field": "remote" } }
		]
	}] },
	{ "component": "Builder", "name": "sections", "blocks": [
		{ "name": "sponsor", "children": [
			{ "component": "TextInput", "name": "title", "maxLength": 80 },
			{ "component": "FileUpload", "name": "logo" }
		] },
		{ "name": "story", "children": [{ "component": "Select", "name": "post_id", "hiddenOn": ["create"] }] }
	] }
]`

func decoded[T any](t *testing.T, source string) T {
	t.Helper()
	var value T
	if err := json.Unmarshal([]byte(source), &value); err != nil {
		t.Fatal(err)
	}

	return value
}

func started(t *testing.T, components string, operation schema.Operation, record string) *formState {
	t.Helper()
	var values map[string]any
	if record != "" {
		values = decoded[map[string]any](t, record)
	}
	state, err := newFormState(decoded[[]any](t, components), operation, values)
	if err != nil {
		t.Fatal(err)
	}

	return state
}

func TestAFieldOfAListsItemsIsFoundByItsPathAlone(t *testing.T) {
	components := decoded[[]any](t, meetupForm)
	if field := findField(components, "speakers.fee"); field["type"] != "number" {
		t.Errorf("speakers.fee is %v", field)
	}
	if field := findField(components, "sections.sponsor.title"); field["maxLength"] != 80.0 {
		t.Errorf("sections.sponsor.title is %v", field)
	}
	for _, missing := range []string{"fee", "logo", "speakers.logo", "sections.title", "sections.story.title", "title.name"} {
		if field := findField(components, missing); field != nil {
			t.Errorf("%s is %v", missing, field)
		}
	}
	var paths []string
	fieldPaths(components, "", &paths)
	want := []string{
		"title", "speakers", "speakers.name", "speakers.remote", "speakers.fee", "speakers.link", "speakers.room",
		"sections", "sections.sponsor.title", "sections.sponsor.logo", "sections.story.post_id",
	}
	if !slices.Equal(paths, want) {
		t.Errorf("the form's fields are %v, not %v", paths, want)
	}
}

func TestAListsItemsStartAndSubmitAsTheirOwnFieldsDo(t *testing.T) {
	for _, test := range []struct {
		operation    schema.Operation
		record, want string
	}{
		{schema.OperationCreate, "", `{
			"title": "",
			"speakers": [{ "name": "", "remote": true, "fee": null, "link": "", "room": "" }],
			"sections": []
		}`},
		{schema.OperationEdit, `{
			"title": "Go night",
			"speakers": [{ "id": 4, "name": "Ann", "remote": false, "fee": "50" }, "broken"],
			"sections": [{ "type": "sponsor", "data": { "title": null } }, { "type": "gone", "data": { "title": null } }]
		}`, `{
			"title": "Go night",
			"speakers": [{ "id": 4, "name": "Ann", "remote": false, "fee": 50, "link": "", "room": "" }, "broken"],
			"sections": [
				{ "type": "sponsor", "data": { "title": "", "logo": null } },
				{ "type": "gone", "data": { "title": null } }
			]
		}`},
	} {
		got := started(t, meetupForm, test.operation, test.record).submitted
		if want := decoded[map[string]any](t, test.want); !reflect.DeepEqual(got, want) {
			t.Errorf("the %s form submits %v, not %v", test.operation, got, want)
		}
	}
}

func TestAFieldOfAListsItemsIsHiddenAndDisabledOverItsItemsValues(t *testing.T) {
	for record, want := range map[string][2]bool{
		`{ "speakers": [{ "remote": false }] }`:                     {true, false},
		`{ "speakers": [{ "remote": true }] }`:                      {false, true},
		`{ "speakers": [{ "remote": false }, { "remote": true }] }`: {false, false},
		`{ "speakers": [] }`:                                        {false, true},
	} {
		state := started(t, meetupForm, schema.OperationEdit, record)
		if got := [2]bool{state.isHidden("speakers.link"), state.isDisabled("speakers.room")}; got != want {
			t.Errorf("%s hides the link and disables the room as %v, not %v", record, got, want)
		}
	}
	if !started(t, meetupForm, schema.OperationCreate, "").isHidden("sections.story.post_id") {
		t.Error("the create page shows a block's field that HiddenOn hides there")
	}
	if started(t, meetupForm, schema.OperationEdit, "").isHidden("sections.story.post_id") {
		t.Error("the edit page hides a block's field that it shows")
	}
}

func TestAFieldOfAListsItemsReadsTheFormsAroundIt(t *testing.T) {
	form := `[
		{ "component": "Toggle", "name": "online" },
		{ "component": "Repeater", "name": "rooms", "children": [
			{ "component": "TextInput", "name": "floor", "hiddenWhen": { "op": "isTrue", "field": "../online" } },
			{ "component": "Repeater", "name": "seats", "children": [
				{ "component": "TextInput", "name": "row", "disabledWhen": { "op": "isTrue", "field": "../../online" } }
			] }
		] }
	]`
	for _, online := range []bool{true, false} {
		state := started(t, form, schema.OperationEdit, fmt.Sprintf(`{ "online": %t, "rooms": [{ "seats": [{}] }] }`, online))
		if got := [2]bool{state.isHidden("rooms.floor"), state.isDisabled("rooms.seats.row")}; got != [2]bool{online, online} {
			t.Errorf("a meetup whose online is %t hides the floor and disables the row as %v", online, got)
		}
	}
}

func TestAListThatThePageHidesOrDisablesDoesSoToItsItemsFields(t *testing.T) {
	state := started(t, `[
		{ "component": "Repeater", "name": "speakers", "hiddenOn": ["create"], "children": [{ "component": "TextInput", "name": "name" }] },
		{ "component": "Repeater", "name": "hosts", "disabled": true, "children": [{ "component": "TextInput", "name": "name" }] }
	]`, schema.OperationCreate, "")
	if !state.isHidden("speakers.name") || state.isHidden("hosts.name") || !state.isDisabled("hosts.name") || len(state.submitted) > 0 {
		t.Errorf("the hidden speakers and the disabled hosts submit %v", state.submitted)
	}
}

func TestAnEditorAndASliderStartAsTheBrowsersFormStoreGivesThem(t *testing.T) {
	const components = `[
		{ "component": "MarkdownEditor", "name": "body" },
		{ "component": "RichEditor", "name": "story", "json": true },
		{ "component": "CodeEditor", "name": "snippet", "nullable": true },
		{ "component": "Slider", "name": "discount", "minValue": 5, "maxValue": 30 },
		{ "component": "Slider", "name": "ages", "minValue": 0, "maxValue": 99, "range": true },
		{ "component": "TreeSelect", "name": "category_id", "default": "" }
	]`
	want := map[string]any{"body": "", "story": nil, "snippet": nil, "discount": 5.0, "ages": []any{0.0, 99.0}, "category_id": nil}
	if got := started(t, components, schema.OperationCreate, "").submitted; !reflect.DeepEqual(got, want) {
		t.Errorf("the create form submits %v, not %v", got, want)
	}
	edit := started(t, components, schema.OperationEdit, `{ "discount": "12.5", "ages": ["18", 65] }`).submitted
	if want := []any{18.0, 65.0}; edit["discount"] != 12.5 || !reflect.DeepEqual(edit["ages"], want) {
		t.Errorf("the edit form submits %v", edit)
	}
}

func TestATranslatableFieldStartsWithItsMapOfLocales(t *testing.T) {
	const components = `[{ "component": "TextInput", "name": "summary", "translatable": true, "nullable": true }]`
	if got := started(t, components, schema.OperationCreate, "").submitted["summary"]; !reflect.DeepEqual(got, map[string]any{}) {
		t.Errorf("the create form submits the summary %#v", got)
	}
	edit := started(t, components, schema.OperationEdit, `{ "summary": { "en": "Soft linen" } }`).submitted["summary"]
	if want := map[string]any{"en": "Soft linen"}; !reflect.DeepEqual(edit, want) {
		t.Errorf("the edit form submits the summary %#v", edit)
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
