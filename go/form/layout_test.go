package form_test

import (
	"context"
	"encoding/json/v2"
	"reflect"
	"slices"
	"strings"
	"testing"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

func TestAFieldFilledOnCreateLeavesItsLayoutAndSiblingsInTheForm(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewSection("Story").Schema(
			form.NewHidden(&s.AuthorID).FillOnCreateFunc(func(context.Context) (int64, error) { return 3, nil }),
			form.NewTextInput(&s.Title),
		))
	})
	if err != nil {
		t.Fatal(err)
	}
	if len(bound.Inputs) != 2 || bound.Inputs[0].FillOnCreate == nil {
		t.Fatal("the server must still fill the author")
	}
	if len(bound.Schema.Components) != 1 || bound.Schema.Components[0].Component != "Section" {
		t.Fatalf("expected the Story section, got %v", bound.Schema.Components)
	}
	var children []schema.Component
	if err := json.Unmarshal(bound.Schema.Components[0].Props["children"], &children); err != nil {
		t.Fatal(err)
	}
	if len(children) != 1 || string(children[0].Props["name"]) != `"title"` {
		t.Errorf("the section should send only the title, got %v", children)
	}
}

func TestALayoutHidesItsFieldsWhereItHides(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewToggle(&s.Published),
			form.NewSection("Publishing").
				HiddenOn(schema.OperationCreate).
				VisibleWhen(form.Field(&s.Published).IsTrue()).
				Schema(
					form.NewGroup().
						HiddenWhen(form.Field(&s.Status).Eq("archived")).
						Schema(form.NewDateTimePicker(&s.PublishedAt).
							HiddenOn(schema.OperationView).
							VisibleWhen(form.Field(&s.Words).GT(0))),
				),
		)
	})
	if err != nil {
		t.Fatal(err)
	}

	got, err := json.Marshal(bound.Schema.Components[1])
	if err != nil {
		t.Fatal(err)
	}
	published := `{"op":"isTrue","field":"published"}`
	archived := `{"op":"eq","field":"status","value":"archived"}`
	want := `{"component":"Section","heading":"Publishing","hiddenOn":["create"],"visibleWhen":` + published + `,"children":[` +
		`{"component":"Group","hiddenOn":["create"],"visibleWhen":` + published + `,"hiddenWhen":` + archived + `,"children":[` +
		`{"component":"DateTimePicker","name":"published_at","label":"Published at","required":false,"inputWidth":"10rem",` +
		`"hiddenOn":["view","create"],` +
		`"visibleWhen":{"op":"and","exprs":[{"op":"gt","field":"words","than":{"value":0}},` + published + `]},` +
		`"hiddenWhen":` + archived + `}]}]}`
	if !equalJSON(t, got, want) {
		t.Errorf("the section is\n%s\nnot\n%s", got, want)
	}

	picker := bound.Inputs[1]
	if picker.Writes(schema.OperationCreate) || !picker.Writes(schema.OperationEdit) {
		t.Error("the picker is written on the create page, or not on the edit page")
	}
	conditions, err := json.Marshal(picker.Conditions)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(conditions), `"op":"and"`) || !strings.Contains(string(conditions), `"archived"`) {
		t.Errorf("the picker's conditions are %s", conditions)
	}
}

func TestEachConditionOfALayoutMustHold(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewCallout("Live").
			VisibleWhen(form.Field(&s.Published).IsTrue()).
			VisibleWhen(form.Field(&s.Words).GT(0)).
			HiddenWhen(form.Field(&s.Status).Eq("archived")).
			HiddenWhen(form.Field(&s.Status).Eq("draft")))
	})
	if err != nil {
		t.Fatal(err)
	}

	got, err := json.Marshal(bound.Schema.Components[0])
	if err != nil {
		t.Fatal(err)
	}
	want := `{"component":"Callout","heading":"Live",` +
		`"visibleWhen":{"op":"and","exprs":[{"op":"isTrue","field":"published"},{"op":"gt","field":"words","than":{"value":0}}]},` +
		`"hiddenWhen":{"op":"or","exprs":[{"op":"eq","field":"status","value":"archived"},{"op":"eq","field":"status","value":"draft"}]}}`
	if !equalJSON(t, got, want) {
		t.Errorf("the callout is\n%s\nnot\n%s", got, want)
	}
}

