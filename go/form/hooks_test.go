package form_test

import (
	"context"
	"encoding/json/jsontext"
	"reflect"
	"strings"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestTheStateHooksRunAroundTheFieldsOwnInOrder(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title).
				AfterStateHydrated(strings.ToUpper).
				FormatStateFunc(func(state any) any { return state.(string) + "!" }).
				DehydrateStateFunc(func(state any) any { return strings.TrimSuffix(state.(string), "!") }).
				MutateDehydratedStateFunc(strings.ToLower).
				Default("draft"),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	input := bound.Inputs[0]
	shown, err := input.Format(jsontext.Value(`"Rust"`))
	if err != nil || string(shown) != `"RUST!"` {
		t.Errorf("the record's title shows as %s (%v)", shown, err)
	}
	if string(input.Default) != `"DRAFT"` {
		t.Errorf("the create page starts with %s", input.Default)
	}
	if got := input.Clean(context.Background(), " RUST! "); got != "RUST" {
		t.Errorf("the state dehydrates to %v", got)
	}
	column := reflect.New(reflect.TypeFor[string]()).Elem()
	if err := input.Dehydrate(reflect.ValueOf("RUST"), column); err != nil || column.String() != "rust" {
		t.Errorf("the form writes %q (%v)", column.String(), err)
	}
}

func TestAStateHookOfAnotherTypeThanItsColumnsKeepsThePanelFromBooting(t *testing.T) {
	_, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.Words).AfterStateHydrated(func(words string) string { return words }))
	})
	if want := "AfterStateHydrated takes the type string, which isn't its column's type, int"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the panel boots with %v, not %q", err, want)
	}
	_, err = bindIssue(t, func(i *issue) *form.Form {
		return form.New(form.NewTagsInput(&i.Channels).DehydrateStateFunc(func(state any) any { return state }))
	})
	if want := "the channels field's DehydrateStateFunc can't change its list"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the panel boots with %v, not %q", err, want)
	}
}

func TestAFieldVisibleOnAPageIsHiddenAndNeverWrittenOnTheOthers(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.Title).VisibleOn(schema.OperationCreate).HiddenOn(schema.OperationCreate, schema.OperationView))
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := component(t, bound, 0)["hiddenOn"]; !reflect.DeepEqual(got, []any{"create", "edit", "view"}) {
		t.Errorf("the field hides on %v", got)
	}
	bound, err = bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.Title).VisibleOn(schema.OperationEdit))
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := component(t, bound, 0)["hiddenOn"]; !reflect.DeepEqual(got, []any{"create", "view"}) {
		t.Errorf("the field hides on %v", got)
	}
	if input := bound.Inputs[0]; input.Writes(schema.OperationCreate) || !input.Writes(schema.OperationEdit) {
		t.Errorf("the field writes on %v", input.Unwritten)
	}
}

func TestAFormDisabledWhenAnExpressionHoldsResolvesItOverItsFields(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.Title)).DisabledWhen(form.Field(&s.Published).IsTrue())
	})
	if err != nil {
		t.Fatal(err)
	}
	if bound.DisabledWhen == nil || !bound.DisabledWhen.Evaluate(map[string]any{"published": true}) || bound.DisabledWhen.Evaluate(map[string]any{"published": false}) {
		t.Errorf("the form is disabled when %v", bound.DisabledWhen)
	}
	_, err = bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.Title)).DisabledWhen(form.Field(new(bool)).IsTrue())
	})
	if err == nil || !strings.Contains(err.Error(), "the form's DisabledWhen") {
		t.Errorf("a DisabledWhen over no field boots with %v", err)
	}
}