func TestAFormRefusesTwoFieldsOfOneColumnAcrossItsLayouts(t *testing.T) {
	_, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTabs().
				Tab(form.NewTab("Content").Schema(form.NewTextInput(&s.Title))).
				Tab(form.NewTab("Search").Schema(form.NewSection("Title").Schema(form.NewTextInput(&s.Title)))),
		)
	})
	if err == nil || !strings.Contains(err.Error(), "the form has two fields that write story's title column on one page") {
		t.Errorf("the error is %v", err)
	}
}

func TestAFieldOfALayoutThatIsntAColumnNamesTheLayout(t *testing.T) {
	var outside string
	_, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewWizard().Step(form.NewStep("Draft").Schema(form.NewTextInput(&outside))))
	})
	if err == nil || !strings.HasPrefix(err.Error(), `the form's component 1: the "Draft" step's component 1: `) {
		t.Errorf("the error is %v", err)
	}
}

func TestTabsAndAWizardOpenAtAPositionThatTheyHave(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTabs().ActiveTab(3).
				Tab(form.NewTab("Content").Schema(form.NewTextInput(&s.Title))).
				Tab(form.NewTab("Search engines").Schema(form.NewTextInput(&s.Status))),
			form.NewWizard().StartOnStep(2).
				Step(form.NewStep("Draft").Schema(form.NewToggle(&s.Published))).
				Step(form.NewStep("Step 2").Schema(form.NewTextInput(&s.Words).Integer())),
		)
	})
	if err != nil {
		t.Fatal(err)
	}

	tabs, wizard := bound.Schema.Components[0], bound.Schema.Components[1]
	if _, ok := tabs.Props["activeTab"]; ok {
		t.Errorf("the tabs open at %s, a tab they don't have", tabs.Props["activeTab"])
	}
	if got := string(wizard.Props["startStep"]); got != `"step-2"` {
		t.Errorf("the wizard starts at %s", got)
	}
	var children []schema.Tab
	if err := json.Unmarshal(tabs.Props["children"], &children); err != nil {
		t.Fatal(err)
	}
	if children[1].Key != "search-engines" {
		t.Errorf("the second tab's key is %q", children[1].Key)
	}
}

func TestATabCountsARelationshipAlone(t *testing.T) {
	_, err := bindForm(t, func(s *story) *form.Form {
		return form.New(form.NewTabs().Tab(form.NewTab("Words").BadgeCount(&s.Words).Schema(form.NewTextInput(&s.Title))))
	})
	if err == nil || !strings.Contains(err.Error(), `the "Words" tab's badge count: story.Words isn't a relationship`) {
		t.Errorf("the error is %v", err)
	}
}

func TestAnImageHasNoNegativeSize(t *testing.T) {
	_, err := bindForm(t, func(*story) *form.Form {
		return form.New(form.NewDecorativeImage("/rule.png").Width(-1))
	})
	if err == nil || !strings.Contains(err.Error(), "the image at /rule.png has a negative width, -1") {
		t.Errorf("the error is %v", err)
	}
}

func TestALayoutForAPolicyLeavesItselfAndItsFieldsToThoseItAllows(t *testing.T) {
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title),
			form.NewTabs().
				Tab(form.NewTab("Words").Schema(form.NewTextInput(&s.Words))).
				Tab(form.NewTab("Status").VisibleFor(everyone).Schema(form.NewTextInput(&s.Status))),
			form.NewSection("Publishing").VisibleFor(everyone).Schema(
				form.NewGroup().Schema(form.NewToggle(&s.Published)),
			),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	var paths [][]int
	for _, adjustment := range bound.Adjustments {
		if adjustment.VisibleFor != nil {
			paths = append(paths, adjustment.Path)
		}
	}
	if !reflect.DeepEqual(paths, [][]int{{1, 1}, {2}}) {
		t.Errorf("the form leaves out the components at %v", paths)
	}
	for i, gated := range []bool{false, false, true, true} {
		if (bound.Inputs[i].VisibleFor != nil) != gated {
			t.Errorf("the %s field is for a policy: %v", bound.Inputs[i].Field.Column, !gated)
		}
	}
	data, err := json.Marshal(bound.Schema.Components)
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(string(data), "-adjust") || strings.Contains(string(data), "visibleTo") {
		t.Errorf("the form's schema is %s", data)
	}
}

func TestALayoutAndAFieldSpanColumnsByTheContainersSize(t *testing.T) {
	span := schema.NewResponsive(schema.NewColumnSpan(1)).From(schema.ContainerSizeLG, schema.NewColumnSpan(2))
	bound, err := bindForm(t, func(s *story) *form.Form {
		return form.New(
			form.NewTextInput(&s.Title).ResponsiveColumnSpan(span),
			form.NewSection("Publishing").ResponsiveColumnSpan(span).Schema(form.NewToggle(&s.Published)),
		)
	})
	if err != nil {
		t.Fatal(err)
	}
	for i := range 2 {
		if got := component(t, bound, i)["columnSpan"]; !reflect.DeepEqual(got, map[string]any{"default": 1.0, "lg": 2.0}) {
			t.Errorf("component %d spans %v", i, got)
		}
	}
}

func TestACalloutsHeadingAndDescriptionReadACatalogInEachRequest(t *testing.T) {
	catalog := i18n.NewCatalog("portal", "sign_up.heading", "sign_up.notice").
		Messages("en", []byte(`{"sign_up.heading": "Write for us", "sign_up.notice": "An editor adds you to the titles you write for."}`)).
		Messages("vi", []byte(`{"sign_up.heading": "Cộng tác viết bài", "sign_up.notice": "Biên tập viên sẽ thêm bạn vào các ấn phẩm mà bạn viết cho."}`))
	bound, err := bindForm(t, func(*story) *form.Form {
		return form.New(form.NewCallout(catalog.Label("sign_up.heading")).Description(catalog.Label("sign_up.notice")))
	})
	if err != nil {
		t.Fatal(err)
	}
	if got := component(t, bound, 0); got["heading"] != "Write for us" || got["description"] != "An editor adds you to the titles you write for." {
		t.Errorf("the callout at boot is %v", got)
	}
	adjusted, err := bind.Adjust(i18n.WithLocale(context.Background(), "vi"), bound.Adjustments, bound.Schema)
	if err != nil {
		t.Fatal(err)
	}
	bound.Schema = adjusted
	if got := component(t, bound, 0); got["heading"] != "Cộng tác viết bài" || got["description"] != "Biên tập viên sẽ thêm bạn vào các ấn phẩm mà bạn viết cho." {
		t.Errorf("the callout in vi is %v", got)
	}
}

func TestAnEmptyStatesWordsReadACatalogInEachRequest(t *testing.T) {
	catalog := i18n.NewCatalog("forge", "none", "next").
		Messages("en", []byte(`{"none": "No sponsor yet", "next": "Add a sponsor block."}`)).
		Messages("vi", []byte(`{"none": "Chưa có nhà tài trợ", "next": "Hãy thêm khối nhà tài trợ."}`))
	bound, err := bindForm(t, func(*story) *form.Form {
		return form.New(form.NewEmptyState(catalog.Label("none")).Description(catalog.Label("next")))
	})
	if err != nil {
		t.Fatal(err)
	}
	for locale, want := range map[string][]any{
		"en": {"No sponsor yet", "Add a sponsor block."},
		"vi": {"Chưa có nhà tài trợ", "Hãy thêm khối nhà tài trợ."},
	} {
		adjusted, err := bind.Adjust(i18n.WithLocale(context.Background(), locale), bound.Adjustments, bound.Schema)
		if err != nil {
			t.Fatal(err)
		}
		empty := component(t, bind.Form{Schema: adjusted}, 0)
		if got := []any{empty["heading"], empty["description"]}; !reflect.DeepEqual(got, want) {
			t.Errorf("the empty state in %s says %v", locale, got)
		}
	}
}

func TestAStepsAfterValidationRunsOnlyInAFormThatSendsItsSteps(t *testing.T) {
	wizard := func(s *story) *form.Form {
		return form.New(form.NewWizard().
			Step(form.NewStep("Draft").
				Schema(form.NewTextInput(&s.Title), form.NewSection("More").Schema(form.NewTextInput(&s.Status))).
				AfterValidation(func(context.Context, *form.State) error { return nil })).
			Step(form.NewStep("Publish").Schema(form.NewToggle(&s.Published))))
	}
	probe, s := bind.NewProbe[story]()
	probe.AllowStepHooks()
	bound, err := wizard(s).BindForm(probe)
	if err != nil {
		t.Fatal(err)
	}
	if len(bound.StepHooks) != 1 || !slices.Equal(bound.StepHooks[0].Fields, []string{"title", "status"}) {
		t.Errorf("the form's step hooks are %+v", bound.StepHooks)
	}
	if _, err := bindForm(t, wizard); err == nil || !strings.Contains(err.Error(), `the "Draft" step can't run its AfterValidation: only the forms of a resource, of a relation manager and of a schema page that submits, and an action's modal, run it`) {
		t.Errorf("a step hook in a form that sends no step fails with %v", err)
	}
}