func TestAComponentsOwnTextsReadInEachRequest(t *testing.T) {
	catalog := i18n.NewCatalog("forge", "unit", "note").
		Messages("en", []byte(`{"unit": "words", "note": "Readers see it first."}`)).
		Messages("vi", []byte(`{"unit": "chữ", "note": "Độc giả thấy nó trước."}`))
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewSection("Summary").Description(catalog.Label("note")).Schema(form.NewTextInput(&s.Status)),
			form.NewTextInput(&s.Title).Suffix(catalog.Label("unit")).Prefix("~").
				AfterLabel(form.NewTextSlot(catalog.Label("note")).PrefixIcon(schema.IconInfo)).AfterLabel(form.NewTextSlot("Required")),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := component(t, bound, 1)["suffix"]; got != "words" {
		t.Errorf("the suffix at boot is %v", got)
	}
	adjusted, err := bind.Adjust(i18n.WithLocale(context.Background(), "vi"), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	bound.Schema = adjusted
	if section := component(t, bound, 0); section["description"] != "Độc giả thấy nó trước." {
		t.Errorf("the section in vi is %v", section)
	}
	if title := component(t, bound, 1); title["suffix"] != "chữ" || title["prefix"] != "~" {
		t.Errorf("the title in vi is %v", title)
	}
	want := []any{
		map[string]any{"type": "text", "text": "Độc giả thấy nó trước.", "icon": "info"},
		map[string]any{"type": "text", "text": "Required"},
	}
	if slots := component(t, bound, 1)["afterLabel"]; !reflect.DeepEqual(slots, want) {
		t.Errorf("the title's slots in vi are %v", slots)
	}
}

func TestATabsBadgeAndABlocksGroupReadInEachRequest(t *testing.T) {
	type quote struct {
		Text string `json:"text"`
	}
	type block struct {
		Type string         `json:"type"`
		Data jsontext.Value `json:"data"`
	}
	type page struct {
		ID     int64            `json:"id"`
		Slug   string           `json:"slug"`
		Blocks db.JSON[[]block] `json:"blocks"`
	}
	catalog := i18n.NewCatalog("forge", "beta", "text").
		Messages("en", []byte(`{"beta": "Beta", "text": "Text"}`)).
		Messages("vi", []byte(`{"beta": "Thử nghiệm", "text": "Văn bản"}`))
	probe, p := bind.NewProbe[page]()
	bound, err := form.New(
		form.NewTabs().
			Tab(form.NewTab("Address").Badge(catalog.Label("beta")).Schema(form.NewTextInput(&p.Slug))).
			Tab(form.NewTab("Content").Badge("3").Schema(form.NewBuilder(&p.Blocks).
				Block(form.NewBuilderBlock("quote", func(q *quote) []form.Component {
					return []form.Component{form.NewTextInput(&q.Text)}
				}).Group(catalog.Label("text"))))),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	shown := func(locale string) []any {
		adjusted, err := bind.Adjust(i18n.WithLocale(context.Background(), locale), bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		tabs := component(t, bind.Form{Schema: adjusted}, 0)["children"].([]any)
		address, content := tabs[0].(map[string]any), tabs[1].(map[string]any)
		builder := content["children"].([]any)[0].(map[string]any)

		return []any{address["badge"], content["badge"], builder["blocks"].([]any)[0].(map[string]any)["group"]}
	}
	if got := shown("en"); !reflect.DeepEqual(got, []any{"Beta", "3", "Text"}) {
		t.Errorf("the badges and the group in en are %v", got)
	}
	if got := shown("vi"); !reflect.DeepEqual(got, []any{"Thử nghiệm", "3", "Văn bản"}) {
		t.Errorf("the badges and the group in vi are %v", got)
	}
}

func TestAListsItemsReadInEachRequest(t *testing.T) {
	type speaker struct {
		Name string `json:"name"`
	}
	type block struct {
		Type string         `json:"type"`
		Data jsontext.Value `json:"data"`
	}
	type page struct {
		ID       int64              `json:"id"`
		Speakers db.JSON[[]speaker] `json:"speakers"`
		Blocks   db.JSON[[]block]   `json:"blocks"`
	}
	catalog := i18n.NewCatalog("forge", "name").
		Messages("en", []byte(`{"name": "Name"}`)).
		Messages("vi", []byte(`{"name": "Tên"}`))
	probe, p := bind.NewProbe[page]()
	named := func(s *speaker) []form.Component {
		return []form.Component{form.NewSection("Profile").Schema(form.NewTextInput(&s.Name).Label(catalog.Label("name")))}
	}
	bound, err := form.New(
		form.NewRepeater(&p.Speakers).Schema(named).Table(form.NewTableColumn(catalog.Label("name"))),
		form.NewBuilder(&p.Blocks).Block(form.NewBuilderBlock("speaker", named)),
	).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	for locale, want := range map[string]string{"en": "Name", "vi": "Tên"} {
		ctx := bind.WithFormDefaults(i18n.WithLocale(context.Background(), locale), bind.FormDefaults{LiveValidation: true})
		adjusted, err := bind.Adjust(ctx, bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		shown := bind.Form{Schema: adjusted}
		repeater := component(t, shown, 0)
		builder := component(t, shown, 1)["blocks"].([]any)[0].(map[string]any)
		for list, items := range map[string]map[string]any{"repeater": repeater, "builder": builder} {
			section := items["children"].([]any)[0].(map[string]any)
			name := section["children"].([]any)[0].(map[string]any)
			if name["label"] != want || name["liveValidation"] != true {
				t.Errorf("the %s's field in %s is %v", list, locale, name)
			}
		}
		if header := repeater["table"].([]any)[0].(map[string]any); header["label"] != want {
			t.Errorf("the repeater's table in %s is headed %v", locale, header)
		}
		if builder["label"] != "Speaker" {
			t.Errorf("the block in %s is %v", locale, builder["label"])
		}
	}
}

func TestAValidationMessageAndItsAttributeReadInEachRequest(t *testing.T) {
	catalog := i18n.NewCatalog("forge", "headline", "headline_needed").
		Messages("en", []byte(`{"headline": "headline", "headline_needed": "Write a headline."}`)).
		Messages("vi", []byte(`{"headline": "tiêu đề", "headline_needed": "Hãy viết tiêu đề."}`))
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTextInput(&s.Title).Required().
			ValidationAttribute(catalog.Label("headline")).
			ValidationMessage(form.RuleKindRequired, catalog.Label("headline_needed")).
			ValidationMessage(form.RuleKindMaxLength, "Keep it short."))
	})
	if err != nil {
		t.Fatal(err)
	}
	for locale, want := range map[string][]string{
		"en": {"headline", "Write a headline.", "Keep it short."},
		"vi": {"tiêu đề", "Hãy viết tiêu đề.", "Keep it short."},
	} {
		ctx := i18n.WithLocale(context.Background(), locale)
		title := bound.Inputs[0]
		messages := title.MessagesIn(ctx)
		if got := []string{title.AttributeIn(ctx), messages["required"], messages["max"]}; !reflect.DeepEqual(got, want) {
			t.Errorf("the title's messages in %s are %q", locale, got)
		}
	}
}

func TestTheTextsOfACatalogAndThePanelsDefaultsReadInEachRequest(t *testing.T) {
	catalog := i18n.NewCatalog("forge", "headline").
		Messages("en", []byte(`{"headline": "Headline"}`)).
		Messages("vi", []byte(`{"headline": "Tiêu đề"}`))
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title).Label(catalog.Label("headline")).Placeholder(catalog.Label("headline")),
			form.NewDateTimePicker(&s.PublishedAt),
			form.NewDateTimePicker(&s.PublishedAt).Seconds().HiddenOn(schema.OperationCreate, schema.OperationEdit),
			form.NewTextInput(&s.Status).WithoutLiveValidation(),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := component(t, bound, 0)["label"]; got != "Headline" {
		t.Errorf("the label at boot is %v", got)
	}
	vietnamese := bind.WithFormDefaults(i18n.WithLocale(context.Background(), "vi"), bind.FormDefaults{WithoutSeconds: true, LiveValidation: true})
	adjusted, err := bind.Adjust(vietnamese, bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	bound.Schema = adjusted
	title, picker, seconds, status := component(t, bound, 0), component(t, bound, 1), component(t, bound, 2), component(t, bound, 3)
	if title["label"] != "Tiêu đề" || title["placeholder"] != "Tiêu đề" || title["liveValidation"] != true {
		t.Errorf("the title in vi is %v", title)
	}
	if picker["withoutSeconds"] != true || seconds["withoutSeconds"] != nil || status["liveValidation"] != nil {
		t.Errorf("the panel's defaults give %v, %v and %v", picker, seconds, status)
	}
	if got := bound.Inputs[0].AttributeIn(vietnamese); got != "tiêu đề" {
		t.Errorf("the title's messages name it %q", got)
	}
}
